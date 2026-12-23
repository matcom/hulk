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
                ", mut h: Int = 1",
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
                    "let hours: Int = {hours}, mut due: Int = 0{head} in {{ {body}; print(due); due }}"
                ),
                "Int",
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
        "let i: Int = 3, mut s: Int = 0 in {
        for (i in range(debug(i), 0, -2)!) s := s + i;
        print(i); s
    }",
        "Int",
        "4",
        "3\n",
        "i = 3\n",
    )?;
    check(
        "let mut count: Int = 0 in {
        for (shelf in range(5, 0, -2)!)
            if (shelf < 4) {debug(shelf); count := count + 1} else count;
        count
    }",
        "Int",
        "2",
        "",
        "shelf = 3\nshelf = 1\n",
    )?;
    check(
        "let i: Int = 3 in {
        print(i);
        for (i in range(1,i)) for (j in range(i,2)) {print(j); j}
    }",
        "Int | Unit",
        "()",
        "3\n1\n",
        "",
    )?;
    check(
        "let mut n: Int = 3 in for (i in range(1,n)) {print(i); n := n-1}",
        "Int | Unit",
        "1",
        "1\n2\n",
        "",
    )
}

#[test]
fn expected_type_reaches_only_value_positions() -> TestResult {
    check(
        "let mut n: Int = 0 in n := debug({print(1 / 2); let a = 1 in if (a / 2 == 0.5) 1 + 2 else -3})",
        "Int",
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
        "for (i in range(1, 2 + 2, debug(2))!) 1 + i",
        "Int | Unit",
        "4",
        "",
        "2 = 2\n",
    )?;
    check("let x = div(6,2)! in 1 + (2 * x)", "Int", "7", "", "")?;
    check("let i: Int = 2 in 1 != i", "Boolean", "true", "", "")?;
    check(
        "let n: Int = 2 in (let i = n in 1 + i) % 2",
        "Result<Int, DivisionByZero>",
        "Ok(1)",
        "",
        "",
    )
}

#[test]
fn checked_remainders_do_not_change_number_defaulting() -> TestResult {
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
        ("div(-7,3)", "Ok(-2)"),
        ("div(7,-3)", "Ok(-2)"),
        ("div(1,0)", "Err(DivisionByZero)"),
        ("let n: Int = -7 in n % 3", "Ok(-1)"),
        ("let n: Int = -3 in 7 % n", "Ok(1)"),
        ("let i: Int = 7 in i % 0", "Err(DivisionByZero)"),
    ] {
        check(expr, "Result<Int, DivisionByZero>", value, "", "")?;
    }
    Ok(())
}

#[test]
fn explicit_conversions_and_large_integer_literals() -> TestResult {
    for (expr, value) in [
        ("Int(-0)", "Ok(0)"),
        ("Int(-1.5)", "Err(Fractional)"),
        ("Int(1/0)", "Err(NonFinite)"),
        ("Int(-1/0)", "Err(NonFinite)"),
        ("Int(0/0)", "Err(NonFinite)"),
        ("Int(9007199254740992+1)", "Ok(9007199254740992)"),
    ] {
        check(expr, "Result<Int, ConversionError>", value, "", "")?;
    }
    let huge = "1".to_owned() + &"0".repeat(400);
    check(
        &format!("let i: Int = {huge} in (i * i + 1) - i * i"),
        "Int",
        "1",
        "",
        "",
    )?;
    check(
        &format!("let i: Int = {huge} in Number(-i)"),
        "Number",
        "-Infinity",
        "",
        "",
    )?;
    check(
        "let i: Int = 9007199254740993 in Number(i)",
        "Number",
        "9007199254740992",
        "",
        "",
    )?;
    check(
        "for (i in range(9007199254740992, 9007199254740992 + 1)) i",
        "Int | Unit",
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
        r @ range(5,0,-2) @@ range(1,1,0)
    }",
        "String",
        "Range(2, 4, 1)Ok(Range(5, 0, -2)) Err(ZeroStep)",
        "2\n3\n2\n3\n",
        "range(2, 4) = Range(2, 4, 1)\n",
    )?;
    check(
        "debug(range(3, 3, 0))",
        "Result<Range, ZeroStep>",
        "Err(ZeroStep)",
        "",
        "range(3, 3, 0) = Err(ZeroStep)\n",
    )?;
    check("for (i in range(0, 3, -1)!) i", "Int | Unit", "()", "", "")?;
    check(
        "print(range(1, 9007199254740993))",
        "Unit",
        "()",
        "Range(1, 9007199254740993, 1)\n",
        "",
    )
}

#[test]
fn stop_only_at_extraction_and_preserve_earlier_effects() -> TestResult {
    let source = "{print(1); for (i in range(debug(3),debug(3),debug(0))!) print(i); print(2)}";
    let p = compile(source)?;
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let d = run(&p, &mut "".as_bytes(), &mut out, &mut err)
        .err()
        .ok_or("expected failure")?;
    assert_eq!(d.code, "failed_result");
    assert_eq!(Some(d.span.start.offset), source.find('!'));
    assert!(d.message.contains("Err(ZeroStep)"));
    assert_eq!(out, b"1\n");
    assert_eq!(err, b"3 = 3\n3 = 3\n0 = 0\n");
    check(
        "{range(1, 1, 0); div(1, 0); Int(0 / 0); print(1)}",
        "Unit",
        "()",
        "1\n",
        "",
    )
}

#[test]
fn integer_context_reaches_loop_inputs_and_bodies() -> TestResult {
    check(
        "for (i in range(0, (5 % 2)!)) print(i)",
        "Unit",
        "()",
        "0\n",
        "",
    )?;
    check(
        "let r = 5 % 3 in for (i in range(0,r!)) print(i)",
        "Unit",
        "()",
        "0\n1\n",
        "",
    )?;
    check(
        "for (i in range(0, let x = 1 in x)) print(i)",
        "Unit",
        "()",
        "0\n",
        "",
    )?;
    check("let n = 1 in range(0,n)", "Range", "Range(0, 1, 1)", "", "")?;
    check(
        "let mut due: Int = 0 in for (h in range(0,0)) let rate = if (h <= 2) 10 else 15 in due := due + rate",
        "Int | Unit",
        "()",
        "",
        "",
    )?;
    Ok(())
}
#[test]
fn static_rejections_precede_any_effects() -> TestResult {
    for source in [
        "let first: Int = 40 in (for (ticket in range(first, first+2)) {print(ticket); ticket}) + 1",
        "let n: Int = for (k in range(0,1)) debug(k) in print(n)",
        "for (i in range(1,2)) i / i",
        "for (i in range(1,2)) i ^ i",
        "for (i in range(1,2,1)) i",
        "for (c in \"abc\") print(c)",
        "while (0) print(1)",
        "range(0, 2.0)",
        "range(1e0, 2)",
        "let mut n: Int = 1 in n := 1.0",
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
        ("div(1,2,3)", "arity"),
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

#[test]
fn powers_of_range_indices_require_conversion() -> TestResult {
    let s = "for(x in range(0,3)) print(x^2)";
    let d = compile(s).err().ok_or("implicit floating conversion")?;
    assert_eq!(d.code, "operand_type");
    assert_eq!(&s[d.span.start.offset..d.span.end.offset], "^");
    check(
        "for(x in range(0,3)) print(Number(x)^2)",
        "Unit",
        "()",
        "0\n1\n4\n",
        "",
    )
}
