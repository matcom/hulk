//! Infer each declaration from its body. A call imports a signature in one
//! direction only. The verifier then checks every operation with fixed types.
use crate::{
    Diagnostic, Type,
    check::{Capability, Expected, annotation},
    lexer::Kind,
    parser::{Arm, Declaration, Form, Module, Syntax},
    pattern::{Coverage, Tag},
};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

#[derive(PartialEq, Clone)]
pub struct Signature {
    pub params: Vec<Option<Type>>,
    pub result: Option<Type>,
}

#[derive(Default)]
pub struct Signatures<'a> {
    pub names: HashMap<&'a str, usize>,
    pub entries: Vec<Signature>,
    pub exact: HashSet<usize>,
}

// A value can carry both known alternatives and unresolved contextual
// operands. Only value positions forward the latter to an enclosing context.
#[derive(Clone, Default)]
struct Term {
    known: Option<Type>,
    // Whole-value aliases can occur in both branches of every nested match.
    // Constraints depend on distinct slots, never their multiplicity.
    params: BTreeSet<usize>,
    // A requirement on an arm binding can disambiguate its subject.
    payloads: BTreeSet<(usize, Projection)>,
    // A numeric context selects floating remainder. Integer remainder
    // produces a checked result, never an Int.
    remainder_params: BTreeSet<usize>,
    digits: Vec<usize>,
    pending: bool,
    // Unresolved return alternatives flow through calls, independently
    // of their arguments. A cycle can lead back to this body's slots.
    calls: BTreeSet<(usize, Projection)>,
    // An extraction with an independent unknown input still has a
    // bounded set of possible outputs.
    possible: BTreeSet<Type>,
    defaults: bool,
}

impl Term {
    fn fixed(ty: Type) -> Self {
        Self {
            known: Some(ty),
            ..Self::default()
        }
    }

    fn merge(&mut self, other: Self) {
        if let Some(ty) = other.known {
            self.known = Some(
                self.known
                    .as_ref()
                    .map_or_else(|| ty.clone(), |t| t.join(&ty)),
            );
        }
        self.params.extend(other.params);
        self.payloads.extend(other.payloads);
        self.remainder_params.extend(other.remainder_params);
        self.digits.extend(other.digits);
        self.pending |= other.pending;
        self.calls.extend(other.calls);
        self.possible.extend(other.possible);
        self.defaults |= other.defaults;
    }

    fn unresolved_output(&self) -> bool {
        self.pending || !self.calls.is_empty() || !self.possible.is_empty()
    }

    fn incomplete(&self) -> bool {
        self.unresolved_output()
            || !self.params.is_empty()
            || !self.remainder_params.is_empty()
            || !self.payloads.is_empty()
    }

    // A local initializer or a different declaration fixes its own
    // slots. Keep the possible outputs without forwarding constraints
    // from the use site back into those slots.
    fn include_independent_slots(&mut self, source: &Term) {
        if !source.params.is_empty() {
            self.pending = true;
            return;
        }
        let mut projections: BTreeSet<_> = source.payloads.iter().map(|&(_, p)| p).collect();
        if !source.remainder_params.is_empty() {
            projections.insert(Projection::Remainder);
        }
        for projection in projections {
            self.possible
                .extend(Type::CONCRETE.iter().filter_map(|ty| projection.output(ty)));
        }
    }

    // Built-in payloads are never sums. Only a direct call or a
    // remainder can contribute another constructor to project from.
    fn project(&self, projection: Projection) -> Self {
        let mut result = Self::default();
        if self.pending {
            result
                .possible
                .extend(Type::CONCRETE.iter().filter_map(|ty| projection.output(ty)));
        }
        result
            .possible
            .extend(self.possible.iter().filter_map(|ty| projection.output(ty)));
        for &(index, source) in &self.calls {
            let output = match source {
                Projection::Direct => projection,
                Projection::Remainder => {
                    let Some(output) = projection.after_remainder() else {
                        continue;
                    };
                    output
                }
                _ => continue,
            };
            result.calls.insert((index, output));
        }
        if projection == Projection::Remainder {
            result.remainder_params.extend(&self.params);
        } else {
            result
                .payloads
                .extend(self.params.iter().map(|&slot| (slot, projection)));
        }
        if let Some(output) = projection.after_remainder() {
            result
                .payloads
                .extend(self.remainder_params.iter().map(|&slot| (slot, output)));
        }
        result
    }

    // Follow missing alternatives through the recursive group. Only the
    // current declaration can constrain its own parameter slots.
    fn resolve_calls(&mut self, current: usize, results: &HashMap<usize, Term>) {
        let mut pending = std::mem::take(&mut self.calls);
        let mut seen = BTreeSet::new();
        while let Some((callee, projection)) = pending.pop_first() {
            if !seen.insert((callee, projection)) {
                continue;
            }
            // Only declarations already in partial can enter calls.
            let body = &results[&callee];
            let projected;
            let body = if projection == Projection::Direct {
                body
            } else {
                projected = body.project(projection);
                &projected
            };
            pending.extend(&body.calls);
            self.pending |= body.pending;
            self.possible.extend(body.possible.iter().cloned());
            if callee == current {
                self.params.extend(&body.params);
                self.payloads.extend(&body.payloads);
                self.remainder_params.extend(&body.remainder_params);
            } else {
                self.include_independent_slots(body);
            }
        }
    }

    // A projected operand can only choose an overload supported by a
    // possible payload. Calls with unresolved results may add alternatives.
    fn admits_operand(&self, ty: &Type) -> bool {
        self.pending
            || !self.calls.is_empty()
            || (self.payloads.is_empty() && self.possible.is_empty())
            || self.possible.contains(ty)
            || self.payloads.iter().any(|(_, projection)| {
                Type::CONCRETE
                    .iter()
                    .any(|input| projection.output(input).as_ref() == Some(ty))
            })
    }

    // Only independent integer literals default. In particular x + 1
    // cannot supply Number as evidence about x.
    fn default_literals(&mut self) {
        if self.defaults {
            self.merge(Self::fixed(Type::Number));
            self.defaults = false;
        }
        self.digits.clear();
    }

    fn finish(mut self) -> Option<Type> {
        self.default_literals();
        self.known
    }
}

#[derive(Default)]
struct Bounds {
    allowed: Option<Vec<Type>>,
    peers: Vec<usize>,
}

// A later operator can tie parameters used by an earlier match. Label
// each connected component once, after visiting the complete body.
fn parameter_classes(bounds: &[Bounds]) -> Vec<usize> {
    let mut classes: Vec<_> = (0..bounds.len()).collect();
    for start in 0..bounds.len() {
        if classes[start] != start {
            continue;
        }
        let mut pending = vec![start];
        while let Some(slot) = pending.pop() {
            for &peer in &bounds[slot].peers {
                if classes[peer] != start {
                    classes[peer] = start;
                    pending.push(peer);
                }
            }
        }
    }
    classes
}

// An operand class may contribute several alternatives to a subject,
// for example both x and x%y in a conditional.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Projection {
    Direct,
    Extract,
    Remainder,
    Payload(Tag),
    RemainderPayload(Tag),
}

