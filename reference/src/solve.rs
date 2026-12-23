//! Exact finite-domain inference. Domain bits encode alternatives for one type variable.
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
pub(crate) type Var = usize;
pub(crate) type Domain = u16;
pub(crate) type ValueId = u8;
pub(crate) fn bits(mut x: Domain) -> impl Iterator<Item = ValueId> {
    std::iter::from_fn(move || {
        if x == 0 {
            return None;
        }
        let t = x.trailing_zeros() as ValueId;
        x &= x - 1;
        Some(t)
    })
}

struct Factor {
    keys: Vec<Var>,
    rows: Vec<Vec<ValueId>>,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Failure {
    Conflict,
    Limit,
}
use Failure::*;
#[derive(Default)]
pub(crate) struct System {
    pub(crate) domains: Vec<Domain>,
    factors: Vec<Factor>,
    work: usize,
    cells: usize,
    failed: Option<Var>,
}
// Cumulative, including intermediate and reverse tables. Charge at least
// one cell per tuple, even if projection removes every column.
const MAX_CELLS: usize = 1_000_000;
const MAX_WORK: usize = 8_000_000;
const MAX_TABLE: usize = 65_536;
const MAX_VARIABLES: usize = 65_536;
impl System {
    pub(crate) fn var(&mut self, d: Domain) -> Var {
        let v = self.domains.len();
        self.domains.push(d);
        v
    }

    pub(crate) fn restrict(&mut self, v: Var, p: impl Fn(ValueId) -> bool) {
        self.domains[v] = bits(self.domains[v])
            .filter(|t| p(*t))
            .fold(0, |m, t| m | 1 << t);
    }

    pub(crate) fn relation(
        &mut self,
        keys: &[Var],
        allowed: impl Fn(&[ValueId]) -> bool,
    ) -> Result<(), Failure> {
        // The builder emits at most ternary factors (including disjunction chains).
        if keys.len() > 3 || self.domains.len() > MAX_VARIABLES {
            return Err(Limit);
        }

        let mut scope = keys.to_vec();
        scope.sort();
        scope.dedup();
        let size: usize = scope
            .iter()
            .map(|&v| self.domains[v].count_ones() as usize)
            .product();
        self.charge(size * keys.len() + 1)?;
        self.reserve(size.max(1), scope.len())?;
        let mut rows = Vec::new();
        let mut trial = vec![0; scope.len()];
        let order: Vec<_> = keys
            .iter()
            .map(|k| scope.partition_point(|v| v < k))
            .collect();
        let mut args = vec![0; keys.len()];

        enumerate(&scope, &self.domains, &mut trial, 0, &mut |vals| {
            for (x, i) in args.iter_mut().zip(&order) {
                *x = vals[*i]
            }
            if allowed(&args) {
                rows.push(vals.to_vec())
            }
        });
        if rows.len() != size {
            self.factors.push(Factor { keys: scope, rows })
        }
        Ok(())
    }

    pub(crate) fn charge(&mut self, ops: usize) -> Result<(), Failure> {
        self.work = self.work.saturating_add(ops);
        if self.work > MAX_WORK {
            Err(Limit)
        } else {
            Ok(())
        }
    }

    fn reserve(&mut self, rows: usize, width: usize) -> Result<(), Failure> {
        self.cells = self.cells.saturating_add(rows.saturating_mul(width.max(1)));
        if rows > MAX_TABLE || self.cells > MAX_CELLS {
            return Err(Limit);
        }
        Ok(())
    }

