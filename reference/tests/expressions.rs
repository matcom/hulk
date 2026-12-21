use hulk_reference::{Type, Value, compile, run};

fn evaluate(source: &str, input: &str) -> (Value, String, String) {
    let p = compile(source).unwrap();
    let (mut out, mut err) = (vec![], vec![]);
    let value = run(&p, &mut input.as_bytes(), &mut out, &mut err).unwrap();
    (
        value,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn arithmetic() {
    for (expr, expected) in [
        ("(80 + 90) / 2", "85"),
        ("-2 ^ 2", "-4"),
        ("2 ^ 3 ^ 2", "512"),
        ("2^-2", "0.25"),
        ("10-6-2", "2"),
        ("16/4*2", "8"),
        ("7+12%5*3", "13"),
        ("-7%5", "-2"),
        ("1/0", "Infinity"),
        ("1/-0", "-Infinity"),
        ("0/0", "NaN"),
        ("1%0", "NaN"),
        ("-0", "-0"),
        ("1e-6", "0.000001"),
        ("1e-7", "1e-7"),
        ("1e20", "100000000000000000000"),
        ("1e21", "1e21"),
        ("0.1+0.2", "0.30000000000000004"),
    ] {
        assert_eq!(compile(expr).unwrap().result_type(), Type::Number);
        let (value, out, err) = evaluate(expr, "");
        assert_eq!(value.to_string(), expected, "{expr}");
        assert!(out.is_empty() && err.is_empty());
    }
    assert_eq!(
        evaluate("print((80 + 90) / 2); // comment", ""),
        (Value::Unit, "85\n".into(), String::new())
    );
    assert_eq!(compile("print(80+91)/2").unwrap_err().code, "operand_type");
}

#[test]
fn composition() {
    for (expr, result) in [
        ("1+2 @ 3*4 == \"312\"", true),
        ("true != false", true),
        ("() == {}", true),
        ("0 == -0", true),
        ("0/0 == 0/0", false),
        ("0/0 != 0/0", true),
        ("0/0 <= 3", false),
        ("\"é\" > \"z\"", true),
        ("\"é\" == \"e\\u{301}\"", false),
        ("2 < 3", true),
        ("(3>=2)==true", true),
    ] {
        assert_eq!(evaluate(expr, "").0, Value::Boolean(result));
    }
    assert_eq!(
        evaluate("print(\"Passed:\" @@ (90 >= 85));", "").1,
        "Passed: true\n"
    );
    for invalid in [
        "print(\"Passed:\" @@ 90 >= 85);",
        "{ print(\"Average:\"); print(80 + 91) / 2; }",
        "{ print(\"Average:\"); print(80 + 91); } / 2;",
        "true < false",
        "{} >= ()",
        "1 == \"1\"",
        "1 + true",
    ] {
        assert_eq!(compile(invalid).unwrap_err().code, "operand_type");
    }
    for expr in ["{ 42 }", "{ 42; }", "{{};{42;}}"] {
        assert_eq!(compile(expr).unwrap().result_type(), Type::Number);
        assert_eq!(evaluate(expr, "").0, Value::Number(42.0));
    }
    assert_eq!(evaluate("{}", "").0, Value::Unit);
    assert_eq!(evaluate("print(() @@ true @ 2)", "").1, "() true2\n");
}

#[test]
fn debug() {
    let source = "debug({\n    print(\"Average:\");\n    (80 + 91) / 2;\n});";
    assert_eq!(
        evaluate(source, ""),
        (
            Value::Number(85.5),
            "Average:\n".into(),
            "{ print(\"Average:\"); (80 + 91) / 2; } = 85.5\n".into()
        )
    );
    assert_eq!(
        evaluate("debug( (1+// reason\n  2) *\t  3 )", "").2,
        "(1+ 2) * 3 = 9\n"
    );
    let literal = r#""a  // b\n\t\"\\\u{1F642}""#;
    assert_eq!(
        evaluate(&format!("debug({literal})"), "").2,
        format!("{literal} = \"a  // b\\n\\t\\\"\\\\🙂\"\n")
    );
    assert_eq!(
        evaluate("debug(debug(1)+debug(2))", "").2,
        "1 = 1\n2 = 2\ndebug(1)+debug(2) = 3\n"
    );
}

#[test]
fn lines() {
    for (input, expected) in [
        ("\n", ""),
        (" \t\r\n", " \t"),
        ("🙂", "🙂"),
        ("end\r", "end\r"),
    ] {
        assert_eq!(
            evaluate("readLine()!", input).0,
            Value::Text(expected.into())
        );
    }
    assert_eq!(evaluate("readLine()", "").0, Value::Line(None));
    assert_eq!(
        evaluate("readLine()", "\n").0,
        Value::Line(Some(String::new()))
    );
    for (input, expected) in [
        ("Ada\nLovelace\n", "Ada Lovelace\n"),
        ("Hello\nWorld", "Hello World\n"),
    ] {
        assert_eq!(
            evaluate("print(readLine()! @@ readLine()!);", input),
            (Value::Unit, expected.into(), String::new())
        );
    }
    assert_eq!(
        evaluate("debug({readLine();readLine()!})", "a\nb\nc\n").0,
        Value::Text("b".into())
    );
    assert_eq!(
        evaluate("{readLine()}!", "a\nb\n").0,
        Value::Text("a".into())
    );
    assert_eq!(
        compile("{ print(readLine()!); print(80 + 91) / 2; }")
            .unwrap_err()
            .code,
        "operand_type"
    );
}

#[test]
fn failure_stops_effects() {
    let source = "{print(readLine()!); debug(1);\n debug(readLine()!); print(2)}";
    let p = compile(source).unwrap();
    let (mut out, mut err) = (vec![], vec![]);
    let failure = run(&p, &mut "only".as_bytes(), &mut out, &mut err).unwrap_err();
    assert_eq!(failure.code, "empty_option");
    assert_eq!(
        (failure.span.start.line, failure.span.start.column),
        (2, 18)
    );
    assert!(failure.message.contains("readLine()!"));
    assert_eq!(out, b"only\n");
    assert_eq!(err, b"1 = 1\n");
    let p = compile("print(readLine()! @@ readLine()!)").unwrap();
    let mut out = vec![];
    assert_eq!(
        run(&p, &mut "only".as_bytes(), &mut out, &mut vec![])
            .unwrap_err()
            .code,
        "empty_option"
    );
    assert!(out.is_empty());
    assert_eq!(
        run(&p, &mut &[0xff][..], &mut out, &mut vec![])
            .unwrap_err()
            .code,
        "io"
    );
}

#[test]
fn malformed() {
    for s in [
        "",
        " // empty",
        "(1",
        "1)",
        "1;;",
        "{1;;}",
        "{;}",
        "{1\n2}",
        "1\n2",
        "1 +",
        "print(1,)",
        "!",
        "1<2<3",
        "1==2!=3",
        "1<=2==true",
    ] {
        assert_eq!(compile(s).unwrap_err().phase, "parse", "{s}");
    }
    for s in [
        "$",
        "1e+",
        "2.",
        "\"unfinished",
        "\"\\r\"",
        "\"\\u{}\"",
        "\"\\u{D800}\"",
        "\"\\u{110000}\"",
        "\"\\u{0000000}\"",
    ] {
        assert_eq!(compile(s).unwrap_err().phase, "lex", "{s}");
    }
    for s in [
        "print()",
        "debug(1,2)",
        "readLine(2)",
        "PRINT(2)",
        "1!",
        "readLine()!!",
        "print(readLine())",
    ] {
        assert_eq!(compile(s).unwrap_err().phase, "check", "{s}");
    }
    for s in ["(".repeat(20000), "1+".repeat(20000)] {
        assert_eq!(compile(&s).unwrap_err().code, "nesting_limit");
    }
}
