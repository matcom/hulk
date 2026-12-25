use hulk_reference::{compile, run};
type TestResult = Result<(), Box<dyn std::error::Error>>;

fn check(source: &str, ty: &str, expected: &str, stdout: &str, stderr: &str) -> TestResult {
    let program = compile(source)?;
    assert_eq!(program.result_type().to_string(), ty, "{source}");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = run(&program, &mut "".as_bytes(), &mut out, &mut err)?;
    assert_eq!(result.to_string(), expected, "{source}");
    assert_eq!(out, stdout.as_bytes(), "{source}");
    assert_eq!(err, stderr.as_bytes(), "{source}");
    Ok(())
}

#[test]
fn results_and_effects_survive_counter_refactoring() -> TestResult {
    for hours in [0, 4] {
        let (bill, trace) = if hours == 4 {
            ("50", "hours + 1 = 5\n")
        } else {
            ("0", "hours + 1 = 1\n")
        };
        for (head, body, log) in [
            (
                ", mut h: Number = 1",
                "while (h <= hours) { due := due + (if (h <= 2) 10 else 15); h := h + 1 }",
                "",
            ),
            (
                "",
                "for (h in range(1, debug(hours + 1))) due := due + (if (h <= 2) 10 else 15)",
                trace,
            ),
        ] {
            check(
                &format!(
                    "let hours: Number = {hours}, mut due: Number = 0{head} in {{ {body}; print(due); due }}"
                ),
                "Number",
                bill,
                &format!("{bill}\n"),
                log,
            )?;
        }
    }
    check(
        "let mut i = 0 in while (debug(i < 2)) i := i + 1",
        "Number | Unit",
        "2",
        "",
        "i < 2 = true\ni < 2 = true\ni < 2 = false\n",
    )?;
    check("while (false) 8 / 2", "Number | Unit", "()", "", "")
}

#[test]
fn source_scope_is_separate_from_each_iteration() -> TestResult {
    check(
        "let i: Number = 3, mut s: Number = 0 in {
        for (i in range(debug(i), 0, -2)) s := s + i;
        print(i); s
    }",
        "Number",
        "4",
        "3\n",
        "i = 3\n",
    )?;
    check(
        "let mut count: Number = 0 in {
        for (shelf in range(5, 0, -2))
            if (shelf < 4) {debug(shelf); count := count + 1} else count;
        count
    }",
        "Number",
        "2",
        "",
        "shelf = 3\nshelf = 1\n",
    )?;
    check(
        "let i: Number = 3 in {
        print(i);
        for (i in range(1,i)) for (j in range(i,2)) {print(j); j}
    }",
        "Number | Unit",
        "()",
        "3\n1\n",
        "",
    )?;
    check(
        "let mut n: Number = 3 in for (i in range(1,n)) {print(i); n := n-1}",
        "Number | Unit",
        "1",
        "1\n2\n",
        "",
    )
}

#[test]
fn numeric_values_survive_nested_bindings() -> TestResult {
    check(
        "let mut n: Number = 0 in n := debug({print(1 / 2); let a = 1 in if (a / 2 == 0.5) 1 + 2 else -3})",
        "Number",
        "3",
        "0.5\n",
        "{print(1 / 2); let a = 1 in if (a / 2 == 0.5) 1 + 2 else -3} = 3\n",
    )?;
    check(
        "for (i in range(0,let x = 1 in 2)) print(i)",
        "Unit",
        "()",
        "0\n1\n",
        "",
    )?;
    check(
        "for (i in range(1, 2 + 2, debug(2))) 1 + i",
        "Number | Unit",
        "4",
        "",
        "2 = 2\n",
    )?;
    check("let x = 6/2 in 1 + (2 * x)", "Number", "7", "", "")?;
    check("let i: Number = 2 in 1 != i", "Boolean", "true", "", "")?;
    check(
        "let n: Number = 2 in (let i = n in 1 + i) % 2",
        "Number",
        "1",
        "",
        "",
    )
}

#[test]
fn remainder_uses_the_exact_quotient() -> TestResult {
    for (expr, value) in [
        ("5 % 3", "2"),
        ("5.0 % 3.0", "2"),
        ("1 % 0", "NaN"),
        ("-5 % 3", "-2"),
        ("5 % (1 / 0)", "5"),
        ("(-4) % 2", "-0"),
    ] {
        check(expr, "Number", value, "", "")?;
    }
    for (expr, value) in [
        ("1 % 0.1", "0.09999999999999995"),
        ("18014398509481985 % 3", "2"),
        ("let n: Number = -7 in n % 3", "-1"),
        ("let n: Number = -3 in 7 % n", "1"),
        ("let i: Number = 7 in i % 0", "NaN"),
    ] {
        check(expr, "Number", value, "", "")?;
    }
    Ok(())
}

#[test]
fn large_integer_literals() -> TestResult {
    let huge = "1".to_owned() + &"0".repeat(400);
    check(
        &format!("let i: Number = {huge} in (i * i + 1) - i * i"),
        "Number",
        "1",
        "",
        "",
    )?;
    check(
        &format!("let i: Number = {huge} in -i"),
        "Number",
        "-1e400",
        "",
        "",
    )?;
    check(
        "let i: Number = 9007199254740993 in i",
        "Number",
        "9007199254740993",
        "",
        "",
    )?;
    check(
        "for (i in range(9007199254740992, 9007199254740992 + 1)) i",
        "Number | Unit",
        "9007199254740992",
        "",
        "",
    )
}

