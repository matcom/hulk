use Expr::{Construct, Lambda, Ref};
use Type::Data;
use hulk_core::{Constant, ExecutionError, Expr, Program, Type, Value};

fn r(n: &str) -> Expr {
    Expr::name(n)
}
fn num() -> Type {
    Type::named("Number")
}
fn text() -> Type {
    Type::named("String")
}
fn io(a: Type) -> Type {
    Data("IO".into(), vec![a])
}
fn pure(a: Type, x: Expr) -> Expr {
    Ref("pure".into(), vec![a]).call(vec![x])
}
fn bind(a: Type, b: Type, m: Expr, k: Expr) -> Expr {
    Ref("bind".into(), vec![a, b]).call(vec![m, k])
}
fn action(tag: &str, t: Type, fields: Vec<Expr>) -> Expr {
    Construct(tag.into(), vec![t], fields)
}
fn program(e: Expr) -> Program {
    Program::with_prelude(
        e,
        vec![
            ("x80".into(), Constant::Number(80.into())),
            ("x91".into(), Constant::Number(91.into())),
            ("zero".into(), Constant::Number(0.into())),
            (
                "negzero".into(),
                Constant::Number(-hulk_number::Number::from(0)),
            ),
            ("label".into(), Constant::Text("80 + 91 = ".into())),
        ],
    )
}
fn debug() -> Expr {
    let message = r("concat").call(vec![r("label"), r("showNumber").call(vec![r("x")])]);
    let next = Lambda(vec![], io(num()), Box::new(pure(num(), r("x"))));
    let write = action(
        "Write",
        num(),
        vec![Expr::tag("Stderr", vec![]), message, next],
    );
    Lambda(vec![("x".into(), num())], io(num()), Box::new(write))
        .call(vec![r("add").call(vec![r("x80"), r("x91")])])
}

#[test]
fn debug_returns_the_sum_and_bind_changes_the_result_type() {
    let p = program(debug());
    assert!(matches!(p.evaluate(), Ok(Value::Tag("Write", _))));
    let mut error = vec![];
    let mut output = vec![];
    assert!(matches!(
        p.execute(&mut std::io::empty(), &mut output, &mut error),
        Ok(Value::Number(x)) if x == 171.into()
    ));
    assert_eq!(error, b"80 + 91 = 171\n");
    assert!(output.is_empty());
    let show = Lambda(
        vec![("n".into(), num())],
        io(text()),
        Box::new(pure(text(), r("showNumber").call(vec![r("n")]))),
    );
    let q = program(bind(num(), text(), debug(), show));
    error.clear();
    assert!(
        matches!(q.execute(&mut std::io::empty(),&mut output,&mut error),Ok(Value::Text(s)) if &*s=="171")
    );
    assert_eq!(error, b"80 + 91 = 171\n");
}

#[test]
fn bind_reads_each_line_once_in_order_and_preserves_none() {
    let line = Data("Option".into(), vec![text()]);
    let read = || {
        action(
            "Read",
            line.clone(),
            vec![Ref("pure".into(), vec![line.clone()])],
        )
    };
    let pair = Data("Pair".into(), vec![]);
    let done = pure(pair.clone(), Expr::tag("Both", vec![r("a"), r("b")]));
    let next = |n: &str, body| {
        bind(
            line.clone(),
            pair.clone(),
            read(),
            Lambda(
                vec![(n.into(), line.clone())],
                io(pair.clone()),
                Box::new(body),
            ),
        )
    };
    let mut p = program(next("a", next("b", done)));
    p.data.push(hulk_core::Data {
        name: "Pair".into(),
        params: vec![],
        constructors: vec![("Both".into(), vec![line.clone(), line])],
    });
    for input in ["one\ntwo\nextra", "one"] {
        let mut bytes = input.as_bytes();
        let Value::Tag("Both", fields) = p
            .execute(&mut bytes, &mut vec![], &mut vec![])
            .unwrap_or_else(|e| panic!("{e:?}"))
        else {
            panic!()
        };
        assert!(
            matches!(&fields[0],Value::Tag("Some",v) if matches!(&v[0],Value::Text(s) if &**s=="one"))
        );
        if input == "one" {
            assert!(matches!(fields[1], Value::Tag("None", _)));
        } else {
            assert!(
                matches!(&fields[1],Value::Tag("Some",v) if matches!(&v[0],Value::Text(s) if &**s=="two"))
            );
            assert_eq!(bytes, b"extra");
        }
    }
}

