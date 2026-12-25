use hulk_reference::{Type, Value, compile, run};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn evaluate(source: &str, input: &str) -> TestResult<(Value, String, String)> {
    let p = compile(source)?;
    let (mut out, mut err) = (vec![], vec![]);
    let value = run(&p, &mut input.as_bytes(), &mut out, &mut err)?;
    Ok((value, String::from_utf8(out)?, String::from_utf8(err)?))
}

#[test]
fn arithmetic() -> TestResult {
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
        ("1e400/1e400", "1"),
        ("1 / (-0e400)", "-Infinity"),
        ("81129638414606699710187514626049 ^ 0.5", "9007199254740993"),
        ("1 / (-6 % 3)", "-Infinity"),
        ("0.1+0.2", "0.30000000000000004"),
    ] {
        assert_eq!(compile(expr)?.result_type(), Type::Number);
        let (value, out, err) = evaluate(expr, "")?;
        assert_eq!(value.to_string(), expected, "{expr}");
        assert!(out.is_empty() && err.is_empty());
    }
    assert_eq!(
        evaluate("print((80 + 90) / 2); // comment", "")?,
        (Value::Unit, "85\n".into(), String::new())
    );
    assert_eq!(
        compile("print(80+91)/2")
            .err()
            .ok_or("expected failure")?
            .code,
        "operand_type"
    );
    Ok(())
}

#[test]
fn composition() -> TestResult {
    for (expr, result) in [
        ("1+2 @ 3*4 == \"312\"", true),
        ("true != false", true),
        ("() == {}", true),
        ("0 == -0", true),
        ("0/0 == 0/0", false),
        ("0/0 != 0/0", true),
        ("0/0 <= 3", false),
        ("0/0 < 3", false),
        ("3 > 0/0", false),
        ("3 >= 0/0", false),
        ("0/0 >= 0/0", false),
        ("\"a\" <= \"a\"", true),
        ("\"é\" > \"z\"", true),
        ("\"é\" == \"e\\u{301}\"", false),
        ("2 < 3", true),
        ("(3>=2)==true", true),
    ] {
        assert_eq!(evaluate(expr, "")?.0, Value::Boolean(result));
    }
    assert_eq!(
        evaluate("print(\"Passed:\" @@ (90 >= 85));", "")?.1,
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
        assert_eq!(
            compile(invalid).err().ok_or("expected failure")?.code,
            "operand_type"
        );
    }
    for expr in ["{ 42 }", "{ 42; }", "{{};{42;}}"] {
        assert_eq!(compile(expr)?.result_type(), Type::Number);
        assert_eq!(
            evaluate(expr, "")?.0,
            Value::Number(hulk_number::Number::from(42).into())
        );
    }
    assert_eq!(evaluate("{}", "")?.0, Value::Unit);
    assert_eq!(evaluate("print(() @@ true @ 2)", "")?.1, "() true2\n");
    Ok(())
}

#[test]
fn debug() -> TestResult {
    let source = "debug({\n    print(\"Average:\");\n    (80 + 91) / 2;\n});";
    assert_eq!(
        evaluate(source, "")?,
        (
            Value::Number("85.5".parse::<hulk_number::Number>()?.into()),
            "Average:\n".into(),
            "{ print(\"Average:\"); (80 + 91) / 2; } = 85.5\n".into()
        )
    );
    assert_eq!(
        evaluate("debug( (1+// reason\n  2) *\t  3 )", "")?.2,
        "(1+ 2) * 3 = 9\n"
    );
    let literal = r#""a  // b\n\t\"\\\u{1F642}""#;
    assert_eq!(
        evaluate(&format!("debug({literal})"), "")?.2,
        format!("{literal} = \"a  // b\\n\\t\\\"\\\\🙂\"\n")
    );
    assert_eq!(
        evaluate("debug(debug(1)+debug(2))", "")?.2,
        "1 = 1\n2 = 2\ndebug(1)+debug(2) = 3\n"
    );
    Ok(())
}

#[test]
fn lines() -> TestResult {
    for (input, expected) in [
        ("\n", ""),
        (" \t\r\n", " \t"),
        ("🙂", "🙂"),
        ("end\r", "end\r"),
    ] {
        assert_eq!(
            evaluate("readLine()!", input)?.0,
            Value::Text(expected.to_owned().into())
        );
    }
    assert_eq!(evaluate("readLine()", "")?.0, Value::Line(None));
    assert_eq!(
        evaluate("readLine()", "\n")?.0,
        Value::Line(Some(String::new().into()))
    );
    for (input, expected) in [
        ("Ada\nLovelace\n", "Ada Lovelace\n"),
        ("Hello\nWorld", "Hello World\n"),
    ] {
        assert_eq!(
            evaluate("print(readLine()! @@ readLine()!);", input)?,
            (Value::Unit, expected.into(), String::new())
        );
    }
    assert_eq!(
        evaluate("debug({readLine();readLine()!})", "a\nb\nc\n")?.0,
        Value::Text("b".to_owned().into())
    );
    assert_eq!(
        evaluate("{readLine()}!", "a\nb\n")?.0,
        Value::Text("a".to_owned().into())
    );
    assert_eq!(
        compile("{ print(readLine()!); print(80 + 91) / 2; }")
            .err()
            .ok_or("expected failure")?
            .code,
        "operand_type"
    );
    Ok(())
}

#[test]
fn failure_stops_effects() -> TestResult {
    let source = "{print(readLine()!); debug(1);\n debug(readLine()!); print(2)}";
    let p = compile(source)?;
    let (mut out, mut err) = (vec![], vec![]);
    let failure = run(&p, &mut "only".as_bytes(), &mut out, &mut err)
        .err()
        .ok_or("expected failure")?;
    assert_eq!(failure.code, "empty_option");
    assert_eq!(
        (failure.span.start.line, failure.span.start.column),
        (2, 18)
    );
    assert!(failure.message.contains("readLine()!"));
    assert_eq!(out, b"only\n");
    assert_eq!(err, b"1 = 1\n");
    let p = compile("print(readLine()! @@ readLine()!)")?;
    let mut out = vec![];
    assert_eq!(
        run(&p, &mut "only".as_bytes(), &mut out, &mut vec![])
            .err()
            .ok_or("expected failure")?
            .code,
        "empty_option"
    );
    assert!(out.is_empty());
    assert_eq!(
        run(&p, &mut &[0xff][..], &mut out, &mut vec![])
            .err()
            .ok_or("expected failure")?
            .code,
        "io"
    );
    Ok(())
}

#[test]
fn malformed() -> TestResult {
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
        assert_eq!(
            compile(s).err().ok_or("expected failure")?.phase,
            "parse",
            "{s}"
        );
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
        assert_eq!(
            compile(s).err().ok_or("expected failure")?.phase,
            "lex",
            "{s}"
        );
    }
    for s in [
        "print()",
        "print(1,2)",
        "debug()",
        "debug(1,2)",
        "readLine(2)",
    ] {
        assert_eq!(
            compile(s).err().ok_or("expected bad arity")?.code,
            "arity",
            "{s}"
        );
    }
    for s in ["PRINT(2)", "1!", "readLine()!!", "print(readLine())"] {
        assert_eq!(
            compile(s).err().ok_or("expected failure")?.phase,
            "check",
            "{s}"
        );
    }
    for s in ["(".repeat(20000), "1+".repeat(20000)] {
        assert_eq!(
            compile(&s).err().ok_or("expected failure")?.code,
            "nesting_limit"
        );
    }
    Ok(())
}
