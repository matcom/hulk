use hulk_core::{ExecutionError, Value};
use hulk_frontend::compile;

fn output(source: &str, input: &str, stdout: &str, stderr: &str) {
    let program = compile(source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
    let (mut out, mut err) = (vec![], vec![]);
    let value = program
        .execute(&mut input.as_bytes(), &mut out, &mut err)
        .unwrap_or_else(|e| panic!("{source}: {e:?}"));
    assert!(matches!(value, Value::Tag("MkUnit", _)));
    assert_eq!(String::from_utf8_lossy(&out), stdout, "{source}");
    assert_eq!(String::from_utf8_lossy(&err), stderr, "{source}");
}

#[test]
fn arithmetic_and_printed_forms() {
    for (expr, value) in [
        ("2^3^2", "512"),
        ("-2^-2", "-0.25"),
        ("(-2)^2", "4"),
        ("10-6-2", "2"),
        ("8/4*2", "4"),
        ("-7%3", "-1"),
        ("1/0", "Infinity"),
        ("1/-0", "-Infinity"),
        ("0/0", "NaN"),
        ("1%0", "NaN"),
        ("1.25E+2", "125"),
        ("-0", "-0"),
        ("1e-6", "0.000001"),
        ("1e-7", "1e-7"),
        ("1e20", "100000000000000000000"),
        ("1e21", "1e21"),
        ("9007199254740992.0 + 1", "9007199254740993"),
        ("9.007199254740993e15 - 9007199254740992", "1"),
        ("9007199254740993 * 3", "27021597764222979"),
        ("9007199254740993 + 0.5", "9007199254740994"),
        ("9007199254740992.500001", "9007199254740993"),
        ("1e400 / 1e400", "1"),
        ("1 / (-0e400)", "-Infinity"),
        ("1 / (-6 % 3)", "-Infinity"),
        ("1 % 0.1", "0.09999999999999995"),
        ("18014398509481985 % 3", "2"),
        ("81129638414606699710187514626049 ^ 0.5", "9007199254740993"),
        ("(-1) ^ 9007199254740993", "-1"),
        ("1 ^ (0/0)", "1"),
        ("(0/0) ^ 0", "1"),
        ("9007199254740992 < 9007199254740993", "true"),
        ("9007199254740992 == 9007199254740993", "false"),
        ("9007199254740992 >= 9007199254740993", "false"),
        ("1e400 < 1/0", "true"),
        ("0/0 != 0/0", "true"),
        ("0/0 <= 0/0", "false"),
        (r#""n" @@ 1e400 @ (-0)"#, "n 1e400-0"),
        ("0.1+0.2", "0.30000000000000004"),
        (r#""a" @@ true @ {} @@ 2+3"#, "a true() 5"),
    ] {
        output(&format!("print({expr})"), "", &format!("{value}\n"), "");
    }
}

#[test]
fn comparisons() {
    for expr in [
        "1==1",
        "-0==0",
        "1!=2",
        "1<2",
        "2<=2",
        "3>2",
        "3>=3",
        "true!=false",
        "(1<2)==true",
        "{}=={}",
        r#""a" @ "b" == "ab""#,
        r#""Z"<"a""#,
        r#""é" >= "a""#,
        r#""\u{10000}" > "\u{E000}""#,
        r#""\u{e9}" != "e\u{301}""#,
    ] {
        output(&format!("print({expr})"), "", "true\n", "");
    }
    for op in ["==", "!=", "<", ">", "<=", ">="] {
        output(
            &format!("print(0/0 {op} 1)"),
            "",
            if op == "!=" { "true\n" } else { "false\n" },
            "",
        );
    }
}

#[test]
fn effects_are_strict_ordered_and_once_only() {
    output(
        "print(debug(readLine()!) @@ readLine()!)",
        "a\r\nb",
        "a b\n",
        "readLine()! = \"a\"\n",
    );
    output("print(readLine()! > readLine()!)", "z\na\n", "true\n", "");
    output("print(print(1) == print(2))", "", "1\n2\ntrue\n", "");
    output("print({print(1); {print(2); 3;};})", "", "1\n2\n3\n", "");
    output(
        "print(debug( 1  // sum\n +  2 ) * debug(3))",
        "",
        "9\n",
        "1 + 2 = 3\n3 = 3\n",
    );
    output(
        r#"print(debug("a  b\n\"\\\t"))"#,
        "",
        "a  b\n\"\\\t\n",
        r#""a  b\n\"\\\t" = "a  b\n\"\\\t"
"#,
    );
}

#[test]
fn eof_is_a_value_until_extraction() {
    let p = compile("readLine()").unwrap_or_else(|e| panic!("{e:?}"));
    assert!(matches!(
        p.execute(&mut std::io::empty(), &mut vec![], &mut vec![]),
        Ok(Value::Tag("None", _))
    ));
    output("print(readLine() == readLine())", "\n", "false\n", "");
    output("print(readLine() == readLine())", "", "true\n", "");
    output("print(readLine() == readLine())", "a\na", "true\n", "");
    let p = compile("{print(1);debug(readLine()!);print(2)}").unwrap_or_else(|e| panic!("{e:?}"));
    let (mut out, mut err) = (vec![], vec![]);
    assert!(
        matches!(p.execute(&mut std::io::empty(),&mut out,&mut err),Err(ExecutionError::Failure(s)) if s.contains("empty_option"))
    );
    assert_eq!(out, b"1\n");
    assert!(err.is_empty());
}

#[test]
fn malformed_programs_are_rejected_before_execution() {
    for (source, code) in [
        (r#""\u{d800}""#, "invalid_escape"),
        (r#""\u{1234567}""#, "invalid_escape"),
        (r#""\q""#, "invalid_escape"),
        ("1e+", "invalid_number"),
        ("\"abc", "unterminated_string"),
        ("1 2", "expected_token"),
        ("print(1,2)", "expected_token"),
        ("readLine(1)", "expected_token"),
        ("1<2<3", "chained_comparison"),
        ("1==2!=3", "chained_comparison"),
        ("1!", "operand_type"),
        ("1==\"1\"", "operand_type"),
        ("true<false", "operand_type"),
        ("{}>={}", "operand_type"),
        ("print(1)/2", "operand_type"),
        ("print(readLine())", "not_printable"),
        ("{print(1);1+false}", "operand_type"),
        ("true@readLine()", "not_printable"),
        ("{1 2}", "expected_token"),
        ("1;;", "expected_token"),
        ("", "expected_expression"),
    ] {
        let Err(e) = compile(source) else {
            panic!("accepted {source}")
        };
        assert_eq!(e.code, code, "{source}");
    }
}

#[test]
fn nesting_limit_and_wide_blocks() {
    assert!(matches!(compile(&"-".repeat(2000)),Err(e) if e.code=="nesting_limit"));
    output(
        &format!("print({{{}42;}})", "1;".repeat(300)),
        "",
        "42\n",
        "",
    );
}

#[test]
fn nested_blocks_expand_into_deeper_core_continuations() {
    let source = format!(
        "{}1{}",
        "{true;true;true;true;true;true;true;".repeat(95),
        "}".repeat(95)
    );
    let p = compile(&source).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(matches!(
        p.execute(&mut std::io::empty(), &mut vec![], &mut vec![]),
        Ok(Value::Number(x)) if x == 1.into()
    ));
}