#[test]
fn failure_skips_the_continuation() {
    let m = action("Fail", num(), vec![r("label")]);
    let k = Lambda(vec![("x".into(), num())], io(num()), Box::new(debug()));
    let mut err = vec![];
    assert!(matches!(
        program(bind(num(), num(), m, k)).execute(&mut std::io::empty(), &mut vec![], &mut err),
        Err(ExecutionError::Failure(_))
    ));
    assert!(err.is_empty());
}

#[test]
fn ill_typed_continuation_prevents_all_io() {
    let p = program(bind(
        num(),
        text(),
        debug(),
        Lambda(
            vec![("x".into(), num())],
            io(text()),
            Box::new(pure(text(), r("x"))),
        ),
    ));
    let mut err = vec![];
    assert!(matches!(
        p.execute(&mut std::io::empty(), &mut vec![], &mut err),
        Err(ExecutionError::Static(_))
    ));
    assert!(err.is_empty());
}

#[test]
fn opaque_types_and_linkage_are_checked() {
    assert!(
        program(Expr::Match(Box::new(r("x80")), vec![]))
            .check()
            .err()
            .unwrap_or_default()
            .contains("opaque")
    );
    assert!(
        program(r("add").call(vec![r("label"), r("x80")]))
            .check()
            .is_err()
    );
    assert!(
        Program::with_prelude(r("add"), vec![("add".into(), Constant::Number(1.into()))])
            .check()
            .is_err()
    );
    assert!(
        program(r("x80"))
            .execute(&mut std::io::empty(), &mut vec![], &mut vec![])
            .is_err()
    );
}

#[test]
fn native_arithmetic() {
    for (x, y, expected) in [
        ("x80", "zero", "Infinity"),
        ("x91", "negzero", "-Infinity"),
        ("zero", "zero", "NaN"),
    ] {
        let div = r("div").call(vec![r(x), r(y)]);
        assert!(
            matches!(program(r("showNumber").call(vec![div])).evaluate(),Ok(Value::Text(s)) if &*s==expected)
        );
    }
    let pow = r("pow").call(vec![r("x80"), r("zero")]);
    assert!(matches!(program(pow).evaluate(), Ok(Value::Number(x)) if x == 1.into()));
    let nan = || r("div").call(vec![r("zero"), r("zero")]);
    assert!(matches!(
        program(r("eqNumber").call(vec![nan(), nan()])).evaluate(),
        Ok(Value::Tag("False", _))
    ));
}

#[test]
fn exact_native_result_and_budget_exhaustion() {
    let power = |exponent: i32| {
        let expr = r("pow").call(vec![r("base"), r("exponent")]);
        Program::with_prelude(
            pure(num(), expr),
            vec![
                ("base".into(), Constant::Number(2.into())),
                ("exponent".into(), Constant::Number(exponent.into())),
            ],
        )
    };
    assert!(
        matches!(power(100).execute(&mut std::io::empty(),&mut vec![],&mut vec![]),
        Ok(Value::Number(n)) if n.to_string() == "1.267650600228229401496703205376e30")
    );
    assert!(matches!(
        power(hulk_number::MAX_INTEGER_BITS).evaluate(),
        Err(ExecutionError::Numeric(hulk_number::Error::ResourceLimit))
    ));
}