impl Projection {
    fn after_remainder(self) -> Option<Self> {
        match self {
            Self::Extract => Some(Self::RemainderPayload(Tag::Ok)),
            Self::Payload(tag) => Some(Self::RemainderPayload(tag)),
            _ => None,
        }
    }

    fn output(self, input: &Type) -> Option<Type> {
        match self {
            Self::Direct => Some(input.clone()),
            Self::Extract => Tag::Some.payload(input).or_else(|| Tag::Ok.payload(input)),
            Self::Remainder => match input {
                Type::Int => Some(Type::Division),
                Type::Number => Some(Type::Number),
                _ => None,
            },
            Self::Payload(tag) => tag.payload(input),
            Self::RemainderPayload(tag) => tag.payload(&Self::Remainder.output(input)?),
        }
    }
}

#[derive(Default, PartialEq, Eq, PartialOrd, Ord)]
struct MatchConstraint {
    sources: BTreeMap<usize, BTreeSet<Projection>>,
    required: Vec<Vec<Type>>,
    covered: Vec<Type>,
    // Matching operands must agree on one of the covered output types.
    // Their source sums can still differ.
    same_output: bool,
}

impl MatchConstraint {
    fn new(subject: &Term, arms: &[Arm], classes: &[usize]) -> Self {
        let mut sources = BTreeMap::<usize, BTreeSet<Projection>>::new();
        for &slot in &subject.params {
            sources
                .entry(classes[slot])
                .or_default()
                .insert(Projection::Direct);
        }
        for &slot in &subject.remainder_params {
            sources
                .entry(classes[slot])
                .or_default()
                .insert(Projection::Remainder);
        }
        for &(slot, projection) in &subject.payloads {
            sources.entry(classes[slot]).or_default().insert(projection);
        }

        // Types that can supply an arm and types covered by all arms
        // answer different questions. A guarded arm only contributes
        // to the first. Known or pending branches may supply it directly.
        // Each candidate has its own preceding patterns. A fallback
        // requires a value that earlier unguarded arms still leave open.
        let mut coverage = Type::CONCRETE.map(|ty| (ty, Coverage::default()));
        let mut required = BTreeSet::new();
        let mut exact_digits_required = false;
        for arm in arms {
            let mut candidates = Vec::new();
            for (ty, seen) in &mut coverage {
                if let Ok(pattern) = arm.pattern.check(ty, 0)
                    && seen.add(&pattern, arm.guard.is_some())
                {
                    candidates.push(ty.clone());
                }
            }
            // Digit patterns default to Number throughout a mixed
            // numeric subject. If rounding makes an arm redundant,
            // no alternative may introduce Number, even alongside Int.
            if arm.pattern.candidates() == [Type::Number, Type::Int] && candidates == [Type::Int] {
                exact_digits_required = true;
            }
            if !subject.pending
                && !candidates.iter().any(|ty| subject.possible.contains(ty))
                && !candidates.is_empty()
                && candidates.len() != Type::CONCRETE.len()
                && subject
                    .known
                    .as_ref()
                    .is_none_or(|known| !candidates.iter().any(|ty| known.accepts(ty)))
            {
                required.insert(candidates);
            }
        }
        let covered = coverage
            .into_iter()
            .filter(|(ty, _)| !exact_digits_required || *ty != Type::Number)
            .filter_map(|(ty, seen)| seen.complete(&ty).then_some(ty))
            .collect();
        Self {
            sources,
            required: required.into_iter().collect(),
            covered,
            same_output: false,
        }
    }

    fn supplies(projections: &BTreeSet<Projection>, input: &Type, required: &[Type]) -> bool {
        projections
            .iter()
            .any(|p| p.output(input).is_some_and(|ty| required.contains(&ty)))
    }

    fn guaranteed(&self, domains: &[Vec<Type>], required: &[Type]) -> bool {
        self.sources.iter().any(|(&slot, projections)| {
            domains[slot]
                .iter()
                .all(|input| Self::supplies(projections, input, required))
        })
    }

    // Coverage has already filtered each domain. Only requirements
    // sharing a possible supplier constrain each other's choices.
    fn split(mut self, domains: &[Vec<Type>]) -> Vec<Self> {
        if self.same_output {
            return vec![self];
        }
        let mut groups: Vec<Self> = Vec::new();
        for required in std::mem::take(&mut self.required) {
            if self.guaranteed(domains, &required) {
                continue;
            }
            let mut sources: BTreeMap<_, _> = self
                .sources
                .iter()
                .filter(|&(&slot, projections)| {
                    domains[slot]
                        .iter()
                        .any(|input| Self::supplies(projections, input, &required))
                })
                .map(|(&slot, projections)| (slot, projections.clone()))
                .collect();
            let mut requirements = vec![required];
            // Existing groups are disjoint. This requirement may join
            // several of them through different suppliers.
            for i in (0..groups.len()).rev() {
                if groups[i]
                    .sources
                    .keys()
                    .any(|slot| sources.contains_key(slot))
                {
                    let group = groups.swap_remove(i);
                    sources.extend(group.sources);
                    requirements.extend(group.required);
                }
            }
            groups.push(Self {
                sources,
                required: requirements,
                covered: self.covered.clone(),
                same_output: false,
            });
        }
        groups
    }

    // A class chooses one input type for all its projections. Track
    // which distinct pattern requirements remain after each choice.
    // Identical sets of unmet requirements share a state, regardless of how many parameter
    // assignments led there. The built-in patterns have a fixed number
    // of distinct candidate lists, independent of the number of arms.
    fn narrow_suppliers(&self, domains: &mut [Vec<Type>]) -> Option<bool> {
        if self.required.is_empty() {
            return Some(false);
        }
        let remaining = |missing: &[usize], projections: &BTreeSet<Projection>, input: &Type| {
            missing
                .iter()
                .copied()
                .filter(|&i| !Self::supplies(projections, input, &self.required[i]))
                .collect::<Vec<_>>()
        };
        let mut reachable = BTreeSet::from([(0..self.required.len()).collect::<Vec<_>>()]);
        let mut prefixes = Vec::new();
        for (&class, projections) in &self.sources {
            let mut next = BTreeSet::new();
            for missing in &reachable {
                for input in &domains[class] {
                    next.insert(remaining(missing, projections, input));
                }
            }
            prefixes.push(reachable);
            reachable = next;
        }
        // Keep only transitions on a path that satisfies every arm.
        // Leave inconsistent programs to the verifier for diagnostics.
        if !reachable.contains(&Vec::new()) {
            return None;
        }
        let mut viable = BTreeSet::from([Vec::new()]);
        let mut changed = false;
        for ((&class, projections), prefix) in self.sources.iter().zip(prefixes).rev() {
            let mut previous = BTreeSet::new();
            let domain = &mut domains[class];
            let before = domain.len();
            domain.retain(|input| {
                let mut supported = false;
                for missing in &prefix {
                    if viable.contains(&remaining(missing, projections, input)) {
                        previous.insert(missing.clone());
                        supported = true;
                    }
                }
                supported
            });
            changed |= before != domain.len();
            viable = previous;
        }
        Some(changed)
    }

