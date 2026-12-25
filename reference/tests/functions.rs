use hulk_reference::{compile, run};
use serde_json::Value;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn check(source: &str, ty: &str, value: &str, trace: &str) -> TestResult {
    let program = compile(source)?;
    assert_eq!(program.result_type().to_string(), ty, "{source}");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = run(&program, &mut &b""[..], &mut out, &mut err)?;
    assert_eq!(result.to_string(), value, "{source}");
    assert!(out.is_empty());
    assert_eq!(err, trace.as_bytes());
    Ok(())
}

#[test]
fn arguments_are_values_and_frames_are_fresh() -> TestResult {
    check(
        "function sum(n: Number): Number { debug(n); if (n == 0) 0 else sum(n-1) + n }
           sum(3)",
        "Number",
        "6",
        "n = 3\nn = 2\nn = 1\nn = 0\n",
    )?;
    check(
        "function distance(x: Number, y: Number) => y - x;
           let mut n: Number = 9007199254740992 in distance(n,n := n + 1)",
        "Number",
        "1",
        "",
    )?;
    check(
        "function increment(n): Number => debug(n + 1);
           increment(9007199254740992)",
        "Number",
        "9007199254740993",
        "n + 1 = 9007199254740993\n",
    )?;
    check(
        "function f(n: Number): Number {
             let mut x = n in if (n == 0) 0 else {x := x + 1; f(n-1) + x}
           } let x = 7 in f(2) + x",
        "Number",
        "12",
        "",
    )
}

#[test]
fn extraction_stops_at_its_site() -> TestResult {
    for (source, code, out, err) in [
        (
            "function twice(x: Number, ignored: String) => x+x;
          twice(debug(3),readLine()!)",
            "empty_option",
            "",
            "3 = 3\n",
        ),
        (
            "function use(a: Unit, b: String, c: Unit) => print(4);
          use(print(1),readLine()!,print(3))",
            "empty_option",
            "1\n",
            "",
        ),
        (
            "function take(n: String) => print(n);
          take(readLine()!)",
            "empty_option",
            "",
            "",
        ),
        (
            "function line() {print(1);readLine()!}
          function outer() => print(line());
          outer()",
            "empty_option",
            "1\n",
            "",
        ),
    ] {
        let program = compile(source)?;
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let d = run(&program, &mut &b""[..], &mut stdout, &mut stderr)
            .err()
            .ok_or("expected failure")?;
        assert_eq!((d.phase, d.code), ("runtime", code));
        assert_eq!(&source[d.span.start.offset..d.span.end.offset], "!");
        assert_eq!(stdout, out.as_bytes());
        assert_eq!(stderr, err.as_bytes());
    }
    Ok(())
}

#[test]
fn signatures_are_independent_of_callers() -> TestResult {
    for (source, code) in [
        (
            "let n:Number = 3 in (if(true) n else true) + 1",
            "operand_type",
        ),
        ("function f(x) => x==x; f(1.0)", "ambiguous_parameter"),
        (
            "function f(x) => let y=x in y/2; f(1)",
            "ambiguous_parameter",
        ),
        (
            "function f(x) => x; function g(): Number => f(1); g()",
            "ambiguous_parameter",
        ),
        (
            "function f(x: Number) => x; let n=true in f(n)",
            "operand_type",
        ),
        ("function f() => 1; let x:Boolean=f() in x", "operand_type"),
        ("function f(x: Number) => x := 1; 0", "read_only"),
        ("function f() => a; let a=1 in f()", "unknown_variable"),
        (
            "function f() => g(); function g() => f(); 1",
            "unknown_result",
        ),
        (
            "function f(x: Number,x: Number) => x; 0",
            "duplicate_parameter",
        ),
        ("function f() {} function f() {} 1", "duplicate_function"),
        ("function debug() {} 0", "duplicate_function"),
        ("function print() {} 0", "duplicate_function"),
        ("function f(): Number => true; 1", "operand_type"),
        ("function f() => 1; f(2)", "arity"),
        ("function f() => 1 + true; print(0)", "operand_type"),
        ("function f(x) => {x/2; !x}; 0", "operand_type"),
    ] {
        let d = compile(source)
            .err()
            .ok_or_else(|| format!("accepted {source}"))?;
        assert_eq!((d.phase, d.code), ("check", code), "{source}");
    }
    check("function f(x):Number => x%2; f(5)", "Number", "1", "")?;
    for source in [
        "function f() => 1 0",
        "function f() {}; 0",
        "function f() {}",
    ] {
        assert_eq!(compile(source).err().ok_or("bad syntax")?.phase, "parse");
    }
    check(
        "function f(x,y) => { x + 1; x + y; y*2; x+1 }; f(4,5)",
        "Number",
        "5",
        "",
    )?;
    check(
        "function f(x) => g(x+1); function g(n): Number => n; f(4)",
        "Number",
        "5",
        "",
    )?;
    check("function f(x) => {x+1; x/2}; f(5)", "Number", "2.5", "")?;
    check(
        "function f(): Number => g(); function g() => f(); 1",
        "Number",
        "1",
        "",
    )?;
    check(
        "function f(n:Number) => if(n==0) 1 else f(n-1); f(2)",
        "Number",
        "1",
        "",
    )
}

