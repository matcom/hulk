use crate::prelude::{NATIVES, OPAQUE};
use crate::{Arm, Data, Expr, Function, Params, Program, Type};
use std::collections::{HashMap, HashSet};

type Result<T> = std::result::Result<T, String>;
pub(crate) type Scope = HashMap<String, Type>;

fn distinct<'a>(names: impl IntoIterator<Item = &'a String>) -> Result<()> {
    let mut seen = HashSet::new();
    for name in names {
        if !seen.insert(name) {
            return Err(format!("duplicate binding {name}"));
        }
    }
    Ok(())
}

fn arity(name: &str, expected: usize, actual: usize) -> Result<()> {
    if expected != actual {
        return Err(format!("{name} expects {expected} arguments, got {actual}"));
    }
    Ok(())
}

fn require(expected: &Type, actual: &Type) -> Result<()> {
    if actual != expected {
        return Err(format!("expected {expected:?}, got {actual:?}"));
    }
    Ok(())
}

// Simultaneous substitution: a type argument can itself contain a caller's
// variable with the same spelling as one of the declaration's parameters.
pub(crate) fn subst(ty: &Type, params: &[String], args: &[Type]) -> Type {
    let replace = |t| subst(t, params, args);
    match ty {
        Type::Var(v) => params
            .iter()
            .zip(args)
            .find(|(p, _)| *p == v)
            .map_or_else(|| ty.clone(), |(_, a)| a.clone()),
        Type::Data(n, fields) => Type::Data(n.clone(), fields.iter().map(replace).collect()),
        Type::Arrow(inputs, output) => {
            Type::arrow(inputs.iter().map(replace).collect(), replace(output))
        }
    }
}

impl Program {
    pub(crate) fn types(&self) -> impl Iterator<Item = &Data> {
        self.data
            .iter()
            .chain(self.prelude.iter().flat_map(|p| &p.data))
    }

    fn functions(&self) -> impl Iterator<Item = &Function> {
        self.functions
            .iter()
            .chain(self.prelude.iter().flat_map(|p| &p.functions))
    }

    pub(crate) fn function(&self, name: &str) -> Option<&Function> {
        self.functions().find(|f| f.name == name)
    }

    pub fn check(&self) -> Result<Type> {
        self.check_with(&mut |_| {}, &mut |_| {})
    }

    /// Visit function bodies in declaration order, then the entry, each in postorder. The versioned Prelude is checked separately.
    pub(crate) fn check_with(
        &self,
        visit: &mut impl FnMut(&Type),
        capture: &mut dyn FnMut(&Scope),
    ) -> Result<Type> {
        let mut globals = HashSet::new();
        let mut register = |name: &str| {
            if globals.insert(name.to_owned()) {
                Ok(())
            } else {
                Err(format!("duplicate global {name}"))
            }
        };
        if let Some(p) = &self.prelude {
            for name in OPAQUE {
                register(name)?;
            }
            for native in NATIVES {
                register(native.name())?;
            }
            for (name, _) in &p.constants {
                register(name)?;
            }
        }
        for d in self.types() {
            register(&d.name)?;
            distinct(&d.params)?;
            for (name, fields) in &d.constructors {
                register(name)?;
                for t in fields {
                    self.validate(t, &d.params)?;
                }
            }
        }
        for f in self.functions() {
            register(&f.name)?;
            distinct(&f.params)?;
            self.signature(&f.inputs, &f.result, &f.params)?;
        }
        for (index, f) in self.functions().enumerate() {
            let mut ignore = |_: &Type| {};
            let record: &mut dyn FnMut(&Type) = if index < self.functions.len() {
                visit
            } else {
                &mut ignore
            };
            capture(&Scope::new());
            let scope = f.inputs.iter().cloned().collect();
            self.infer(&f.body, &scope, &f.params, record, capture)
                .and_then(|actual| require(&f.result, &actual))
                .map_err(|why| format!("in {}: {why}", f.name))?;
        }
        self.infer(&self.entry, &Scope::new(), &[], visit, capture)
    }

    fn signature(&self, inputs: &Params, result: &Type, vars: &[String]) -> Result<()> {
        distinct(inputs.iter().map(|(name, _)| name))?;
        for (_, t) in inputs {
            self.validate(t, vars)?;
        }
        self.validate(result, vars)
    }

    pub(crate) fn validate(&self, t: &Type, vars: &[String]) -> Result<()> {
        match t {
            Type::Var(v) if vars.contains(v) => Ok(()),
            Type::Var(v) => Err(format!("unbound type variable {v}")),
            Type::Data(n, args) => {
                let count = if self.prelude.is_some() && OPAQUE.contains(&n.as_str()) {
                    0
                } else {
                    self.types()
                        .find(|d| d.name == *n)
                        .ok_or_else(|| format!("unknown type {n}"))?
                        .params
                        .len()
                };
                arity(n, count, args.len())?;
                for a in args {
                    self.validate(a, vars)?;
                }
                Ok(())
            }
            Type::Arrow(inputs, output) => {
                for a in inputs {
                    self.validate(a, vars)?;
                }
                self.validate(output, vars)
            }
        }
    }

