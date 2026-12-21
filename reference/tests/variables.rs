use hulk_reference::{compile, run};
use serde_json::json;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn check_run(source: &str, ty: &str, result: &str, output: &str) -> TestResult {
    let program = compile(source)?;
    assert_eq!(program.result_type().to_string(), ty, "{source}");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let value = run(&program, &mut "".as_bytes(), &mut out, &mut err)?;
    assert_eq!(value.to_string(), result, "{source}");
    assert_eq!(out, output.as_bytes(), "{source}");
    assert!(err.is_empty(), "{source}");
    Ok(())
}

#[test]
fn assignments_across_branches_and_scopes() -> TestResult {
    check_run(
        "let mut stock = 2 in {
            print(if (stock > 0) (stock := stock - 1) else debug(0));
            stock;
        }",
        "Number",
        "1",
        "1\n",
    )?;
    check_run(
        "let mut x = 2 in {
            print(let x = (x := x + 3) in x * x);
            x;
        }",
        "Number",
        "5",
        "25\n",
    )?;
    check_run(
        "let mut n = 0 in {
            print(if (false & debug(true)) 0 else (n := n + 1));
            n;
        }",
        "Number",
        "1",
        "1\n",
    )
}

#[test]
fn even_unreachable_operations_are_checked() {
    for source in [
        r#"let stock = debug(2), share = if (true) stock else "sold out" in print(share / 2)"#,
        r#"let x = if (true) 1 else "error" in debug(false) & (x / 2 > 0)"#,
        "let mut n = 0 in {print(if (false & print(true)) 0 else (n := n + 1)); n;}",
        "if (true) 1 elif (0) 2 else 3",
        "let avg: Number = \"85\" in avg",
        "let mut x = 1 in x := \"two\"",
        "let x: Number = if (true) 1 else \"two\" in x",
        "let mut x = if (true) 1 else \"s\" in (x := 4) / 2",
        "let x = if (true) 1 else \"s\" in x == x",
        "!1 < 2",
    ] {
        let Err(d) = compile(source) else {
            panic!("accepted {source}")
        };
        assert_eq!((d.phase, d.code), ("check", "operand_type"), "{source}");
        assert!(d.operands.is_some());
    }
}

#[test]
fn precedence_and_short_circuit() -> TestResult {
    for (source, expected) in [
        ("!true & debug(false)", "false"),
        ("true | debug(false) & false", "true"),
        ("false | !false & 2 > 1", "true"),
        ("let mut x = false in {x := true | false; x}", "true"),
        ("let mut x = false in {true | (x := true); x}", "false"),
    ] {
        check_run(source, "Boolean", expected, "")?;
    }
    check_run("if (true) if (false) 2 else 3 else 4", "Number", "3", "")?;
    check_run(
        "let mut x = 0, mut y = 0 in {x := y := 5; x + y}",
        "Number",
        "10",
        "",
    )
}

#[test]
fn union_types_are_flat_and_preserve_the_destination_type() -> TestResult {
    check_run(
        r#"if (false) 1 elif (true) "selected" else {}"#,
        "Number | String | Unit",
        "selected",
        "",
    )?;
    check_run(
        r#"let mut x = if (true) 1 else "a" in x := 4"#,
        "Number | String",
        "4",
        "",
    )?;
    check_run(
        r#"let x = if (true) 1 else "a" in if (false) x else "b""#,
        "Number | String",
        "b",
        "",
    )?;
    check_run(
        "if (true) 1 else readLine()",
        "Number | Option<String>",
        "1",
        "",
    )
}

#[test]
fn initialization_is_eager_and_execution_is_left_to_right() -> TestResult {
    let program = compile("let unused = readLine()!, x = readLine()! in x @@ x")?;
    let mut input = "first\nsecond\nthird\n".as_bytes();
    let value = run(&program, &mut input, &mut Vec::new(), &mut Vec::new())?;
    assert_eq!(value.to_string(), "second second");
    assert_eq!(input, b"third\n");
    let program = compile("let mut x = \"a\" in {print(x); x := readLine()!; print(x)}")?;
    let mut out = Vec::new();
    let Err(d) = run(&program, &mut "".as_bytes(), &mut out, &mut Vec::new()) else {
        return Err("expected failure at EOF".into());
    };
    assert_eq!(d.code, "empty_option");
    assert_eq!(out, b"a\n");
    Ok(())
}

#[test]
fn variables_are_resolved_in_the_typed_tree() -> TestResult {
    let program = compile("let mut ñ: Number = 1, ñ = ñ + 1 in ñ")?;
    let tree = serde_json::to_value(program)?;
    let children = &tree["root"]["children"];
    assert_eq!(tree["root"]["kind"], "let");
    assert_eq!(children[0]["kind"], "bind");
    assert_eq!(children[0]["mutable"], true);
    assert_eq!(children[0]["annotation"], "Number");
    assert_eq!(
        children[0]["site"]["start"],
        json!({"offset":8,"line":1,"column":9})
    );
    assert_eq!(children[1]["children"][0]["children"][0]["slot"], 0);
    assert_eq!(children[2]["slot"], 1);
    assert_eq!(children[2]["mutable"], false);
    assert_eq!(children[2]["type"], "Number");
    Ok(())
}