    // A union alternative that does not supply a binding places no
    // restriction on its output. Every actual supplier must agree.
    fn compatible(projections: &BTreeSet<Projection>, input: &Type, output: &Type) -> bool {
        projections
            .iter()
            .all(|p| p.output(input).is_none_or(|ty| ty == *output))
    }

    fn narrow_outputs(&self, domains: &mut [Vec<Type>]) -> Option<bool> {
        let mut outputs = self.covered.clone();
        for (&slot, projections) in &self.sources {
            outputs.retain(|ty| {
                domains[slot]
                    .iter()
                    .any(|input| Self::compatible(projections, input, ty))
            });
        }
        if outputs.is_empty() {
            return None;
        }
        let mut changed = false;
        for (&slot, projections) in &self.sources {
            let before = domains[slot].len();
            domains[slot].retain(|input| {
                outputs
                    .iter()
                    .any(|ty| Self::compatible(projections, input, ty))
            });
            changed |= before != domains[slot].len();
        }
        Some(changed)
    }

    fn narrow(&self, domains: &mut [Vec<Type>]) -> Option<bool> {
        if self.same_output {
            return self.narrow_outputs(domains);
        }
        let mut changed = self.narrow_suppliers(domains)?;
        for (&class, projections) in &self.sources {
            let domain = &mut domains[class];
            let covered = |input: &Type| {
                projections
                    .iter()
                    .all(|p| p.output(input).is_none_or(|ty| self.covered.contains(&ty)))
            };
            // Keep a known but uncovered subject for the verifier to
            // diagnose at the match rather than at its parameter.
            if !domain.iter().any(&covered) {
                return None;
            }
            let before = domain.len();
            domain.retain(covered);
            changed |= before != domain.len();
        }
        Some(changed)
    }
}

// A fixed source cannot couple two matches. Unresolved classes and
// matches form a bipartite graph, with classes numbered first.
fn graph(domains: &[Vec<Type>], constraints: &[MatchConstraint]) -> Vec<Vec<usize>> {
    let count = domains.len();
    let mut edges = vec![Vec::new(); count + constraints.len()];
    for (i, c) in constraints.iter().enumerate() {
        // A trial can satisfy an entire relation or leave only a
        // subset of its original sources able to supply a missing arm.
        let missing: Vec<_> = c
            .required
            .iter()
            .filter(|required| !c.guaranteed(domains, required))
            .collect();
        for (&slot, projections) in &c.sources {
            if domains[slot].len() > 1
                && (c.same_output
                    || missing.iter().any(|required| {
                        domains[slot]
                            .iter()
                            .any(|input| MatchConstraint::supplies(projections, input, required))
                    }))
            {
                edges[slot].push(count + i);
                edges[count + i].push(slot);
            }
        }
    }
    edges
}

// Removing leaves reveals whether propagation left any cycles.
// In a forest each locally supported choice extends to a solution:
// root the tree there and choose witnesses independently down each edge.
fn branch_class(
    domains: &[Vec<Type>],
    constraints: &[MatchConstraint],
) -> Option<(usize, Vec<Type>)> {
    let edges = graph(domains, constraints);
    let mut degrees: Vec<_> = edges.iter().map(Vec::len).collect();
    let mut leaves: Vec<_> = (0..edges.len()).filter(|&i| degrees[i] == 1).collect();
    while let Some(i) = leaves.pop() {
        degrees[i] = 0;
        for &other in &edges[i] {
            if degrees[other] > 0 {
                degrees[other] -= 1;
                if degrees[other] == 1 {
                    leaves.push(other);
                }
            }
        }
    }
    // Rank choices by their effect on the remaining constraints. For
    // example, a test for None distinguishes only two kinds of input.
    (0..domains.len())
        .filter(|&i| degrees[i] > 1)
        .map(|i| {
            let related = edges[i]
                .iter()
                .map(|&node| &constraints[node - domains.len()]);
            (i, representatives(i, &domains[i], related))
        })
        .min_by_key(|(slot, choices)| {
            // Resolve tight relations before branching on wider ones
            // that can be satisfied by many unrelated alternatives.
            let widths = edges[*slot]
                .iter()
                .map(|&node| degrees[node])
                .filter(|&n| n > 1);
            let width = widths.clone().min().unwrap_or(usize::MAX);
            let count = widths.filter(|&n| n == width).count();
            (width, choices.len(), std::cmp::Reverse(count))
        })
}

// Every changing pass removes at least one type. None means that a
// required pattern has no possible supplier under these choices.
fn propagate(domains: &mut [Vec<Type>], constraints: &[MatchConstraint]) -> Option<()> {
    loop {
        let mut changed = false;
        for constraint in constraints {
            changed |= constraint.narrow(domains)?;
        }
        if !changed {
            return Some(());
        }
    }
}

// Once coverage has filtered the domains, types satisfying exactly the
// same requirements are interchangeable for finding a witness. Keep the
// original domain for the later check that a choice is unique.
fn representatives<'a>(
    class: usize,
    domain: &[Type],
    constraints: impl Iterator<Item = &'a MatchConstraint> + Clone,
) -> Vec<Type> {
    let mut seen = BTreeSet::new();
    let mut choices = Vec::new();
    for ty in domain {
        let mut supplied = Vec::new();
        for constraint in constraints.clone() {
            if let Some(projections) = constraint.sources.get(&class) {
                if constraint.same_output {
                    supplied.extend(
                        constraint
                            .covered
                            .iter()
                            .map(|output| MatchConstraint::compatible(projections, ty, output)),
                    );
                }
                supplied.extend(
                    constraint
                        .required
                        .iter()
                        .map(|required| MatchConstraint::supplies(projections, ty, required)),
                );
            }
        }
        if seen.insert(supplied) {
            choices.push(ty.clone());
        }
    }
    choices
}

// Search only until a consistent assignment exists. Keep a stack of
// choices, not a copy of every domain at every level of the search.
fn witness(domains: &[Vec<Type>], constraints: &[MatchConstraint]) -> Option<Vec<Vec<Type>>> {
    let mut path = Vec::new();
    let mut alternatives = Vec::new();
    let mut trial = domains.to_vec();
    loop {
        if propagate(&mut trial, constraints).is_some() {
            let Some((class, choices)) = branch_class(&trial, constraints) else {
                return Some(trial);
            };
            for ty in choices {
                alternatives.push((path.len(), class, ty));
            }
        }
        let (depth, class, choice) = alternatives.pop()?;
        path.truncate(depth);
        path.push((class, choice));
        trial.clone_from_slice(domains);
        for &(slot, ref ty) in &path {
            trial[slot] = vec![ty.clone()];
        }
    }
}

fn resolve_component(domains: &mut [Vec<Type>], constraints: &[MatchConstraint]) {
    let Some(mut supported) = witness(domains, constraints) else {
        return;
    };
    // Two witnesses with different types prove ambiguity for that slot.
    // Exclude the first choice only where uniqueness is still possible.
    for slot in 0..domains.len() {
        if domains[slot].len() == 1 || supported[slot].len() != 1 {
            continue;
        }
        let mut trial = domains.to_vec();
        trial[slot].retain(|ty| !supported[slot].contains(ty));
        if let Some(other) = witness(&trial, constraints) {
            for (known, more) in supported.iter_mut().zip(other) {
                if known.len() == 1 && *known != more {
                    known.extend(more);
                }
            }
        } else {
            domains[slot].clone_from(&supported[slot]);
        }
    }
}