    fn infer(
        &self,
        expr: &Expr,
        scope: &Scope,
        vars: &[String],
        visit: &mut dyn FnMut(&Type),
        capture: &mut dyn FnMut(&Scope),
    ) -> Result<Type> {
        // A shallow source block can expand to several nested continuations.
        stacker::maybe_grow(128 * 1024, 2 * 1024 * 1024, || {
            let ty = self.infer_node(expr, scope, vars, visit, capture)?;
            visit(&ty);
            Ok(ty)
        })
    }

    fn infer_node(
        &self,
        expr: &Expr,
        scope: &Scope,
        vars: &[String],
        visit: &mut dyn FnMut(&Type),
        capture: &mut dyn FnMut(&Scope),
    ) -> Result<Type> {
        let mut infer = |e| self.infer(e, scope, vars, visit, capture);
        match expr {
            Expr::Ref(n, args) => {
                for a in args {
                    self.validate(a, vars)?;
                }
                if let Some(t) = scope.get(n) {
                    arity(n, 0, args.len())?;
                    return Ok(t.clone());
                }
                if let Some(f) = self.function(n) {
                    arity(n, f.params.len(), args.len())?;
                    let instance = |t| subst(t, &f.params, args);
                    return Ok(Type::arrow(
                        f.inputs.iter().map(|(_, t)| instance(t)).collect(),
                        instance(&f.result),
                    ));
                }
                arity(n, 0, args.len())?;
                if let Some(p) = &self.prelude {
                    if let Some((_, c)) = p.constants.iter().find(|(name, _)| name == n) {
                        return Ok(c.ty());
                    }
                    if let Some(op) = NATIVES.iter().find(|op| op.name() == n) {
                        return Ok(op.ty());
                    }
                }
                Err(format!("unbound reference {n}"))
            }
            Expr::Lambda(inputs, result, body) => {
                capture(scope);
                self.signature(inputs, result, vars)?;
                let mut local = scope.clone();
                local.extend(inputs.iter().cloned());
                require(result, &self.infer(body, &local, vars, visit, capture)?)?;
                Ok(Type::arrow(
                    inputs.iter().map(|(_, t)| t.clone()).collect(),
                    result.clone(),
                ))
            }
            Expr::Apply(callee, values) => {
                let Type::Arrow(inputs, result) = infer(callee)? else {
                    return Err("application requires a function".into());
                };
                arity("application", inputs.len(), values.len())?;
                for (t, e) in inputs.iter().zip(values) {
                    require(t, &infer(e)?)?;
                }
                Ok(*result)
            }
            Expr::Construct(name, args, fields) => {
                for a in args {
                    self.validate(a, vars)?;
                }
                for d in self.types() {
                    if let Some((_, types)) = d.constructors.iter().find(|(n, _)| n == name) {
                        arity(name, d.params.len(), args.len())?;
                        arity(name, types.len(), fields.len())?;
                        for (t, e) in types.iter().zip(fields) {
                            require(&subst(t, &d.params, args), &infer(e)?)?;
                        }
                        return Ok(Type::Data(d.name.clone(), args.clone()));
                    }
                }
                Err(format!("unknown constructor {name}"))
            }
            Expr::Match(subject, arms) => {
                let Type::Data(n, args) = infer(subject)? else {
                    return Err("match requires a data type".into());
                };
                let d = self
                    .types()
                    .find(|d| d.name == n)
                    .ok_or_else(|| format!("cannot match opaque type {n}"))?;
                let mut remaining: HashMap<_, _> =
                    d.constructors.iter().map(|(k, v)| (k, v)).collect();
                let mut result = None;
                for Arm(tag, names, body) in arms {
                    let fields = remaining
                        .remove(tag)
                        .ok_or_else(|| format!("unexpected or repeated branch {tag} for {n}"))?;
                    distinct(names)?;
                    arity(tag, fields.len(), names.len())?;
                    let mut local = scope.clone();
                    local.extend(
                        names
                            .iter()
                            .cloned()
                            .zip(fields.iter().map(|t| subst(t, &d.params, &args))),
                    );
                    let t = self.infer(body, &local, vars, visit, capture)?;
                    if let Some(prev) = &result {
                        require(prev, &t)?;
                    }
                    result = Some(t);
                }
                if let Some(k) = remaining.keys().min() {
                    return Err(format!("missing branch {k}"));
                }
                result.ok_or_else(|| "empty match has no result type".into())
            }
        }
    }
}