#[test]
fn recursive_union_and_json_links() -> TestResult {
    let source = "function á(n:Number) => if(n==0) true else b(n-1);
                  function b(n:Number) => c(n);
                  function c(n:Number) => if(n==0) \"stop\" else á(n-1);
                  á(1)";
    check(source, "String | Boolean", "stop", "")?;
    let tree: Value = serde_json::to_value(compile(source)?)?;
    for (i, name) in ["á", "b", "c"].iter().enumerate() {
        let f = &tree["functions"][i];
        assert_eq!(f["name"], *name);
        assert_eq!(f["result"], "String | Boolean");
        assert_eq!(f["body"]["type"], f["result"]);
        assert_eq!(f["parameters"][0]["slot"], 0);
        assert_eq!(f["parameters"][0]["type"], "Number");
    }
    let call = &tree["functions"][0]["body"]["children"][2];
    assert_eq!(call["function"], 1);
    assert_eq!(call["children"][0]["kind"], "subtract");
    assert_eq!(
        call["children"][0]["children"][1]["value"],
        serde_json::json!({"integer":"1"})
    );
    assert_eq!(tree["root"]["kind"], "invoke");
    assert_eq!(tree["root"]["function"], 0);
    assert_eq!(
        tree["root"]["site"]["start"]["offset"],
        source.rfind('á').ok_or("missing call")?
    );
    Ok(())
}

#[test]
fn recursion_does_not_exhaust_the_host_stack() -> TestResult {
    check(
        "function sum(n:Number):Number => if(n==0) 0 else n+sum(n-1); sum(2000)",
        "Number",
        "2001000",
        "",
    )?;
    let p = compile("function f():Number => f(); f()")?;
    let d = run(&p, &mut &b""[..], &mut Vec::new(), &mut Vec::new())
        .err()
        .ok_or("expected resource limit")?;
    assert_eq!(d.code, "stack_limit");
    Ok(())
}

fn check_assignment(source: &str, union: &str, expected: &str) -> TestResult {
    let program = compile(source)?;
    let tree = serde_json::to_value(&program)?;
    let f = tree["functions"]
        .as_array()
        .and_then(|fs| fs.iter().find(|f| f["name"] == "f"))
        .ok_or("missing f")?;
    assert_eq!(f["parameters"][0]["type"], "Number", "{source}");
    assert_eq!(f["result"], "Number");
    assert_eq!(f["body"]["children"][0]["type"], union);
    let mut out = Vec::new();
    let value = run(&program, &mut &b""[..], &mut out, &mut Vec::new())?;
    if source.contains("print(f(4))") {
        assert_eq!(out, format!("{expected}\n").as_bytes());
    } else {
        assert_eq!(value.to_string(), expected);
    }
    Ok(())
}

#[test]
fn union_assignments_bound_the_parameter_without_choosing_it() -> TestResult {
    for (annotation, body, result) in [
        ("", "y:=x; x/2; 0", "0"),
        ("", "x/2; y:=x; 0", "0"),
        (":Number", "y:=x; x", "4"),
        ("", "y:=x; x+1", "5"),
        ("", "let mut z = if(true) true else 1 in z:=x; y:=x; x", "4"),
    ] {
        check_assignment(
            &format!(
                "function f(x){annotation} => let mut y = if(true) 0 else \"\" in {{{body}}}; f(4)"
            ),
            "Number | String",
            result,
        )?;
    }
    let source = "function f(x) => let mut y = if(true) 0 else \"\" in y:=x; f(4)";
    assert_eq!(
        compile(source).err().ok_or("caller specialized x")?.code,
        "ambiguous_parameter"
    );
    Ok(())
}