// After propagation each requirement is a disjunction of (class, type)
// choices. Meeting a smaller disjunction also meets every superset.
// Process shorter ones first so the result is independent of source order.
fn remove_implied(domains: &[Vec<Type>], constraints: &mut [MatchConstraint]) {
    let mut clauses = Vec::new();
    for (index, constraint) in constraints.iter_mut().enumerate() {
        for required in std::mem::take(&mut constraint.required) {
            let mut suppliers = BTreeSet::new();
            for (&slot, projections) in &constraint.sources {
                for ty in &domains[slot] {
                    if MatchConstraint::supplies(projections, ty, &required) {
                        suppliers.insert((slot, ty));
                    }
                }
            }
            clauses.push((suppliers, index, required));
        }
    }
    clauses.sort_by_key(|(suppliers, ..)| suppliers.len());
    // A subset must contain its index key. Look up only clauses that
    // share a supplier, keeping one representative of equal clauses.
    let mut by_supplier = BTreeMap::<_, Vec<BTreeSet<_>>>::new();
    for (suppliers, index, required) in clauses {
        if suppliers.iter().any(|key| {
            by_supplier
                .get(key)
                .is_some_and(|earlier| earlier.iter().any(|subset| subset.is_subset(&suppliers)))
        }) {
            continue;
        }
        if let Some(&key) = suppliers
            .iter()
            .min_by_key(|key| by_supplier.get(*key).map_or(0, Vec::len))
        {
            by_supplier.entry(key).or_default().push(suppliers);
        }
        constraints[index].required.push(required);
    }
}

fn cyclic_groups(domains: &[Vec<Type>], constraints: &mut Vec<MatchConstraint>) -> Vec<Vec<usize>> {
    *constraints = std::mem::take(constraints)
        .into_iter()
        .flat_map(|constraint| constraint.split(domains))
        .collect();
    let edges = graph(domains, constraints);
    let mut groups = Vec::new();
    let mut visited = vec![false; edges.len()];
    for start in 0..domains.len() {
        if visited[start] || edges[start].is_empty() {
            continue;
        }
        let mut stack = vec![start];
        let mut matches = Vec::new();
        let mut nodes = 0;
        let mut degree = 0;
        while let Some(node) = stack.pop() {
            if std::mem::replace(&mut visited[node], true) {
                continue;
            }
            nodes += 1;
            degree += edges[node].len();
            stack.extend(&edges[node]);
            if node >= domains.len() {
                matches.push(node - domains.len());
            }
        }
        // A connected graph with at least as many edges as nodes
        // contains a cycle. Trees are already solved by propagation.
        if degree / 2 >= nodes {
            groups.push(matches);
        }
    }
    groups
}

fn resolve_cycles(domains: &mut [Vec<Type>], mut constraints: Vec<MatchConstraint>) {
    if propagate(domains, &constraints).is_none() {
        return;
    }
    remove_implied(domains, &mut constraints);
    for matches in cyclic_groups(domains, &mut constraints) {
        // Each group belongs to exactly one component. Renumber its
        // sources locally so trials never copy or visit unrelated groups.
        let mut slots = BTreeMap::new();
        let mut local = Vec::new();
        let mut group = Vec::new();
        for index in matches {
            let mut constraint = std::mem::take(&mut constraints[index]);
            constraint.sources = constraint
                .sources
                .into_iter()
                .map(|(slot, projections)| {
                    let index = *slots.entry(slot).or_insert_with(|| {
                        local.push(domains[slot].clone());
                        local.len() - 1
                    });
                    (index, projections)
                })
                .collect();
            group.push(constraint);
        }
        resolve_component(&mut local, &group);
        for (slot, index) in slots {
            domains[slot] = std::mem::take(&mut local[index]);
        }
    }
}

fn comparison_constraints(
    classes: &[usize],
    mut comparisons: Vec<MatchConstraint>,
) -> Vec<MatchConstraint> {
    for comparison in &mut comparisons {
        comparison.covered.sort_unstable();
        for (slot, projections) in std::mem::take(&mut comparison.sources) {
            comparison
                .sources
                .entry(classes[slot])
                .or_default()
                .extend(projections);
        }
    }
    // Distinct spellings or aliases can impose the same relation.
    // Parallel copies would create spurious cycles in the search graph.
    comparisons.sort_unstable();
    comparisons.dedup();
    comparisons
}

// Intersect all uses of matching operands before resolving any member.
fn singletons(
    bounds: Vec<Bounds>,
    matches: &[(Term, &[Arm])],
    comparisons: Vec<MatchConstraint>,
) -> Vec<(usize, Type)> {
    let classes = parameter_classes(&bounds);
    let mut domains = vec![Type::CONCRETE.to_vec(); bounds.len()];
    for (bound, &class) in bounds.into_iter().zip(&classes) {
        if let Some(types) = bound.allowed {
            domains[class].retain(|ty| types.contains(ty));
        }
    }
    let mut constraints: Vec<_> = matches
        .iter()
        .map(|(subject, arms)| MatchConstraint::new(subject, arms, &classes))
        .collect();
    constraints.extend(comparison_constraints(&classes, comparisons));
    resolve_cycles(&mut domains, constraints);
    classes
        .iter()
        .enumerate()
        .filter_map(|(slot, &class)| match domains[class].as_slice() {
            [ty] => Some((slot, ty.clone())),
            _ => None,
        })
        .collect()
}

// Both operands of % must have the type selected by its result.
fn remainder_input(result: &Type) -> Option<Type> {
    match result {
        Type::Division => Some(Type::Int),
        Type::Number => Some(Type::Number),
        _ => None,
    }
}

struct Context<'a, 's, 'p> {
    signatures: &'s Signatures<'a>,
    results: Option<(usize, &'p HashMap<usize, Term>)>,
    partial: Option<&'p HashSet<usize>>,
    params: Vec<Option<Type>>,
    bounds: Vec<Bounds>,
    comparisons: Vec<MatchConstraint>,
    matches: Vec<(Term, &'s [Arm<'a>])>,
    locals: Vec<(&'a str, Term)>,
    exact: HashSet<usize>,
    callees: HashSet<usize>,
}

impl<'a, 's, 'p> Context<'a, 's, 'p> {
    fn new(signatures: &'s Signatures<'a>, params: Vec<Option<Type>>) -> Self {
        Self {
            signatures,
            results: None,
            partial: None,
            bounds: Vec::new(),
            comparisons: Vec::new(),
            matches: Vec::new(),
            params,
            locals: Vec::new(),
            exact: HashSet::new(),
            callees: HashSet::new(),
        }
    }