#[test]
fn malformed_bindings_and_invalid_targets() {
    for (source, code) in [
        ("let x = x + 3 in x", "unknown_variable"),
        ("let x = y, y = 2 in x", "unknown_variable"),
        ("{let x = 1 in x; x}", "unknown_variable"),
        ("let mut x = 0, y = 1 in y := 2", "read_only"),
        ("let mut x = 1, x = 2 in x := 3", "read_only"),
        ("let x: Missing = 2 in x", "unknown_type"),
        ("1 := 2", "invalid_target"),
        ("let in = 1 in 2", "expected_name"),
        ("if (true) 1", "expected_token"),
        ("if (true) 1 else", "expected_expression"),
        ("let mut", "expected_name"),
    ] {
        let Err(d) = compile(source) else {
            panic!("accepted {source}")
        };
        assert_eq!(d.code, code, "{source}");
    }
}

#[test]
fn conditional_extent_and_average_boundaries() -> TestResult {
    check_run("if (true) 10 else 4 + 2", "Number", "10", "")?;
    check_run("(if (true) 10 else 4) + 2", "Number", "12", "")?;
    for (grade, text) in [(90, "85 at target\n"), (89, "84.5 below target\n")] {
        let source = format!(
            r#"let avg = (80 + {grade}) / 2, target = 85,
            result = if (avg > target) "above" elif (avg == target) "at" else "below"
            in print(avg @@ result @@ "target")"#
        );
        check_run(&source, "Unit", "()", text)?;
    }
    Ok(())
}

#[test]
fn assignments_do_not_modify_shared_text() -> TestResult {
    for (source, input) in [
        (
            r#"let mut a = readLine()!, b = a in {a := "new"; b @@ a}"#,
            "old\n",
        ),
        (
            "let mut a = readLine(), b = a in {a := readLine(); b! @@ a!}",
            "old\nnew\n",
        ),
    ] {
        let program = compile(source)?;
        let value = run(
            &program,
            &mut input.as_bytes(),
            &mut Vec::new(),
            &mut Vec::new(),
        )?;
        assert_eq!(value.to_string(), "old new");
    }
    Ok(())
}

#[test]
fn diagnostic_sites_distinguish_bindings_from_initializers() -> TestResult {
    for (source, primary, operand) in [
        (
            r#"let x: Number = if (true) 1 else "error" in x / 2"#,
            4..5,
            16..40,
        ),
        ("if (true) 1 elif (0 + 1) 2 else 3", 18..23, 18..23),
    ] {
        let d = compile(source).err().ok_or("expected a type error")?;
        assert_eq!((d.phase, d.code), ("check", "operand_type"));
        assert_eq!(d.span.start.offset..d.span.end.offset, primary);
        let details = d.operands.ok_or("missing operand details")?;
        let [actual] = details.actual.as_slice() else {
            return Err("expected one operand".into());
        };
        assert_eq!(actual.span.start.offset..actual.span.end.offset, operand);
    }
    Ok(())
}

#[test]
fn capability_diagnostics_match_supported_concrete_types() -> TestResult {
    use hulk_reference::Type::*;
    let all = [
        ("1", Number),
        ("\"abc\"", String),
        ("true", Boolean),
        ("()", Unit),
        ("readLine()", Line),
    ];
    for (invalid, template) in [
        ("1 == true", "$ == $"),
        ("true < false", "$ < $"),
        ("print(readLine())", "print($)"),
    ] {
        let diagnostic = compile(invalid)
            .err()
            .ok_or("accepted invalid expression")?;
        let expected = diagnostic.operands.ok_or("missing operands")?.expected;
        for (expr, ty) in &all {
            let source = template.replace('$', expr);
            assert_eq!(
                compile(&source).is_ok(),
                expected.types.contains(ty),
                "{source}"
            );
        }
    }
    Ok(())
}

#[test]
fn same_list_shadowing_preserves_aliases_and_outer_bindings() -> TestResult {
    let source = r#"let x = "outer" in {
        let x = x @ "1", alias = x, x = x @ "2" in print(alias @@ x);
        x
    }"#;
    check_run(source, "String", "outer", "outer1 outer12\n")?;
    let tree = serde_json::to_value(compile(source)?)?;
    let bindings = &tree["root"]["children"][1]["children"][0]["children"];
    assert_eq!(bindings[0]["slot"], 1);
    assert!(bindings[0].get("replaces").is_none());
    assert_eq!(bindings[2]["replaces"], 1);
    assert_eq!(bindings[2]["slot"], 3);
    Ok(())
}