#[test]
fn assignment_inference_is_independent_of_callee_order() -> TestResult {
    let g = "function g() => if(true) true else 1;";
    let f = "function f(x) => let mut a = g() in {a:=x; x/2};";
    for declarations in [
        format!("{g} {f}"),
        format!("{f} {g}"),
        f.replace("g()", "if(true) true else 1"),
    ] {
        check_assignment(
            &format!("{declarations} print(f(4))"),
            "Number | Boolean",
            "2",
        )?;
    }
    let f = "function f(x) => let mut a = g() in {a:=x; x+h()};";
    let g = "function g() => if(true) h() else j();";
    for declarations in [format!("{f} {g}"), format!("{g} {f}")] {
        for rest in [
            "function h() => 1; function j() => true;",
            "function j() => true; function h() => 1;",
        ] {
            check_assignment(
                &format!("{declarations} {rest} print(f(4))"),
                "Number | Boolean",
                "5",
            )?;
        }
    }
    Ok(())
}

#[test]
fn an_unresolved_branch_cannot_supply_a_singleton_assignment_bound() -> TestResult {
    for source in [
        "function f(x) => let mut a = g(true) in {a:=x; x};
         function g(z) => let mut b=true in {b:=z; if(true) 1 else z}; f(4)",
        "function f(x,z) => let mut b=true,mut a=if(true) 1 else z in {b:=z;a:=x;x}; f(4,true)",
    ] {
        assert_eq!(
            compile(source)
                .err()
                .ok_or("used an incomplete destination")?
                .code,
            "ambiguous_parameter"
        );
    }
    Ok(())
}

#[test]
fn remainder_constrains_operands_without_context() -> TestResult {
    for (test, expected) in [
        ("x%2 == 0", "true"),
        ("x%2 != 0", "false"),
        ("0 == x%2", "true"),
    ] {
        let source = format!("function f(x) => {test}; f(4)");
        check(&source, "Boolean", expected, "")?;
        let tree = serde_json::to_value(compile(&source)?)?;
        assert_eq!(tree["functions"][0]["parameters"][0]["type"], "Number");
        assert_eq!(
            compile(&source.replace("f(x)", "f(x:String)"))
                .err()
                .ok_or("accepted string remainder")?
                .code,
            "operand_type"
        );
    }
    check("function f(x) => x%2; f(4)", "Number", "0", "")?;
    for n in [
        "9007199254740992",
        "9007199254740992.0",
        "9.007199254740992e15",
    ] {
        check(
            &format!("function next(x) => x+1; next({n})"),
            "Number",
            "9007199254740993",
            "",
        )?;
    }
    Ok(())
}

#[test]
fn matching_operands_share_all_their_bounds() -> TestResult {
    let head =
        r#"function f(x,y) => let mut a=if(true) 1 else "", mut b=if(true) 1 else false in "#;
    for body in [
        "{a:=x; b:=y; x==y}",
        "{b:=y; a:=x; y==x}",
        "{x==y; b:=y; a:=x; x==y}",
    ] {
        let declaration = format!("{head}{body};");
        let tree = serde_json::to_value(compile(&format!("{declaration} 0"))?)?;
        for slot in 0..2 {
            assert_eq!(tree["functions"][0]["parameters"][slot]["type"], "Number");
        }
        check(&format!("{declaration} f(4,4)"), "Boolean", "true", "")?;
    }
    check(
        &format!(
            "{}{{y==z; a:=x; x==y; b:=z; z!=x}}; f(4,4,5)",
            head.replace("x,y", "x,y,z")
        ),
        "Boolean",
        "true",
        "",
    )?;
    for decl in [
        "function f(x,y) => x==y".to_string(),
        format!("{}{{a:=x; b:=y; x==y}}", head.replace("false", "\"\"")),
    ] {
        assert_eq!(
            compile(&format!("{decl}; f(4,4)"))
                .err()
                .ok_or("specialized comparison")?
                .code,
            "ambiguous_parameter"
        );
    }
    Ok(())
}

#[test]
fn printability_filters_each_operand_independently() -> TestResult {
    for (expr, ty, value, out, err) in [
        ("print(x)", "Unit", "()", "4\n", ""),
        ("x @ \"\"", "String", "4", "", ""),
        ("\"\" @@ x", "String", " 4", "", ""),
        ("debug(x)", "Number", "4", "", "x = 4\n"),
    ] {
        let source = format!(
            "function f(x) => let mut a=if(true) 1 else readLine() in {{a:=x; {expr}}}; f(4)"
        );
        let program = compile(&source)?;
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let actual = run(&program, &mut &b""[..], &mut stdout, &mut stderr)?;
        assert_eq!(program.result_type().to_string(), ty);
        assert_eq!(actual.to_string(), value);
        assert_eq!(stdout, out.as_bytes());
        assert_eq!(stderr, err.as_bytes());
        assert_eq!(
            compile(&source.replace("readLine()", "\"\""))
                .err()
                .ok_or("selected one printable type")?
                .code,
            "ambiguous_parameter"
        );
    }
    check(
        "function f(x,y) => let mut a=if(true) 1 else readLine(), mut b=if(true) false else readLine() in {a:=x; b:=y; x @@ y}; f(4,false)",
        "String",
        "4 false",
        "",
    )
}