    // Assignment and overloaded operations constrain a set of possible
    // concrete types. A union destination admits each member separately.
    fn restrict<'b>(&mut self, slots: impl IntoIterator<Item = &'b usize>, allowed: &[Type]) {
        if self.partial.is_none() {
            return;
        }
        for &slot in slots {
            match &mut self.bounds[slot].allowed {
                Some(types) => types.retain(|ty| allowed.contains(ty)),
                bound => *bound = Some(allowed.to_vec()),
            }
        }
    }

    fn tie_operands(&mut self, slots: &BTreeSet<usize>) {
        if self.partial.is_some()
            && let Some(&first) = slots.first()
        {
            for &peer in slots.iter().skip(1) {
                self.bounds[first].peers.push(peer);
                self.bounds[peer].peers.push(first);
            }
        }
    }

    fn restrict_payloads(&mut self, value: &Term, allowed: &[Type]) {
        if self.partial.is_none() {
            return;
        }
        for &(slot, projection) in &value.payloads {
            // An unrelated union member never supplies this payload.
            let subjects: Vec<_> = Type::CONCRETE
                .into_iter()
                .filter(|ty| projection.output(ty).is_none_or(|p| allowed.contains(&p)))
                .collect();
            self.restrict(&[slot], &subjects);
        }
    }

    fn constrain(&mut self, value: &Term, allowed: &[Type]) {
        self.restrict_payloads(value, allowed);
        self.restrict(&value.params, allowed);
        if !value.remainder_params.is_empty() {
            let inputs: Vec<_> = allowed.iter().filter_map(remainder_input).collect();
            self.restrict(&value.remainder_params, &inputs);
        }
    }

    fn assignment(&mut self, value: &Term, ty: &Type) {
        let allowed = match ty {
            Type::Union(types) => types.as_slice(),
            ty => std::slice::from_ref(ty),
        };
        self.constrain(value, allowed);
        if *ty == Type::Int {
            self.exact.extend(&value.digits);
        }
    }

    fn require(&mut self, term: &Term, ty: &Type) {
        // The bounds pass combines all uses, including those reached
        // through a recursive result, before choosing a signature.
        if self.partial.is_some() {
            self.constrain(term, std::slice::from_ref(ty));
            return;
        }
        for &slot in &term.params {
            self.params[slot].get_or_insert_with(|| ty.clone());
        }
        if let Some(input) = remainder_input(ty) {
            for &slot in &term.remainder_params {
                self.params[slot].get_or_insert_with(|| input.clone());
            }
        }
        if *ty == Type::Int {
            self.exact.extend(&term.digits);
        }
    }

    fn collect_bounds(&mut self, decl: &'s Declaration<'a>) -> Result<Term, Diagnostic> {
        self.bounds.resize_with(self.params.len(), Bounds::default);
        let body = self.body(decl)?;
        if let Some(result) = &decl.result {
            self.require(&body, &annotation(result)?);
        }
        Ok(body)
    }

    fn body(&mut self, decl: &'s Declaration<'a>) -> Result<Term, Diagnostic> {
        self.locals
            .extend(decl.params.iter().map(|p| (p.name.text, Term::default())));
        self.visit(&decl.body)
    }

    fn visit(&mut self, node: &'s Syntax<'a>) -> Result<Term, Diagnostic> {
        use Type::*;
        let name = node.token.text;
        let base = self.locals.len();
        match node.form {
            Form::Variable => {
                let Some(slot) = self.locals.iter().rposition(|(n, ..)| *n == name) else {
                    return Err(node.span.error(
                        "check",
                        "unknown_variable",
                        format!("unknown variable {name}"),
                    ));
                };
                if slot < self.params.len() {
                    return Ok(self.params[slot].clone().map_or_else(
                        || Term {
                            params: BTreeSet::from([slot]),
                            ..Term::default()
                        },
                        Term::fixed,
                    ));
                }
                return Ok(self.locals[slot].1.clone());
            }
            Form::Binding {
                annotation: ref hint,
                ..
            } => {
                let init = self.visit(&node.children[0])?;
                let binding = if let Some(token) = hint {
                    let ty = annotation(token)?;
                    self.require(&init, &ty);
                    Term::fixed(ty)
                } else {
                    let mut binding = Term {
                        pending: init.pending || !init.calls.is_empty(),
                        possible: init.possible.clone(),
                        ..Term::default()
                    };
                    binding.include_independent_slots(&init);
                    binding.known = init.finish();
                    binding
                };
                self.locals.push((name, binding));
                return Ok(Term::default());
            }
            Form::Match(ref arms) => {
                let mut subject = self.visit(&node.children[0])?;
                subject.default_literals();
                let mut result = Term::default();

                for arm in arms {
                    if let Some((name, ty)) = arm.pattern.bound(subject.known.clone()) {
                        // A whole-value binding refers to the same parameter
                        // constraints. A payload has its own projected type.
                        let term = if arm.pattern.binding.is_some() {
                            subject.clone()
                        } else if let Some(fixed) =
                            Tag::named(arm.pattern.token.text).and_then(Tag::common_payload)
                        {
                            Term::fixed(fixed)
                        } else {
                            let mut binding = Tag::named(arm.pattern.token.text)
                                .map(|tag| subject.project(Projection::Payload(tag)))
                                .unwrap_or_default();
                            binding.known = ty;
                            binding
                        };
                        self.locals.push((name, term));
                    }
                    if let Some(guard) = &arm.guard {
                        let condition = self.visit(guard)?;
                        self.require(&condition, &Boolean);
                    }
                    result.merge(self.visit(&arm.body)?);
                    self.locals.truncate(base);
                }
                if self.partial.is_some() && subject.incomplete() {
                    self.matches.push((subject, arms));
                }
                return Ok(result);
            }
            Form::For(variable) => {
                let source = self.visit(&node.children[0])?;
                self.require(&source, &Range);
                self.locals.push((variable.text, Term::fixed(Int)));
                let body = self.visit(&node.children[1])?;
                self.locals.truncate(base);
                return Ok(loop_result(body));
            }
            Form::Plain | Form::Not => {}
        }
        // Each read of a whole-value binding may carry many parameter
        // slots. A block only needs the final term after checking each use.
        if name == "{" {
            let mut last = Term::fixed(Unit);
            for child in &node.children {
                last = self.visit(child)?;
            }
            return Ok(last);
        }
        let mut args = node
            .children
            .iter()
            .map(|child| self.visit(child))
            .collect::<Result<Vec<_>, _>>()?;
        self.locals.truncate(base);
        let last = |args: &mut Vec<Term>| args.pop().unwrap_or_else(|| Term::fixed(Unit));
        if matches!(node.form, Form::Not) {
            self.require(&args[0], &Boolean);
            return Ok(Term::fixed(Boolean));
        }
        if let Some(&index) = self.signatures.names.get(name) {
            self.callees.insert(index);
            let signature = &self.signatures.entries[index];
            for (arg, ty) in args.iter().zip(&signature.params) {
                if let Some(ty) = ty {
                    self.require(arg, ty);
                }
            }
            let mut result = Term {
                known: signature.result.clone(),
                ..Term::default()
            };
            if self.partial.is_some_and(|set| set.contains(&index)) {
                result.calls.insert((index, Projection::Direct));
                if let Some((current, results)) = self.results {
                    result.resolve_calls(current, results);
                }
            } else {
                result.pending = signature.result.is_none();
            }
            return Ok(result);
        }
        Ok(match name {
            "(" | "let" => last(&mut args),
            "print" | "debug" | "@" | "@@" => {
                if self.partial.is_some() {
                    let allowed = Expected::for_capability(Capability::Printing).types;
                    for arg in &args {
                        self.restrict(&arg.params, &allowed);
                    }
                }
                match name {
                    "debug" => last(&mut args),
                    "print" => Term::fixed(Unit),
                    _ => Term::fixed(String),
                }
            }
            "if" => {
                let mut result = last(&mut args);
                for (i, term) in args.into_iter().enumerate() {
                    if i % 2 == 0 {
                        self.require(&term, &Boolean);
                    } else {
                        result.merge(term);
                    }
                }
                result
            }
            "while" => {
                self.require(&args[0], &Boolean);
                loop_result(last(&mut args))
            }
            ":=" => {
                let value = last(&mut args);
                let target = last(&mut args);
                if let Some(ty) = &target.known
                    && !target.incomplete()
                {
                    self.assignment(&value, ty);
                }
                target
            }
            "!" => {
                let input = last(&mut args);
                let mut value = input.project(Projection::Extract);
                if let Some(ty) = &input.known {
                    value.known = Projection::Extract.output(ty);
                }
                if !input.params.is_empty() {
                    let sums: Vec<_> = Type::CONCRETE
                        .into_iter()
                        .filter(|ty| {
                            Projection::Extract.output(ty).is_some()
                                && input.known.as_ref().is_none_or(|known| known == ty)
                        })
                        .collect();
                    // Extraction requires one concrete sum across every
                    // branch, even for sums with the same success type.
                    self.restrict(&input.params, &sums);
                    self.tie_operands(&input.params);
                }
                if !input.remainder_params.is_empty() {
                    self.require(&input, &Division);
                    value.known = Some(Int);
                }
                value
            }
            "true" | "false" => Term::fixed(Boolean),
            "readLine" => Term::fixed(Line),
            "&" | "|" | "/" | "^" | "Int" | "Number" | "range" | "div" => {
                let (input, output) = match name {
                    "&" | "|" => (Boolean, Boolean),
                    "/" | "^" => (Number, Number),
                    "Int" => (Number, Conversion),
                    "Number" => (Int, Number),
                    "div" => (Int, Division),
                    _ => (Int, if args.len() == 3 { SteppedRange } else { Range }),
                };
                for arg in &args {
                    self.require(arg, &input);
                }
                Term::fixed(output)
            }
            "+" | "-" | "*" | "%" | "==" | "!=" | "<" | "<=" | ">" | ">=" => {
                // A single Int branch cannot give its siblings an Int context.
                // The other operand, or an enclosing annotation, can do so.
                let exact_operand = args
                    .iter()
                    .any(|arg| arg.known == Some(Int) && !arg.defaults);
                // Each operand must admit the same type. Alternatives
                // within a single operand may have different suppliers.
                if self.partial.is_some()
                    && args
                        .iter()
                        .any(|arg| !arg.params.is_empty() || !arg.payloads.is_empty())
                {
                    let mut allowed = match name {
                        _ if args.iter().any(|arg| arg.known == Some(Int)) => vec![Int],
                        "+" | "-" | "*" | "%" => vec![Int, Number],
                        _ if args.iter().any(|arg| !arg.digits.is_empty()) => vec![Int, Number],
                        "==" | "!=" => Expected::for_capability(Capability::Equality).types,
                        _ => Expected::for_capability(Capability::Ordering).types,
                    };
                    allowed.retain(|ty| args.iter().all(|arg| arg.admits_operand(ty)));
                    for arg in &args {
                        self.restrict_payloads(arg, &allowed);
                        self.restrict(&arg.params, &allowed);
                    }
                    if allowed.len() > 1 && args.iter().any(|arg| !arg.payloads.is_empty()) {
                        let mut comparison = MatchConstraint {
                            same_output: true,
                            covered: allowed,
                            ..MatchConstraint::default()
                        };
                        for arg in &args {
                            for &slot in &arg.params {
                                comparison
                                    .sources
                                    .entry(slot)
                                    .or_default()
                                    .insert(Projection::Direct);
                            }
                            for &(slot, projection) in &arg.payloads {
                                comparison
                                    .sources
                                    .entry(slot)
                                    .or_default()
                                    .insert(projection);
                            }
                        }
                        self.comparisons.push(comparison);
                    }
                }
                let mut operands = Term::default();
                for arg in args {
                    operands.merge(arg);
                }
                self.tie_operands(&operands.params);
                // Checked integer remainders support neither arithmetic
                // nor comparison, including equality.
                if !operands.remainder_params.is_empty() {
                    self.require(&operands, &Number);
                }
                operands.defaults &= !operands.incomplete();
                if let Some(ty) = &operands.known
                    && (*ty != Int || exact_operand)
                {
                    self.require(&operands, ty);
                    operands = Term::fixed(ty.clone());
                }
                match name {
                    "+" | "-" | "*" => operands,
                    "%" if operands.known.is_none() && operands.incomplete() => {
                        // A direct operand selects the overload for both
                        // operands. Keep its origin across recursive calls.
                        let calls: BTreeSet<_> = operands
                            .calls
                            .iter()
                            .filter_map(|&(index, p)| {
                                (p == Projection::Direct).then_some((index, Projection::Remainder))
                            })
                            .collect();
                        if !operands.params.is_empty() || !calls.is_empty() {
                            return Ok(Term {
                                remainder_params: operands.params,
                                calls,
                                ..Term::default()
                            });
                        }
                        // Only the integer overload produces a checked
                        // remainder. A projected value such as Ok(?v)
                        // may rule out Number before its supplier is known.
                        match (
                            operands.admits_operand(&Int),
                            operands.admits_operand(&Number),
                        ) {
                            (true, false) => Term::fixed(Division),
                            (false, true) => Term::fixed(Number),
                            _ => Term {
                                possible: BTreeSet::from([Division, Number]),
                                ..Term::default()
                            },
                        }
                    }
                    "%" => match operands.finish() {
                        Some(Int) => Term::fixed(Division),
                        Some(Number) => Term::fixed(Number),
                        _ => Term {
                            pending: true,
                            ..Term::default()
                        },
                    },
                    _ => Term::fixed(Boolean),
                }
            }
            _ => match node.token.kind {
                Kind::Number(_) if name.bytes().all(|c| c.is_ascii_digit()) => Term {
                    digits: vec![node.token.span.start.offset],
                    defaults: true,
                    ..Term::default()
                },
                Kind::Number(_) => Term::fixed(Number),
                Kind::Text(_) => Term::fixed(String),
                _ => {
                    return Err(node.token.span.error(
                        "check",
                        "unknown_function",
                        format!("unknown function {name}"),
                    ));
                }
            },
        })
    }
}