    pub(crate) fn propagate(&mut self) -> Result<(), Failure> {
        if self.domains.len() > MAX_VARIABLES {
            return Err(Limit);
        }
        // Relations on identical scopes must agree on entire rows.
        let mut factors = BTreeMap::<Vec<Var>, Factor>::new();
        for f in std::mem::take(&mut self.factors) {
            self.charge(f.rows.len() * f.keys.len() + 1)?;
            if let Some(old) = factors.get_mut(&f.keys) {
                self.charge(old.rows.len() * f.keys.len())?;
                old.rows.retain(|r| f.rows.binary_search(r).is_ok());
            } else {
                factors.insert(f.keys.clone(), f);
            }
        }
        self.factors = factors.into_values().collect();
        if let Some(v) = self.domains.iter().position(|&d| d == 0) {
            self.failed = Some(v);
            return Err(Conflict);
        }
        let n = self.domains.len();
        let mut adj = vec![BTreeSet::new(); n];

        for (i, f) in self.factors.iter().enumerate() {
            for &v in &f.keys {
                adj[v].insert(i);
            }
        }
        let mut q: VecDeque<_> = (0..self.factors.len()).collect();
        let mut queued = vec![true; self.factors.len()];
        while let Some(i) = q.pop_front() {
            queued[i] = false;
            self.charge(self.factors[i].rows.len() * self.factors[i].keys.len())?;
            let f = &mut self.factors[i];
            let mut support = vec![0; f.keys.len()];
            f.rows.retain(|r| {
                if r.iter()
                    .zip(&f.keys)
                    .any(|(&t, &v)| self.domains[v] & (1 << t) == 0)
                {
                    return false;
                }
                for (s, &t) in support.iter_mut().zip(r) {
                    *s |= 1 << t
                }
                true
            });
            if f.rows.is_empty() {
                // Keep the contradiction for the final verdict. Dropping
                // support to zero here would erase concrete operands and
                // prevent unrelated components from reaching a fixed point.
                let &v = f.keys.first().ok_or(Conflict)?;
                self.failed.get_or_insert(v);
                continue;
            }
            for (&k, m) in f.keys.iter().zip(support) {
                if m != self.domains[k] {
                    self.domains[k] = m;
                    for &j in &adj[k] {
                        if j != i && !queued[j] {
                            queued[j] = true;
                            q.push_back(j)
                        }
                    }
                }
            }
        }
        Ok(())
    }
    // On failure, identify declarations in the inconsistent component.
    // Reuse the original factors, since elimination drops fixed columns.
    pub(crate) fn conflicting_variables(&self) -> Vec<bool> {
        let mut linked = vec![Vec::new(); self.domains.len()];
        for f in &self.factors {
            for edge in f.keys.windows(2) {
                linked[edge[0]].push(edge[1]);
                linked[edge[1]].push(edge[0]);
            }
        }
        let mut found = vec![false; self.domains.len()];
        let mut todo: Vec<_> = self.failed.into_iter().collect();
        while let Some(v) = todo.pop() {
            if !std::mem::replace(&mut found[v], true) {
                todo.extend(&linked[v]);
            }
        }
        found
    }

    pub(crate) fn solve(&mut self) -> Result<(), Failure> {
        self.solve_remaining()?;
        if self.failed.is_some() {
            Err(Conflict)
        } else {
            Ok(())
        }
    }