#[test]
fn range_representation_and_restart() -> TestResult {
    check(
        "let r: Range = debug(range(2, 4)) in {
        for (i in r) print(i);
        for (i in r) print(i);
        r @ range(5,0,-2) @@ range(1,1,0.5)
    }",
        "String",
        "Range(2, 4, 1)Range(5, 0, -2) Range(1, 1, 0.5)",
        "2\n3\n2\n3\n",
        "range(2, 4) = Range(2, 4, 1)\n",
    )?;
    check(
        "for (i in range(0, 3, -1)) i",
        "Number | Unit",
        "()",
        "",
        "",
    )?;
    check(
        "print(range(1, 9007199254740993))",
        "Unit",
        "()",
        "Range(1, 9007199254740993, 1)\n",
        "",
    )
}

#[test]
fn range_failures_preserve_effects_and_point_to_the_argument() -> TestResult {
    for (args, code, site, trace) in [
        (
            "debug(3),debug(3),debug(0)",
            "zero_step",
            "debug(0)",
            "3 = 3\n3 = 3\n0 = 0\n",
        ),
        ("1,1,-0", "zero_step", "-0", ""),
        ("1/0,0/0,debug(0)", "nonfinite_range", "1/0", "0 = 0\n"),
        ("0,1 / 0,0", "nonfinite_range", "1 / 0", ""),
        ("0,0,0/0", "nonfinite_range", "0/0", ""),
        ("0,-1/0", "nonfinite_range", "-1/0", ""),
        ("1/0,{readLine()!;2},debug(1)", "empty_option", "!", ""),
    ] {
        let source = format!("{{print(1); for (i in range({args})) print(i); print(2)}}");
        let p = compile(&source)?;
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let d = run(&p, &mut "".as_bytes(), &mut out, &mut err)
            .err()
            .ok_or("expected failure")?;
        assert_eq!((d.phase, d.code), ("runtime", code));
        assert_eq!(&source[d.span.start.offset..d.span.end.offset], site);
        assert_eq!(out, b"1\n");
        assert_eq!(err, trace.as_bytes());
    }
    Ok(())
}

#[test]
fn traversal_rounds_once_per_index() -> TestResult {
    for (args, output) in [
        (
            "-0.3,4e-17,0.1",
            "-0.3\n-0.19999999999999998\n-0.09999999999999998\n2.7755575615628914e-17\n",
        ),
        ("-0,0.9,0.3", "-0\n0.3\n0.6\n0.8999999999999999\n"),
        ("1,0,-0.25", "1\n0.75\n0.5\n0.25\n"),
        (
            "9007199254740992,9007199254740994,0.5",
            "9007199254740992\n9007199254740992\n9007199254740993\n",
        ),
    ] {
        check(
            &format!("for(i in range({args})) print(i)"),
            "Unit",
            "()",
            output,
            "",
        )?;
    }
    Ok(())
}

#[test]
fn numbers_are_independent_of_context() -> TestResult {
    for (source, ty, value) in [
        (
            "for (i in range(0, let x = 1 in x)) i",
            "Number | Unit",
            "0",
        ),
        ("for (i in range(1,2)) i / i", "Number | Unit", "1"),
        ("for (i in range(1,2)) i ^ i", "Number | Unit", "1"),
        ("for (i in range(1,2,1)) i", "Number | Unit", "1"),
        ("range(0, 2.0)", "Range", "Range(0, 2, 1)"),
        ("range(1e0, 2)", "Range", "Range(1, 2, 1)"),
        ("let mut n: Number = 1 in n := 1.0", "Number", "1"),
        ("let n = 2+2 in range(0,n)", "Range", "Range(0, 4, 1)"),
        (
            "let mut due = 0 in for (h in range(0,0)) let rate = if (h <= 2) 10 else 15 in due := due + rate",
            "Number | Unit",
            "()",
        ),
    ] {
        check(source, ty, value, "", "")?;
    }
    Ok(())
}

#[test]
fn static_rejections_precede_any_effects() -> TestResult {
    for source in [
        "let first: Number = 40 in (for (ticket in range(first, first+2)) {print(ticket); ticket}) + 1",
        "let n: Number = for (k in range(0,1)) debug(k) in print(n)",
        "for (i in range(0, (5 % 2)!)) print(i)",
        "let r = 5 % 3 in for (i in range(0,r!)) print(i)",
        "for (i in range(0,1,1)!) i",
        "for (c in \"abc\") print(c)",
        "while (0) print(1)",
        "range(0, true)",
        "range(if(true) 1 else false, 2)",
        "range(1,2,())",
    ] {
        let d = compile(source)
            .err()
            .ok_or_else(|| format!("accepted {source}"))?;
        assert_eq!((d.phase, d.code), ("check", "operand_type"), "{source}");
    }
    for (source, code) in [
        ("for (i in range(0,0)) i := 2", "read_only"),
        ("for (i in range(0,i)) i", "unknown_variable"),
        ("range(1)", "arity"),
        ("range()", "arity"),
        ("range(1,2,3,4)", "arity"),
        ("div(1,2)", "unknown_function"),
        ("Int(1)", "unknown_function"),
        ("Number(1)", "unknown_function"),
        ("let i:Int=1 in i", "unknown_type"),
        ("for (mut i in range(0,1)) i", "expected_name"),
    ] {
        assert_eq!(
            compile(source)
                .err()
                .ok_or("accepted invalid expression")?
                .code,
            code
        );
    }
    Ok(())
}