fn loop_result(mut body: Term) -> Term {
    // Loop literals default locally. The body's parameters still contribute
    // to the result alongside Unit from the zero-iteration path.
    body.default_literals();
    body.merge(Term::fixed(Type::Unit));
    body
}

pub fn infer<'a>(module: &Module<'a>) -> Result<Signatures<'a>, Diagnostic> {
    let mut signatures = Signatures::default();
    for (i, decl) in module.functions.iter().enumerate() {
        let name = decl.name;
        if matches!(name.text, "print" | "debug") || signatures.names.insert(name.text, i).is_some()
        {
            return Err(name.span.error(
                "check",
                "duplicate_function",
                format!("cannot redefine {}", name.text),
            ));
        }
        let mut seen = HashSet::new();
        let mut params = Vec::new();
        for p in &decl.params {
            if !seen.insert(p.name.text) {
                return Err(p.name.span.error(
                    "check",
                    "duplicate_parameter",
                    format!("duplicate parameter {}", p.name.text),
                ));
            }
            params.push(p.annotation.as_ref().map(annotation).transpose()?);
        }
        signatures.entries.push(Signature {
            params,
            result: decl.result.as_ref().map(annotation).transpose()?,
        });
    }

    // Start recursive results at the empty set. When a signature grows,
    // revisit its callers, including the declaration itself for recursion.
    let count = module.functions.len();
    let mut callers = vec![HashSet::new(); count];
    let mut queued = vec![true; count];
    let mut queue: VecDeque<_> = (0..count).collect();
    let schedule =
        |i: usize, callers: &HashSet<usize>, queue: &mut VecDeque<usize>, queued: &mut [bool]| {
            for &caller in callers.iter().chain([&i]) {
                if !queued[caller] {
                    queued[caller] = true;
                    queue.push_back(caller);
                }
            }
        };
    let mut exact = vec![HashSet::new(); count];
    loop {
        while let Some(i) = queue.pop_front() {
            queued[i] = false;
            let decl = &module.functions[i];
            let old = &signatures.entries[i];
            let mut ctx = Context::new(&signatures, old.params.clone());
            let body = ctx.body(decl)?;
            let result = if let Some(token) = &decl.result {
                let ty = annotation(token)?;
                ctx.require(&body, &ty);
                Some(ty)
            } else {
                match (&old.result, body.finish()) {
                    (Some(prev), Some(next)) => Some(prev.join(&next)),
                    (_, next) => next.or_else(|| old.result.clone()),
                }
            };
            for callee in ctx.callees {
                callers[callee].insert(i);
            }
            let next = Signature {
                params: ctx.params,
                result,
            };
            if next != *old {
                signatures.entries[i] = next;
                schedule(i, &callers[i], &mut queue, &mut queued);
            } else {
                exact[i] = ctx.exact;
            }
        }
        // Only a stable destination may constrain an assignment. A result
        // can still gain branches from another unresolved parameter.
        let choices = assignment_choices(module, &signatures, &callers)?;
        if choices.is_empty() {
            break;
        }
        for (i, slot, ty) in choices {
            signatures.entries[i].params[slot] = Some(ty);
            schedule(i, &callers[i], &mut queue, &mut queued);
        }
    }
    signatures.exact.extend(exact.into_iter().flatten());
    let mut entry = Context::new(&signatures, Vec::new());
    entry.visit(&module.root)?;
    signatures.exact.extend(entry.exact);
    Ok(signatures)
}