    // Only for diagnostics after failure. The empty factors still identify
    // conflicting declarations, but do not participate in residual joins.
    pub(crate) fn solve_remaining(&mut self) -> Result<(), Failure> {
        self.propagate()?;
        let n = self.domains.len();
        self.charge(
            self.factors
                .iter()
                .map(|f| f.rows.len() * f.keys.len() * (f.keys.len() + Domain::BITS as usize))
                .sum(),
        )?;
        // Each row with the other columns fixed splits a domain into two
        // classes. Values that survive every split together are interchangeable.
        let mut classes: Vec<Vec<Domain>> = self.domains.iter().map(|&m| vec![m]).collect();
        for f in &self.factors {
            for (i, &v) in f.keys.iter().enumerate() {
                let buckets = &mut classes[v];
                if buckets.len() == self.domains[v].count_ones() as usize {
                    continue;
                }
                let mut fibers = BTreeMap::new();
                for row in &f.rows {
                    let mut rest = row.clone();
                    let value = rest.remove(i);
                    *fibers.entry(rest).or_insert(0u16) |= 1 << value;
                }
                for &yes in fibers.values() {
                    for j in 0..buckets.len() {
                        let group = buckets[j];
                        if group & yes != 0 && group & !yes != 0 {
                            buckets[j] = group & yes;
                            buckets.push(group & !yes);
                        }
                    }
                }
            }
        }
        let mut reduced: Vec<Domain> = classes
            .iter()
            .map(|groups| groups.iter().fold(0, |m, &g| m | (g & g.wrapping_neg())))
            .collect();
        // Remove fixed columns. Store joins for a reverse pass that retains only
        // tuples extendable to a joint solution, including cyclic components.
        let mut tables = Vec::new();
        let mut adj = vec![BTreeSet::new(); n];
        for i in 0..self.factors.len() {
            let f = &self.factors[i];
            let keys: Vec<_> = f
                .keys
                .iter()
                .copied()
                .filter(|v| reduced[*v].count_ones() > 1)
                .collect();
            if keys.len() < 2 || f.rows.is_empty() {
                continue;
            }
            for &v in &keys {
                adj[v].insert(tables.len());
            }
            // The original rows stay live for diagnostics and defaulting.
            // Charge the maximum projected size before building the copy.
            self.reserve(f.rows.len(), keys.len())?;
            let f = &self.factors[i];
            let rows: HashSet<Vec<ValueId>> = f
                .rows
                .iter()
                .filter(|r| {
                    r.iter()
                        .zip(&f.keys)
                        .all(|(&t, &v)| reduced[v] & (1 << t) != 0)
                })
                .map(|r| {
                    r.iter()
                        .zip(&f.keys)
                        .filter_map(|(&t, &v)| (reduced[v].count_ones() > 1).then_some(t))
                        .collect()
                })
                .collect();
            tables.push((keys, rows));
        }
        let mut order = BTreeSet::new();
        let mut score = vec![0; n];
        let mut neighbors = vec![BTreeSet::new(); n];
        for (keys, _) in &tables {
            for &v in keys {
                neighbors[v].extend(keys.iter().copied().filter(|&j| j != v))
            }
        }
        for v in 0..n {
            if !adj[v].is_empty() {
                score[v] = neighbors[v].len();
                order.insert((score[v], v));
            }
        }
        let mut trace = Vec::new();
        let mut pos = vec![0; n];
        while let Some((_, v)) = order.pop_first() {
            let mut keys = vec![v];
            keys.extend(&neighbors[v]);
            let mut size = 1;
            for (i, &k) in keys.iter().enumerate() {
                pos[k] = i;
                size *= reduced[k].count_ones() as usize;
                if size > MAX_TABLE {
                    return Err(Limit);
                }
            }
            self.reserve(size, keys.len())?;
            self.reserve(size, keys.len() - 1)?;
            self.charge(size.saturating_mul(
                keys.len() + adj[v].iter().map(|&i| tables[i].0.len()).sum::<usize>(),
            ))?;
            let mut checks = Vec::new();
            for idx in std::mem::take(&mut adj[v]) {
                let (scope, rows) = std::mem::take(&mut tables[idx]);
                for &k in &scope {
                    adj[k].remove(&idx);
                }
                checks.push((
                    scope.iter().map(|k| pos[*k]).collect::<Vec<_>>(),
                    rows,
                    vec![0; scope.len()],
                ));
            }
            let mut good = Vec::new();
            let mut projected = HashSet::new();
            enumerate(&keys, &reduced, &mut vec![0; keys.len()], 0, &mut |tuple| {
                for (indices, rows, buf) in &mut checks {
                    for (b, &i) in buf.iter_mut().zip(indices.iter()) {
                        *b = tuple[i]
                    }
                    if !rows.contains(buf) {
                        return;
                    }
                }
                good.push(tuple.to_vec());
                projected.insert(tuple[1..].to_vec());
            });
            if good.is_empty() {
                self.failed = Some(v);
                return Err(Conflict);
            }
            let rest = &keys[1..];
            for &k in rest {
                adj[k].insert(tables.len());
                order.remove(&(score[k], k));
                neighbors[k].remove(&v);
                neighbors[k].extend(rest.iter().copied().filter(|&j| j != k));
                score[k] = neighbors[k].len();
                order.insert((score[k], k));
            }
            tables.push((rest.to_vec(), projected));
            trace.push((keys, good));
        }
        let mut support: BTreeMap<Var, HashSet<Vec<ValueId>>> = BTreeMap::new();
        let mut rank = vec![0; n];
        for (i, (keys, _)) in trace.iter().enumerate() {
            rank[keys[0]] = i
        }
        let mut needs = vec![vec![]; n];
        for (keys, _) in &trace {
            if let Some(&parent) = keys[1..].iter().min_by_key(|&&k| rank[k]) {
                needs[parent].push(keys.clone())
            }
        }
        for (keys, mut good) in trace.into_iter().rev() {
            let v = keys[0];
            if let Some(allowed) = support.remove(&v) {
                good.retain(|t| allowed.contains(&t[1..]))
            }
            reduced[v] = good.iter().fold(0, |m, r| m | 1 << r[0]);
            for (i, &k) in keys.iter().enumerate() {
                pos[k] = i
            }
            for child in &needs[v] {
                self.charge(child.len() * good.len())?;
                self.reserve(good.len(), child.len() - 1)?;
                let rows = good
                    .iter()
                    .map(|r| child[1..].iter().map(|k| r[pos[*k]]).collect())
                    .collect();
                support.insert(child[0], rows);
            }
        }
        for (i, buckets) in classes.iter().enumerate() {
            self.domains[i] = buckets
                .iter()
                .filter(|&&m| m & reduced[i] != 0)
                .fold(0, |d, m| d | m);
        }
        Ok(())
    }
}

fn enumerate(
    keys: &[Var],
    d: &[Domain],
    a: &mut [ValueId],
    i: usize,
    visit: &mut impl FnMut(&[ValueId]),
) {
    if i == keys.len() {
        visit(a);
        return;
    }
    for t in bits(d[keys[i]]) {
        a[i] = t;
        enumerate(keys, d, a, i + 1, visit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_supported_value_matches_exhaustive_enumeration() -> Result<(), Failure> {
        let mut seed = 1009u64;
        let mut rnd = |m: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 32) as usize % m
        };
        let mut counts = [0; 3];
        for _ in 0..5000 {
            let mut sys = System::default();
            let n = 2 + rnd(5);
            for _ in 0..n {
                sys.var(7);
            }
            let mut tests = vec![];
            for _ in 0..1 + rnd(12) {
                let a = rnd(n);
                let b = rnd(n);
                let mask = rnd(512);
                tests.push((a, b, mask));
                sys.relation(&[a, b], |v| mask & (1 << (3 * v[0] + v[1])) != 0)?;
            }
            let mut exact = vec![0; n];
            let mut solutions = 0usize;
            for i in 0..3usize.pow(n as u32) {
                let val = |j| i / 3usize.pow(j as u32) % 3;
                if tests
                    .iter()
                    .all(|&(a, b, m)| m & (1 << (3 * val(a) + val(b))) != 0)
                {
                    solutions += 1;
                    for (j, d) in exact.iter_mut().enumerate() {
                        *d |= 1 << val(j)
                    }
                }
            }
            counts[solutions.min(2)] += 1;
            let result = sys.solve();
            if solutions == 0 {
                assert_eq!(result, Err(Failure::Conflict))
            } else {
                assert_eq!(result, Ok(()));
                assert_eq!(sys.domains, exact)
            }
        }

        assert!(counts.iter().all(|&n| n > 0));
        Ok(())
    }

    #[test]
    fn restore_classes_after_cyclic_elimination() -> Result<(), Failure> {
        // Three binary classes, each represented by two interchangeable values.
        let mut s = System::default();
        for _ in 0..3 {
            s.var(15);
        }
        for pair in [[0, 1], [1, 2]] {
            s.relation(&pair, |v| v[0] / 2 == v[1] / 2)?;
        }
        s.relation(&[2, 0], |v| v[0] < 2 || v[1] < 2)?;
        s.solve()?;
        assert_eq!(s.domains, [3, 3, 3]);
        Ok(())
    }

    #[test]
    fn duplicates_and_independent_pairs_leave_a_contradictory_triangle() -> Result<(), Failure> {
        let mut s = System::default();
        for _ in 0..203 {
            s.var(3);
        }
        for i in (0..200).step_by(2) {
            for _ in 0..10 {
                s.relation(&[i, i + 1], |r| r[0] != r[1])?;
            }
        }
        for pair in [[200, 201], [201, 202], [202, 200]] {
            s.relation(&pair, |r| r[0] != r[1])?;
        }
        s.propagate()?;
        assert_eq!(s.factors.len(), 103);
        assert_eq!(s.solve(), Err(Failure::Conflict));
        Ok(())
    }

    #[test]
    fn bound_width_and_total_cost_separately() -> Result<(), Failure> {
        let mut s = System::default();
        for i in 0..18 {
            s.var(3);
            for j in 0..i {
                s.relation(&[i, j], |v| v != [1, 1])?;
            }
        }
        assert_eq!(s.solve(), Err(Failure::Limit));
        let mut chain = System::default();
        for _ in 0..10000 {
            chain.var(3);
        }
        for i in 1..10000 {
            chain.relation(&[i - 1, i], |r| r[0] != r[1])?;
        }
        chain.solve()?;
        assert!(chain.domains.iter().all(|&m| m == 3));
        let mut tiny = System::default();
        tiny.var(3);
        tiny.cells = MAX_CELLS - 1;
        assert_eq!(tiny.relation(&[0], |_| true), Err(Failure::Limit));
        tiny.work = MAX_WORK;
        assert_eq!(tiny.propagate(), Ok(()));
        assert_eq!(tiny.charge(1), Err(Failure::Limit));
        Ok(())
    }

    #[test]
    fn reduced_tables_also_consume_cells() -> Result<(), Failure> {
        let mut s = System::default();
        for _ in 0..2 {
            s.var(Domain::MAX);
        }
        // This leaves room for the original, joins and projections only.
        s.cells = 998_672;
        s.relation(&[0, 1], |r| r[0] != r[1])?;
        assert_eq!(s.solve(), Err(Failure::Limit));
        Ok(())
    }
}
