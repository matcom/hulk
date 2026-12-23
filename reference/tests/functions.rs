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
        "function sum(n: Int): Int { debug(n); if (n == 0) 0 else sum(n-1) + n }
           sum(3)",
        "Int",
        "6",
        "n = 3\nn = 2\nn = 1\nn = 0\n",
    )?;
    check(
        "function distance(x: Int, y: Int) => y - x;
           let mut n: Int = 9007199254740992 in distance(n,n := n + 1)",
        "Int",
        "1",
        "",
    )?;
    check(
        "function increment(n): Int => debug(n + 1);
           increment(9007199254740992)",
        "Int",
        "9007199254740993",
        "n + 1 = 9007199254740993\n",
    )?;
    check(
        "function f(n: Int): Int {
             let mut x = n in if (n == 0) 0 else {x := x + 1; f(n-1) + x}
           } let x = 7 in f(2) + Int(x)!",
        "Int",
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
            "function use(a: Unit, b: Int, c: Unit) => print(4);
          use(print(1),div(2,0)!,print(3))",
            "failed_result",
            "1\n",
            "",
        ),
        (
            "function take(n: Int) => print(n);
          take(Int(5.5)!)",
            "failed_result",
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
fn signatures_combine_body_and_caller_requirements() -> TestResult {
    for (source, ty, value) in [
        ("let n:Int = 3 in (if(true) n else 1) + 1", "Int", "4"),
        ("function f(x) => x+1; f(1.0)", "Number", "2"),
        ("function f(x) => let y=x in y/2; f(1)", "Number", "0.5"),
        (
            "function f(x) => x; function g(): Int => f(1); g()",
            "Int",
            "1",
        ),
        ("function f(x: Int) => x; let n=1 in f(n)", "Int", "1"),
        ("function f() => 1; let x:Int=f() in x", "Int", "1"),
    ] {
        check(source, ty, value, "")?;
    }
    for (source, code) in [
        ("function f(x: Int) => x := 1; 0", "read_only"),
        ("function f() => a; let a=1 in f()", "unknown_variable"),
        (
            "function f() => g(); function g() => f(); 1",
            "unknown_result",
        ),
        ("function f(x: Int,x: Int) => x; 0", "duplicate_parameter"),
        ("function f() {} function f() {} 1", "duplicate_function"),
        ("function debug() {} 0", "duplicate_function"),
        ("function print() {} 0", "duplicate_function"),
        ("function f(): Int => 1.0; 1", "operand_type"),
        ("function f() => 1; f(2)", "arity"),
        ("function f() => 1 + true; print(0)", "operand_type"),
        ("function f(x) => {x/2; Number(x)}; 0", "operand_type"),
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
        "function f(x,y) => { x + 1; x + y; Number(y); x+1 }; f(4,5)",
        "Int",
        "5",
        "",
    )?;
    check(
        "function f(x) => g(x+1); function g(n): Int => n; f(4)",
        "Int",
        "5",
        "",
    )?;
    check("function f(x) => {x+1; x/2}; f(5)", "Number", "2.5", "")?;
    check(
        "function f(): Int => g(); function g() => f(); 1",
        "Number",
        "1",
        "",
    )?;
    check(
        "function f(n:Int) => if(n==0) 1 else f(n-1); f(2)",
        "Number",
        "1",
        "",
    )
}

#[test]
fn recursive_union_and_json_links() -> TestResult {
    let source = "function á(n:Int) => if(n==0) true else b(n-1);
                  function b(n:Int) => c(n);
                  function c(n:Int) => if(n==0) \"stop\" else á(n-1);
                  á(1)";
    check(source, "String | Boolean", "stop", "")?;
    let tree: Value = serde_json::to_value(compile(source)?)?;
    for (i, name) in ["á", "b", "c"].iter().enumerate() {
        let f = &tree["functions"][i];
        assert_eq!(f["name"], *name);
        assert_eq!(f["result"], "String | Boolean");
        assert_eq!(f["body"]["type"], f["result"]);
        assert_eq!(f["parameters"][0]["slot"], 0);
        assert_eq!(f["parameters"][0]["type"], "Int");
    }
    let call = &tree["functions"][0]["body"]["children"][2];
    assert_eq!(call["function"], 1);
    assert_eq!(call["children"][0]["kind"], "subtract");
    assert_eq!(call["children"][0]["children"][1]["value"], "1");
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
        "function sum(n:Int):Int => if(n==0) 0 else n+sum(n-1); sum(2000)",
        "Int",
        "2001000",
        "",
    )?;
    let p = compile("function f():Int => f(); f()")?;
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
    if source.contains("print(f(") {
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
        let source = format!(
            r#"function f(x){annotation} => let mut y = if(true) 0 else "" in {{{body}}}; f(4)"#
        );
        if body.contains("x+1") || body.contains("mut z") {
            numeric_choices(&source)?;
        }
        check_assignment(&source.replace("f(4)", "f(4.0)"), "Number | String", result)?;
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
            numeric_choices(&format!("{declarations} {rest} print(f(4))"))?;
            check_assignment(
                &format!("{declarations} {rest} print(f(4.0))"),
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
fn only_floating_remainders_support_equality() -> TestResult {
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
            compile(&source.replace("f(x)", "f(x:Int)"))
                .err()
                .ok_or("compared checked remainder")?
                .code,
            "operand_type"
        );
    }
    assert_eq!(
        compile("function f(x) => x%2; f(4)")
            .err()
            .ok_or("defaulted remainder")?
            .code,
        "ambiguous_parameter"
    );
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
        numeric_choices(&format!("{declaration} 0"))?;
        numeric_choices(&format!("{declaration} f(4,4)"))?;
        let declaration = declaration.replacen(" 1 else", " 1.0 else", 1);
        let tree = serde_json::to_value(compile(&format!("{declaration} 0"))?)?;
        for slot in 0..2 {
            assert_eq!(tree["functions"][0]["parameters"][slot]["type"], "Number");
        }
        check(&format!("{declaration} f(4,4)"), "Boolean", "true", "")?;
    }
    numeric_choices(&format!(
        "{}{{y==z; a:=x; x==y; b:=z; z!=x}}; f(4,4,5)",
        head.replace("x,y", "x,y,z")
    ))?;
    check(
        &format!(
            "{}{{y==z; a:=x; x==y; b:=z; z!=x}}; f(4.0,4,5)",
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
        numeric_choices(&source)?;
        let program = compile(&source.replace("f(4)", "f(4.0)"))?;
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
        "function f(x,y) => let mut a=if(true) 1 else readLine(), mut b=if(true) false else readLine() in {a:=x; b:=y; x @@ y}; f(4.0,false)",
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
        ("for(i in range(0,1))", "4\n", "Ok(1)"),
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
                format!("let mut a=if(true) () else div(1,1) in a:={head} (x%2)"),
                "Int",
                "5",
                "Unit | Result<Int, DivisionByZero>",
                remainder,
                "",
            ),
        ] {
            let declaration = format!("function f(x){annotation} => {body};");
            for entry in ["0".to_string(), format!("f({argument})")] {
                let src = format!("{declaration} {entry}");
                if parameter == "Number" {
                    numeric_choices(&src)?;
                }
                let program = compile(&src.replace(" 1 else readLine()", " 1.0 else readLine()"))?;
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
fn checked_remainder_argument_follows_the_fixed_signature() -> TestResult {
    let take = "function take(x) => let mut a=div(1,1) in a:=x;";
    let f = "function f(x) => take(x%2);";
    for declarations in [format!("{take} {f}"), format!("{f} {take}")] {
        let checked = "Result<Int, DivisionByZero>";
        let tree = serde_json::to_value(compile(&format!("{declarations} 0"))?)?;
        for function in tree["functions"].as_array().ok_or("missing functions")? {
            assert_eq!(function["result"], checked);
            assert_eq!(
                function["parameters"][0]["type"],
                if function["name"] == "take" {
                    checked
                } else {
                    "Int"
                }
            );
        }
        check(&format!("{declarations} f(3)"), checked, "Ok(1)", "")?;
        let invalid = declarations.replace("function f(x)", "function f(x:Number)") + " 0";
        assert_eq!(
            compile(&invalid)
                .err()
                .ok_or("accepted floating remainder")?
                .code,
            "operand_type"
        );
    }
    Ok(())
}

#[test]
fn an_int_branch_constrains_the_opposite_parameter() -> TestResult {
    let branch = "(if(true) Int(1)! else 1)";
    for (op, ty, left, right) in [
        ("+", "Int", "3", "3"),
        ("==", "Boolean", "false", "false"),
        ("%", "Result<Int, DivisionByZero>", "Ok(0)", "Ok(1)"),
    ] {
        for (expr, value) in [
            (format!("x {op} {branch}"), left),
            (format!("{branch} {op} x"), right),
        ] {
            let tree = serde_json::to_value(compile(&format!("function f(x) => {expr}; 0"))?)?;
            let function = &tree["functions"][0];
            assert_eq!(function["parameters"][0]["type"], "Int");
            assert_eq!(function["result"], ty);
            check(&format!("function f(x) => {expr}; f(2)"), ty, value, "")?;
            assert_eq!(
                compile(&format!("function f(x:Number) => {expr}; 0"))
                    .err()
                    .ok_or("accepted mixed arithmetic")?
                    .code,
                "operand_type"
            );
        }
    }
    Ok(())
}

fn numeric_choices(src: &str) -> TestResult {
    let d = compile(src)
        .err()
        .ok_or_else(|| format!("chose an overload for {src}"))?;
    assert_eq!(d.code, "ambiguous_parameter", "{src}");
    assert!(d.message.ends_with("Number, Int"), "{}", d.message);
    Ok(())
}

#[test]
fn aliases_cycles_and_annotations_preserve_only_grounded_results() -> TestResult {
    let f = "function f(b:Boolean)=>let a=g(b) in a;";
    let g = "function g(b:Boolean)=>if(b) 1 else f(true);";
    for decl in [format!("{f}{g}"), format!("{g}{f}")] {
        check(&format!("{decl} let n:Int=f(true) in n"), "Int", "1", "")?;
    }
    for (s, code) in [
        (
            "function f(x)=>let y=x in y;{f(true);f(1.0)}",
            "operand_type",
        ),
        (
            "function f()=>let a=g() in a;function g()=>f();let n:Int=f() in n",
            "unknown_result",
        ),
        ("function f(x)=>x:=1;()", "read_only"),
        (
            "function f(x)=>match(x){Bad=>1;_=>0;};()",
            "unknown_constructor",
        ),
        ("function f(x:Bad)=>x;()", "unknown_type"),
        ("function f():Bad=>1;()", "unknown_type"),
        ("function f(x)=>let a:Bad=x in a;()", "unknown_type"),
        (
            "match(if(true) 1%2 else 3%4){Ok(_)=>1;_=>0;}",
            "ambiguous_literal",
        ),
    ] {
        assert_eq!(
            compile(s).err().ok_or("accepted invalid program")?.code,
            code,
            "{s}"
        );
    }
    check(
        "function id(x)=>x;let r:Int=id(9007199254740993) in r",
        "Int",
        "9007199254740993",
        "",
    )?;
    check("let a=1 in let a=2.0 in a", "Number", "2", "")?;
    Ok(())
}

#[test]
fn arithmetic_needs_a_grounded_recursive_operand() -> TestResult {
    for body in ["-f()", "f()+f()", "f()-f()", "f()*f()", "let a=f() in -a"] {
        let f = format!("function f()=>{body};");
        let g = "function g():Int=>f();";
        for src in [
            format!("{f}{g}0"),
            format!("{g}{f}0"),
            format!("{f}let n:Int=f() in n"),
        ] {
            let d = compile(&src)
                .err()
                .ok_or_else(|| format!("accepted {src}"))?;
            assert_eq!(d.code, "unknown_result", "{src}");
            assert_eq!(&src[d.span.start.offset..d.span.end.offset], "f");
        }
        compile(&format!("function f():Int=>{body};{g}0"))?;
        check(
            &format!("function f()=>if(true)1 else {body};{g}g()"),
            "Int",
            "1",
            "",
        )?;
    }
    Ok(())
}

#[test]
fn forwarding_a_recursive_result_does_not_ground_it() -> TestResult {
    for body in ["x", "let y=x in y", "debug(x)"] {
        let id = format!("function id(x)=>{body};");
        let f = "function f()=>id(f());";
        for declarations in [format!("{id}{f}"), format!("{f}{id}")] {
            for entry in [
                "let n:Int=f() in n",
                "let n:String=f() in n",
                "function g():Number=>f();0",
                "()",
            ] {
                let s = format!("{declarations}{entry}");
                let d = compile(&s).err().ok_or_else(|| format!("accepted {s}"))?;
                assert_eq!(d.code, "unknown_result", "{s}");
                assert_eq!(&s[d.span.start.offset..d.span.end.offset], "f", "{s}");
            }
            for grounded in [
                declarations.replace("id(x)", "id(x:Int)"),
                declarations.replace("function f()", "function f():Int"),
                format!("{declarations}function other()=>id(Int(2)!);"),
                declarations.replace("=>id(f())", "=>if(true)1 else id(f())"),
            ] {
                let s = format!("{grounded}let n:Int=f() in n");
                let doc = serde_json::to_value(compile(&s)?)?;
                for func in doc["functions"].as_array().ok_or("missing functions")? {
                    assert_eq!(func["result"], "Int", "{s}");
                }
            }
        }
    }
    for s in [
        "function id(x)=>x;function pass(y)=>id(y);function f()=>pass(f());let r:Int=f() in r",
        "function id(x)=>-x;function f()=>id(f());let r:Int=f() in r",
        "function id(x)=>x;function f()=>id(g());function g()=>f();let r:Int=g() in r",
    ] {
        assert_eq!(
            compile(s)
                .err()
                .ok_or("accepted an unsupported cycle")?
                .code,
            "unknown_result",
            "{s}"
        );
    }
    // A parameter forwarded to itself is not a recursive return.
    compile("function f(x)=>{x/2;if(true)x else f(x)};()")?;
    check(
        "function id(x)=>x;function f()=>if(true)1 else id(f());let n:Int=f() in n",
        "Int",
        "1",
        "",
    )?;
    Ok(())
}

#[test]
fn operator_relations_can_determine_a_recursive_signature() -> TestResult {
    // All entries evaluate only 0. No result depends on executing recursion.
    for (op, annotation, expected) in [
        ("%", "", "Number"),
        ("%", ":Number", "Number"),
        ("%", ":Int", "operand_type"),
        ("+", "", "unknown_result"),
        ("+", ":Number", "Number"),
        ("+", ":Int", "Int"),
    ] {
        let f = format!("function f(){annotation}=>g(){op}g();");
        let g = "function g()=>f();";
        for s in [
            format!("{}0", f.replace("g()", "f()")),
            format!("{f}{g}0"),
            format!("{g}{f}0"),
        ] {
            if matches!(expected, "unknown_result" | "operand_type") {
                assert_eq!(
                    compile(&s)
                        .err()
                        .ok_or_else(|| format!("accepted {s}"))?
                        .code,
                    expected,
                    "{s}"
                );
            } else {
                let doc = serde_json::to_value(compile(&s)?)?;
                for func in doc["functions"].as_array().ok_or("missing functions")? {
                    assert_eq!(func["result"], expected, "{s}");
                    assert_eq!(func["body"]["type"], expected, "{s}");
                }
                check(&s, "Number", "0", "")?;
            }
        }
    }
    assert_eq!(
        compile("function f()=>f();0")
            .err()
            .ok_or("accepted a circular result")?
            .code,
        "unknown_result"
    );
    Ok(())
}