// Start from declarations with unresolved parameters. Propagate missing
// alternatives along result dependencies, including through recursive calls.
// Recompute the bounds of each affected caller before choosing any type.
fn assignment_choices(
    module: &Module,
    signatures: &Signatures,
    callers: &[HashSet<usize>],
) -> Result<Vec<(usize, usize, Type)>, Diagnostic> {
    let mut queue: VecDeque<_> = signatures
        .entries
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.params.iter().any(Option::is_none).then_some(i))
        .collect();
    let mut partial = HashSet::new();
    let mut results = HashMap::new();
    let mut constraints = HashMap::new();
    while let Some(i) = queue.pop_front() {
        let decl = &module.functions[i];
        let mut ctx = Context::new(signatures, signatures.entries[i].params.clone());
        ctx.partial = Some(&partial);
        let body = ctx.collect_bounds(decl)?;
        // Calls can forward slots through an extraction or binding.
        // Revisit affected bodies once the result dependencies stabilize.
        let ready = ctx.callees.is_disjoint(&partial);
        constraints.insert(
            i,
            ready.then_some((ctx.bounds, ctx.matches, ctx.comparisons)),
        );
        if decl.result.is_none() && body.incomplete() && partial.insert(i) {
            queue.extend(&callers[i]);
        }
        results.insert(i, body);
    }
    let mut choices = Vec::new();
    for (i, collected) in constraints {
        let (bounds, matches, comparisons) = if let Some(ready) = collected {
            ready
        } else {
            let mut ctx = Context::new(signatures, signatures.entries[i].params.clone());
            ctx.partial = Some(&partial);
            ctx.results = Some((i, &results));
            ctx.collect_bounds(&module.functions[i])?;
            (ctx.bounds, ctx.matches, ctx.comparisons)
        };
        for (slot, ty) in singletons(bounds, &matches, comparisons) {
            if signatures.entries[i].params[slot].is_none() {
                choices.push((i, slot, ty));
            }
        }
    }
    Ok(choices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_cycles_have_disjoint_trial_sets() {
        let mut domains = vec![vec![Type::Number, Type::Int]; 8];
        domains[6] = vec![Type::Line];
        domains[7] = vec![
            Type::Line,
            Type::Division,
            Type::Conversion,
            Type::SteppedRange,
        ];
        let mut constraints: Vec<_> = [0, 2, 4, 0, 2]
            .into_iter()
            .map(|start| MatchConstraint {
                sources: [start, start + 1, 6, 7]
                    .into_iter()
                    .map(|slot| {
                        (
                            slot,
                            BTreeSet::from([if slot >= 6 {
                                Projection::Extract
                            } else {
                                Projection::Remainder
                            }]),
                        )
                    })
                    .collect(),
                required: vec![vec![Type::Number], vec![Type::Division]],
                covered: Type::CONCRETE.to_vec(),
                same_output: false,
            })
            .collect();
        let mut groups = cyclic_groups(&domains, &mut constraints);
        for group in &mut groups {
            group.sort_unstable();
        }
        assert_eq!(groups, [vec![0, 3], vec![1, 4]]);
    }

    #[test]
    fn independent_requirements_in_one_match_form_separate_groups() {
        let mut domains = vec![vec![Type::Number, Type::Int]; 9];
        domains[0] = vec![Type::Unit, Type::Line];
        domains[1] = domains[0].clone();
        let mut constraints: Vec<_> = [(5, 6), (7, 8), (2, 3), (3, 4), (4, 2), (5, 6), (7, 8)]
            .into_iter()
            .map(|(x, y)| MatchConstraint {
                sources: [0, 1, x, y]
                    .into_iter()
                    .map(|slot| {
                        let projection = if slot < 2 {
                            Projection::Direct
                        } else {
                            Projection::Remainder
                        };
                        (slot, BTreeSet::from([projection]))
                    })
                    .collect(),
                required: vec![
                    vec![Type::Line],
                    vec![Type::Unit],
                    vec![Type::Division],
                    vec![Type::Number],
                ],
                covered: Type::CONCRETE.to_vec(),
                same_output: false,
            })
            .collect();
        let groups = cyclic_groups(&domains, &mut constraints);
        let slots: Vec<BTreeSet<usize>> = groups
            .iter()
            .map(|group| {
                group
                    .iter()
                    .flat_map(|&i| constraints[i].sources.keys().copied())
                    .collect()
            })
            .collect();
        assert_eq!(
            slots,
            [
                BTreeSet::from([0, 1]),
                BTreeSet::from([2, 3, 4]),
                BTreeSet::from([5, 6]),
                BTreeSet::from([7, 8])
            ]
        );
    }

    #[test]
    fn implied_match_does_not_connect_pairs_to_a_triangle() {
        let domains = vec![Type::CONCRETE.to_vec(); 9];
        let pair = |slots: &[usize]| MatchConstraint {
            sources: slots
                .iter()
                .map(|&slot| (slot, BTreeSet::from([Projection::Direct])))
                .collect(),
            required: vec![
                vec![Type::Line],
                Type::CONCRETE
                    .into_iter()
                    .filter(|ty| *ty != Type::Line)
                    .collect(),
            ],
            covered: Type::CONCRETE.to_vec(),
            same_output: false,
        };
        let mut constraints = vec![
            pair(&[0, 1, 2, 3, 4, 5, 6]),
            pair(&[0, 1]),
            pair(&[2, 3]),
            pair(&[4, 5]),
            pair(&[6, 7]),
            pair(&[7, 8]),
            pair(&[8, 6]),
        ];
        remove_implied(&domains, &mut constraints);
        let groups = cyclic_groups(&domains, &mut constraints);
        assert_eq!(groups.len(), 1);
        let slots: BTreeSet<_> = groups[0]
            .iter()
            .flat_map(|&i| constraints[i].sources.keys().copied())
            .collect();
        assert_eq!(slots, BTreeSet::from([6, 7, 8]));
        let choices = representatives(6, &domains[6], constraints.iter());
        assert_eq!(choices.len(), 2);
        assert!(choices.contains(&Type::Line));
    }

    #[test]
    fn equal_choices_prioritize_the_binary_triangle() {
        let domains = vec![vec![Type::Line, Type::Unit]; 19];
        let edge = |slots: Vec<usize>| MatchConstraint {
            sources: slots
                .into_iter()
                .map(|slot| (slot, BTreeSet::from([Projection::Direct])))
                .collect(),
            required: vec![vec![Type::Line], vec![Type::Unit]],
            covered: vec![Type::Line, Type::Unit],
            same_output: false,
        };
        let mut constraints: Vec<_> = (0..8).map(|i| edge(vec![i, i + 8])).collect();
        constraints.push(edge((0..8).chain([16]).collect()));
        constraints.push(edge((8..=16).collect()));
        constraints.extend([edge(vec![16, 17]), edge(vec![17, 18]), edge(vec![18, 16])]);
        assert!(matches!(
            branch_class(&domains, &constraints),
            Some((16..=18, _))
        ));
    }

    #[test]
    fn contradictory_triples_need_no_choices_in_the_wide_matches() {
        let domains = vec![Type::CONCRETE.to_vec(); 16];
        let sources = |slots: Vec<usize>| {
            slots
                .into_iter()
                .map(|slot| (slot, BTreeSet::from([Projection::Direct])))
                .collect()
        };
        let constraints: Vec<_> = (0..2)
            .map(|skip| MatchConstraint {
                sources: sources((0..=12).filter(|&i| i != skip).collect()),
                required: vec![
                    vec![Type::Line],
                    Type::CONCRETE
                        .into_iter()
                        .filter(|ty| *ty != Type::Line)
                        .collect(),
                ],
                covered: Type::CONCRETE.to_vec(),
                same_output: false,
            })
            .collect();

        // Both wide matches become irrelevant as soon as both kinds
        // of supplier are fixed, even with many other slots unresolved.
        let mut fixed = domains.clone();
        fixed[2] = vec![Type::Line];
        fixed[3] = vec![Type::Unit];
        assert!(branch_class(&fixed, &constraints).is_none());

        check_contradictory_triples(domains, constraints, 12);
    }

    #[test]
    fn repeated_comparisons_do_not_add_search_choices() {
        let mut domains = vec![
            vec![
                Type::Line,
                Type::Division,
                Type::Conversion,
                Type::SteppedRange
            ];
            18
        ];
        domains.extend(vec![Type::CONCRETE.to_vec(); 4]);
        for copies in [1, 2] {
            let comparisons = (0..copies * 9)
                .map(|i| MatchConstraint {
                    sources: [i % 9, i % 9 + 9]
                        .into_iter()
                        .map(|slot| (slot, BTreeSet::from([Projection::Extract])))
                        .collect(),
                    same_output: true,
                    covered: vec![Type::String, Type::Int],
                    ..MatchConstraint::default()
                })
                .collect();
            let classes: Vec<_> = (0..domains.len()).collect();
            let mut constraints = comparison_constraints(&classes, comparisons);
            constraints.push(MatchConstraint {
                sources: (0..9)
                    .chain([18])
                    .map(|slot| (slot, BTreeSet::from([Projection::Direct])))
                    .collect(),
                required: vec![vec![Type::Line]],
                covered: Type::CONCRETE.to_vec(),
                same_output: false,
            });
            check_contradictory_triples(domains.clone(), constraints, 18);
        }
    }

    fn check_contradictory_triples(
        domains: Vec<Vec<Type>>,
        mut constraints: Vec<MatchConstraint>,
        first: usize,
    ) {
        let [a, b, c, d] = [first, first + 1, first + 2, first + 3];
        for slots in [[a, b, c], [a, b, d], [a, c, d]] {
            let types = vec![Type::Line, Type::Unit, Type::Boolean];
            constraints.push(MatchConstraint {
                sources: slots
                    .into_iter()
                    .map(|slot| (slot, BTreeSet::from([Projection::Direct])))
                    .collect(),
                required: types.iter().map(|ty| vec![ty.clone()]).collect(),
                covered: types,
                same_output: false,
            });
        }
        let mut trials = 0;
        let mut stack = vec![domains];
        while let Some(mut trial) = stack.pop() {
            trials += 1;
            assert!(trials <= 1 + 3 + 3 * 2);
            if propagate(&mut trial, &constraints).is_some() {
                let Some((slot, choices)) = branch_class(&trial, &constraints) else {
                    panic!("inconsistent triples admitted a witness");
                };
                assert!(slot >= first);
                for choice in choices {
                    trial[slot] = vec![choice];
                    stack.push(trial.clone());
                }
            }
        }
    }

    #[test]
    fn merging_aliases_preserves_distinct_constraints_once() {
        let mut term = Term::default();
        term.params.extend([0, 1]);
        term.remainder_params.extend([2]);
        term.payloads.extend([
            (3, Projection::Payload(Tag::Ok)),
            (3, Projection::Payload(Tag::Err)),
        ]);
        for _ in 0..8 {
            term.merge(term.clone());
            assert_eq!(term.params.len(), 2);
            assert_eq!(term.remainder_params.len(), 1);
            assert_eq!(term.payloads.len(), 2);
        }
    }
}
