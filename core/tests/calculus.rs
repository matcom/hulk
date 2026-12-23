use Expr::{Construct, Lambda, Match, Ref};
use Type::Var;
use hulk_core::{Arm, Data, Expr, Function, Program, Type, Value};

fn t(n: &str) -> Type {
    Type::named(n)
}
fn r(n: &str) -> Expr {
    Expr::name(n)
}
fn tag(n: &str) -> Expr {
    Expr::tag(n, vec![])
}
fn nat(n: usize) -> Expr {
    (0..n).fold(tag("Z"), |e, _| Expr::tag("S", vec![e]))
}

fn program(entry: Expr) -> Program {
    let mut p = Program::new(entry);
    p.data = vec![
        Data {
            name: "Nat".into(),
            params: vec![],
            constructors: vec![("Z".into(), vec![]), ("S".into(), vec![t("Nat")])],
        },
        Data {
            name: "Bool".into(),
            params: vec![],
            constructors: vec![("True".into(), vec![]), ("False".into(), vec![])],
        },
    ];
    p.functions.push(Function {
        name: "id".into(),
        params: vec!["A".into()],
        inputs: vec![("x".into(), Var("A".into()))],
        result: Var("A".into()),
        body: r("x"),
    });
    p
}

fn reject(p: Program, why: &str) {
    let Err(msg) = p.check() else {
        panic!("expected rejection: {why}")
    };
    assert!(msg.contains(why), "{msg}");
    assert!(p.evaluate().is_err());
}

#[test]
fn explicit_identity() {
    let id = || Ref("id".into(), vec![t("Bool")]);
    let p = program(id().call(vec![tag("True")]));
    assert_eq!(p.check(), Ok(t("Bool")));
    assert!(matches!(p.evaluate(), Ok(Value::Tag("True", _))));
    reject(program(id().call(vec![nat(0)])), "expected");
    reject(program(id().call(vec![])), "expects");
    reject(program(r("id")), "expects");
    reject(
        program(Ref("id".into(), vec![Var("T".into())])),
        "unbound type",
    );
}

#[test]
fn twice_applies_a_function_value() {
    let a = Var("A".into());
    let flip = Lambda(
        vec![("b".into(), t("Bool"))],
        t("Bool"),
        Box::new(Match(
            Box::new(r("b")),
            vec![
                Arm("True".into(), vec![], tag("False")),
                Arm("False".into(), vec![], tag("True")),
            ],
        )),
    );
    let mut p = program(Ref("twice".into(), vec![t("Bool")]).call(vec![flip, tag("True")]));
    p.functions.push(Function {
        name: "twice".into(),
        params: vec!["A".into()],
        inputs: vec![
            ("f".into(), Type::arrow(vec![a.clone()], a.clone())),
            ("x".into(), a.clone()),
        ],
        result: a,
        body: r("f").call(vec![r("f").call(vec![r("x")])]),
    });
    assert!(matches!(p.evaluate(), Ok(Value::Tag("True", _))));
}

#[test]
fn recursive_addition() {
    let mut p = program(r("add").call(vec![nat(2), nat(1)]));
    p.functions.push(Function {
        name: "add".into(),
        params: vec![],
        inputs: vec![("x".into(), t("Nat")), ("y".into(), t("Nat"))],
        result: t("Nat"),
        body: Match(
            Box::new(r("x")),
            vec![
                Arm("Z".into(), vec![], r("y")),
                Arm(
                    "S".into(),
                    vec!["k".into()],
                    Expr::tag("S", vec![r("add").call(vec![r("k"), r("y")])]),
                ),
            ],
        ),
    });
    let mut value = p.evaluate().unwrap_or_else(|e| panic!("{e}"));
    for _ in 0..3 {
        let Value::Tag("S", fields) = value else {
            panic!("missing successor")
        };
        value = fields[0].clone();
    }
    assert!(matches!(value, Value::Tag("Z", _)));
}

#[test]
fn mutual_recursion_and_only_the_selected_branch() {
    let mut p = program(r("odd").call(vec![nat(3)]));
    for (name, other, base) in [("odd", "even", "False"), ("even", "odd", "True")] {
        p.functions.push(Function {
            name: name.into(),
            params: vec![],
            inputs: vec![("x".into(), t("Nat"))],
            result: t("Bool"),
            body: Match(
                Box::new(r("x")),
                vec![
                    Arm("Z".into(), vec![], tag(base)),
                    Arm("S".into(), vec!["k".into()], r(other).call(vec![r("k")])),
                ],
            ),
        });
    }
    assert!(matches!(p.evaluate(), Ok(Value::Tag("True", _))));
}

#[test]
fn captured_binding_survives_shadowing() {
    let f = Type::arrow(vec![], t("Nat"));
    let capture = Lambda(
        vec![("x".into(), t("Nat"))],
        f.clone(),
        Box::new(Lambda(vec![], t("Nat"), Box::new(r("x")))),
    );
    let use_f = Lambda(
        vec![("f".into(), f), ("x".into(), t("Nat"))],
        t("Nat"),
        Box::new(r("f").call(vec![])),
    );
    let p = program(use_f.call(vec![capture.call(vec![nat(0)]), nat(1)]));
    assert!(matches!(p.evaluate(), Ok(Value::Tag("Z", _))));
}

#[test]
fn rejects_bad_declarations_even_if_unused() {
    let mut p = program(nat(0));
    p.functions[0].body = tag("True");
    reject(p, "in id");
    let mut p = program(nat(0));
    p.functions[0].params.push("A".into());
    reject(p, "duplicate binding");
    let mut p = program(nat(0));
    p.data[0].constructors.push(("id".into(), vec![]));
    reject(p, "duplicate global");
    let mut p = program(nat(0));
    p.data[0].constructors[1].1 = vec![t("Missing")];
    reject(p, "unknown type");
}

#[test]
fn checks_every_arm_and_constructor() {
    let m = |arms| program(Match(Box::new(nat(0)), arms));
    let zero = || Arm("Z".into(), vec![], nat(0));
    let succ = |e| Arm("S".into(), vec!["k".into()], e);
    reject(m(vec![zero()]), "missing branch");
    reject(m(vec![zero(), zero(), succ(nat(0))]), "repeated");
    reject(m(vec![zero(), succ(tag("True"))]), "expected");
    reject(m(vec![zero(), succ(r("missing"))]), "unbound");
    reject(m(vec![zero(), Arm("S".into(), vec![], nat(0))]), "expects");
    reject(program(tag("S")), "expects");
    reject(program(Expr::tag("S", vec![tag("True")])), "expected");
    reject(
        program(Construct("Z".into(), vec![t("Nat")], vec![])),
        "expects",
    );
    reject(program(nat(0).call(vec![])), "requires a function");
    reject(
        program(Lambda(
            vec![("a".into(), t("Nat")), ("a".into(), t("Nat"))],
            t("Nat"),
            Box::new(nat(0)),
        )),
        "duplicate",
    );
}

#[test]
fn translated_let_applies_the_lambda_to_the_outer_value() {
    let local = Lambda(
        vec![("x".into(), t("Nat"))],
        t("Nat"),
        Box::new(Expr::tag("S", vec![r("x")])),
    );
    let p = program(local.call(vec![nat(0)]));
    assert!(
        matches!(p.evaluate(), Ok(Value::Tag("S", fields)) if matches!(fields[0], Value::Tag("Z", _)))
    );
}