#[test]
fn loop_results_forward_constraints_to_the_body() -> TestResult {
    for (head, printed, remainder) in [
        ("while(false)", "()\n", "()"),
        ("for(i in range(0,0))", "()\n", "()"),
        ("for(i in range(0,1))", "4\n", "1"),
    ] {
        for (annotation, body, parameter, argument, result, value, output) in [
            (":Unit", format!("{head} x"), "Unit", "()", "Unit", "()", ""),
            (
                "",
                format!("let mut a={{}} in a:={head} x"),
                "Unit",
                "{}",
                "Unit",
                "()",
                "",
            ),
            (
                "",
                format!("({head} x) == ()"),
                "Unit",
                "()",
                "Boolean",
                "true",
                "",
            ),
            (
                "",
                format!("let mut a=if(true) 1 else readLine() in {{a:=x; print({head} x)}}"),
                "Number",
                "4",
                "Unit",
                "()",
                printed,
            ),
            (
                "",
                format!("let mut a=if(true) () else 1 in a:={head} (x%2)"),
                "Number",
                "5",
                "Number | Unit",
                remainder,
                "",
            ),
        ] {
            let declaration = format!("function f(x){annotation} => {body};");
            for entry in ["0".to_string(), format!("f({argument})")] {
                let program = compile(&format!("{declaration} {entry}"))?;
                let tree = serde_json::to_value(&program)?;
                let f = &tree["functions"][0];
                assert_eq!(f["parameters"][0]["type"], parameter);
                assert_eq!(f["result"], result);
                let mut out = Vec::new();
                let mut err = Vec::new();
                let actual = run(&program, &mut &b""[..], &mut out, &mut err)?;
                let (expected, stdout) = if entry == "0" {
                    ("0", "")
                } else {
                    (value, output)
                };
                assert_eq!(actual.to_string(), expected);
                assert_eq!(out, stdout.as_bytes());
                assert!(err.is_empty());
            }
        }
        for body in [
            format!("{head} x"),
            format!("let mut a=if(true) 1 else \"\" in {{a:=x; print({head} x)}}"),
        ] {
            let source = format!("function f(x) => {body}; f(4)");
            assert_eq!(
                compile(&source).err().ok_or("specialized loop")?.code,
                "ambiguous_parameter"
            );
        }
        let tree = serde_json::to_value(compile(&format!("function f() => {head} 1; f()"))?)?;
        assert_eq!(tree["root"]["type"], "Number | Unit");
    }
    Ok(())
}

#[test]
fn remainder_argument_follows_the_fixed_signature() -> TestResult {
    let take = "function take(x) => let mut a=1 in a:=x;";
    let f = "function f(x) => take(x%2);";
    for declarations in [format!("{take} {f}"), format!("{f} {take}")] {
        let checked = "Number";
        let tree = serde_json::to_value(compile(&format!("{declarations} 0"))?)?;
        for function in tree["functions"].as_array().ok_or("missing functions")? {
            assert_eq!(function["result"], checked);
            assert_eq!(function["parameters"][0]["type"], checked);
        }
        check(&format!("{declarations} f(3)"), checked, "1", "")?;
        let invalid = declarations.replace("function f(x)", "function f(x:String)") + " 0";
        assert_eq!(
            compile(&invalid)
                .err()
                .ok_or("accepted string remainder")?
                .code,
            "operand_type"
        );
    }
    Ok(())
}

#[test]
fn a_numeric_branch_constrains_the_opposite_parameter() -> TestResult {
    let branch = "(if(true) 1.0 else 1)";
    for (op, ty, left, right) in [
        ("+", "Number", "3", "3"),
        ("==", "Boolean", "false", "false"),
        ("%", "Number", "0", "1"),
    ] {
        for (expr, value) in [
            (format!("x {op} {branch}"), left),
            (format!("{branch} {op} x"), right),
        ] {
            let tree = serde_json::to_value(compile(&format!("function f(x) => {expr}; 0"))?)?;
            let function = &tree["functions"][0];
            assert_eq!(function["parameters"][0]["type"], "Number");
            assert_eq!(function["result"], ty);
            check(&format!("function f(x) => {expr}; f(2)"), ty, value, "")?;
            assert_eq!(
                compile(&format!("function f(x:String) => {expr}; 0"))
                    .err()
                    .ok_or("accepted mixed arithmetic")?
                    .code,
                "operand_type"
            );
        }
    }
    Ok(())
}
