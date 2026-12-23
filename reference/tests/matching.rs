use hulk_reference::{compile, run};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn check(source: &str, input: &str, ty: &str, value: &str, output: &str) -> TestResult {
    let program = compile(source)?;
    assert_eq!(program.result_type().to_string(), ty, "{source}");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let result = run(&program, &mut input.as_bytes(), &mut out, &mut err)?;
    assert_eq!(result.to_string(), value, "{source}");
    assert_eq!(out, output.as_bytes(), "{source}");
    assert!(err.is_empty());
    Ok(())
}

#[test]
fn guards_keep_effects_but_release_their_names() -> TestResult {
    check(
        r#"let mut n = 0, x = "outside" in {
        print(match ({ print("subject"); readLine() }) {
            None if {print("skipped");true} => "eof";
            Some(?x) if {print(x); n:=n+1; false} => readLine()!;
            Some(?x) if n==1 => x @@ readLine()!;
            _ => readLine()!;
        });
        x
    }"#,
        "Ada\nLin\n",
        "String",
        "outside",
        "subject\nAda\nAda Lin\n",
    )?;
    check(
        r#"let mut s = "start" in match(s) {
        ?old if {s:="changed";false} => old;
        "start" => s;
        _ => "wrong";
    }"#,
        "",
        "String",
        "changed",
        "",
    )
}

#[test]
fn guard_failure_stops_the_search() -> TestResult {
    let p = compile(
        r#"match(true) {
        ?b if {print(b); div(1,0)! == 1} => print(1);
        _ => print(2);
    }"#,
    )?;
    let mut out = Vec::new();
    let error = run(&p, &mut &b""[..], &mut out, &mut Vec::new())
        .err()
        .ok_or("expected failure")?;
    assert_eq!(error.code, "failed_result");
    assert_eq!(out, b"true\n");
    Ok(())
}

#[test]
fn payloads_have_precise_types() -> TestResult {
    for (source, ty, value) in [
        (
            "match(Int(0.5)){Err(?e)=>e;Ok(?n)=>n;}",
            "Int | ConversionError",
            "Fractional",
        ),
        (
            "match(div(1,0)){Ok(?n)=>n;Err(?e)=>e;}",
            "Int | DivisionByZero",
            "DivisionByZero",
        ),
        (
            "match(range(0,1,0)){Ok(?r)=>r;Err(?e)=>e;}",
            "Range | ZeroStep",
            "ZeroStep",
        ),
        (
            "match(range(0,3,1)){Ok(?r)=>for(i in r) i;Err(_)=>();}",
            "Int | Unit",
            "2",
        ),
        (
            "match(div(-9007199254740993,1)){Ok(-9007199254740993)=>true;_=>false;}",
            "Boolean",
            "true",
        ),
        ("match(-1.25){-1.25=>true;_=>false;}", "Boolean", "true"),
        ("match(()){()=>1;}", "Number", "1"),
        (
            "match(if(true) readLine() else false){true=>1;false=>2;None=>3;Some(_)=>4;}",
            "Number",
            "3",
        ),
        (
            "match(if(false) Int(1) else range(0,1,1)){Ok(?v)=>v;Err(_)=>();}",
            "Int | Unit | Range",
            "Range(0, 1, 1)",
        ),
    ] {
        check(source, "", ty, value, "")?;
    }
    Ok(())
}

#[test]
fn constraints_cross_arms_and_recursive_calls() -> TestResult {
    check(
        "function f(x)=>match(x%2){Ok(?v)=>v;Err(_)=>0;};f(3)",
        "",
        "Number | Int",
        "1",
        "",
    )?;
    check(
        "function f(x)=>match(x){Ok(?r)=>for(i in r) i;Err(_)=>();};f(range(0,1,1))",
        "",
        "Int | Unit",
        "0",
        "",
    )?;
    check(
        "function f(x):ZeroStep=>match(x){Err(?e)=>e;Ok(_)=>f(range(0,1,0));};f(range(0,1,1))",
        "",
        "ZeroStep",
        "ZeroStep",
        "",
    )?;
    for source in [
        "function f(x):Int=>match(x){?a=>a+1;};f(9007199254740992)",
        "function f(b):Int=>match(b){true=>9007199254740993;false=>0;};f(true)",
        "function f(n:Int)=>match(n){0=>n;_=>f(n-1)+9007199254740993;};f(1)",
        "let x:Int=match(true){true=>9007199254740993;false=>1; } in x",
        "function f(n:Int)=>n; f(match(true){true=>9007199254740993;_=>1;})",
    ] {
        check(source, "", "Int", "9007199254740993", "")?;
    }
    check(
        r#"function f(line) => match(line){Some(?s)=>s;None=>"EOF";};
        let l:Option<String>=readLine() in f(l)"#,
        "hello",
        "String",
        "hello",
        "",
    )?;
    check(
        "function q():Result<Int, DivisionByZero>=>div(3,2);
        match(q()){Ok(?n)=>n;Err(_)=>false;}",
        "",
        "Int | Boolean",
        "1",
        "",
    )
}

#[test]
fn check_every_arm_and_reject_missing_or_redundant_cases() -> TestResult {
    for (source, code) in [
        (
            r#"match(readLine()){Some(?s) if s==""=>1;Some(?s) if s!=""=>2;None=>0;}"#,
            "non_exhaustive_match",
        ),
        ("match(true){_ if true=>1;}", "non_exhaustive_match"),
        (
            "match(div(2,1)){Ok(2)=>1;Err(_)=>0;}",
            "non_exhaustive_match",
        ),
        ("match(true){}", "non_exhaustive_match"),
        ("match(true){true=>1;false=>2;_=>3;}", "unreachable_arm"),
        (
            r#"match(readLine()){Some(_)=>1;Some("") if false=>2;None=>0;}"#,
            "unreachable_arm",
        ),
        (
            "match(div(1,2)){Ok(_)=>1;Err(_)=>2;?v=>3;}",
            "unreachable_arm",
        ),
        ("match(0){-0=>1;0.0=>2;_=>3;}", "unreachable_arm"),
        (r#"match("a"){"a"=>1;"\u{61}"=>2;_=>3;}"#, "unreachable_arm"),
        ("match(true){true=>1;false=>print(1)/2;}", "operand_type"),
        ("match(true){true=>1;false if 1=>2;_=>3;}", "operand_type"),
        (
            "function f():Int=>match(true){true=>1;false=>false;}; f()",
            "operand_type",
        ),
        ("match(true){?n=>n:=false;}", "read_only"),
        ("{match(true){?n=>n;};n}", "unknown_variable"),
        (
            "match(readLine()){Some(?s)=>s;None if s=>1;_=>0;}",
            "unknown_variable",
        ),
        ("match(readLine()){Some(s)=>1;_=>0;}", "unknown_constructor"),
        ("match(readLine()){Some(1)=>1;_=>0;}", "pattern_type"),
        ("match(readLine()){Ok(_)=>1;_=>0;}", "pattern_type"),
        ("match(readLine()){None(_)=>1;_=>0;}", "arity"),
        ("match(readLine()){Some=>1;_=>0;}", "arity"),
    ] {
        let d = compile(source)
            .err()
            .ok_or_else(|| format!("accepted {source}"))?;
        assert_eq!((d.phase, d.code), ("check", code), "{source}");
    }
    Ok(())
}

#[test]
fn verified_arms_preserve_sites_and_slots() -> TestResult {
    let src = "match(readLine()){Some(?ñ) if ñ!=\"\"=>ñ;_=>false;}";
    let root = serde_json::to_value(compile(src)?)?;
    let node = &root["root"];
    assert_eq!(node["kind"], "match");
    assert_eq!(node["children"][0]["type"], "Option<String>");
    let arm = &node["arms"][0];
    assert_eq!(arm["pattern"]["name"], "Some");
    let arg = &arm["pattern"]["argument"];
    assert_eq!(
        arg["binding"]["start"]["offset"],
        src.find('ñ').ok_or("missing name")?
    );
    assert_eq!(
        arg["binding"]["end"]["offset"],
        src.find('ñ').ok_or("missing name")? + 2
    );
    assert_eq!(arg["type"], "String");
    assert_eq!(arg["slot"], 0);
    assert_eq!(arm["guard"]["children"][0]["slot"], 0);
    assert_eq!(arm["body"]["slot"], 0);
    assert_eq!(
        arm["arrow"]["start"]["offset"],
        src.find("=>").ok_or("missing arrow")?
    );
    assert_eq!(node["type"], "String | Boolean");
    Ok(())
}

#[test]
fn bounded_nesting_in_bodies_and_patterns() -> TestResult {
    let nested = |n| "match(true){_=>".repeat(n) + "1" + &";}".repeat(n);
    check(&nested(95), "", "Number", "1", "")?;
    for src in [
        nested(96),
        format!("match(true){{{}", "Some(".repeat(20000)),
    ] {
        assert_eq!(
            compile(&src).err().ok_or("expected limit")?.code,
            "nesting_limit"
        );
    }
    Ok(())
}

#[test]
fn forward_result_can_supply_a_pattern_independently_of_the_parameter() -> TestResult {
    let f = "function f(x)=>{match(if(true)x else g()){None=>0;_=>1;};!x};";
    let g = "function g()=>readLine();";
    for source in [format!("{f}{g}f(true)"), format!("{g}{f}f(true)")] {
        check(&source, "", "Boolean", "false", "")?;
    }
    Ok(())
}

#[test]
fn coverage_constrains_each_unknown_union_member() -> TestResult {
    let missing = "function f(x)=>match(x){Some(_) if true=>1; None=>0;};f(readLine())";
    assert_eq!(
        compile(missing)
            .err()
            .ok_or("accepted guarded coverage")?
            .code,
        "non_exhaustive_match"
    );
    check(
        "function f(x)=>match(if(true)x else readLine()){Some(_)=>1;None=>2;true=>3;false=>4;};f(false)",
        "",
        "Number",
        "4",
        "",
    )?;
    for alternative in ["readLine()", "g()"] {
        let prefix = format!("function f(x)=>match(if(true)x else {alternative})");
        let suffix = ";function g()=>readLine();f(readLine())";
        check(
            &format!("{prefix}{{Some(_)=>1;None=>0;}}{suffix}"),
            "line",
            "Number",
            "1",
            "",
        )?;
        for arms in ["None=>0;_=>1;", "Some(?s) if s==\"\"=>0;_=>1;"] {
            let source = format!("{prefix}{{{arms}}}{suffix}");
            check(
                &source,
                "",
                "Number",
                if arms.starts_with("None") { "0" } else { "1" },
                "",
            )?;
            ambiguous_without_call(&source)?;
        }
    }
    check(
        "function f(x)=>match(if(true)x else false){Some(_)=>1;None=>0;_=>2;};f(readLine())",
        "",
        "Number",
        "0",
        "",
    )?;
    Ok(())
}

#[test]
fn patterns_constrain_one_overload_across_all_operands() -> TestResult {
    let division = "Result<Int, DivisionByZero>";
    for (expr, pattern, parameter, subject, y, expected) in [
        ("x%y", "Ok(_)", "Int", division, 1, "1"),
        ("x%y", "Ok(_)", "Int", division, 0, "0"),
        ("x%y", "Err(_)", "Int", division, 1, "0"),
        ("x%y", "Err(_)", "Int", division, 0, "1"),
        ("x+y", "0.0", "Number", "Number", 1, "0"),
        ("x+y", "0.0", "Number", "Number", -2, "1"),
        ("(x+y)%y", "Ok(_)", "Int", division, 1, "1"),
    ] {
        let src = format!("function f(x,y)=>match({expr}){{{pattern}=>1;_=>0;}};f(2,{y})");
        let tree = serde_json::to_value(compile(&src)?)?;
        let f = &tree["functions"][0];
        assert_eq!(f["parameters"][0]["type"], parameter, "{src}");
        assert_eq!(f["parameters"][1]["type"], parameter, "{src}");
        assert_eq!(f["body"]["children"][0]["type"], subject, "{src}");
        check(&src, "", "Number", expected, "")?;
    }
    Ok(())
}

#[test]
fn only_equivalent_alternatives_share_a_pattern_constraint() -> TestResult {
    let choose = "match(if(true)x else y){0.0=>1;_=>0;}";
    for body in [format!("x+y;{choose}"), format!("{choose};x+y")] {
        check(
            &format!("function f(x,y){{{body}}}f(0,1)"),
            "",
            "Number",
            "1",
            "",
        )?;
    }
    for source in [
        format!("function f(x,y)=>{choose};f(0,1)"),
        "function f(x,y)=>match(if(true)x+y else 0.0){0.0=>1;_=>0;};f(0,1)".to_owned(),
        "function f(x,y)=>match(if(true)x%y else g()){Ok(_)=>1;_=>0;};function g()=>div(1,1);f(0,1)".to_owned(),
    ] {
        assert_eq!(compile(&source).err().ok_or("specialized an independent alternative")?.code,"ambiguous_parameter","{source}");
    }
    Ok(())
}

#[test]
fn one_operand_class_can_supply_two_subject_types() -> TestResult {
    for (selected, value) in [("true", "0"), ("false", "1")] {
        let src =
            format!("function f(x,y)=>match(if({selected})x else x%y){{Ok(_)=>1;_=>0;}};f(2,1)");
        check(&src, "", "Number", value, "")?;
        let tree = serde_json::to_value(compile(&src)?)?;
        assert_eq!(
            tree["functions"][0]["body"]["children"][0]["type"],
            "Int | Result<Int, DivisionByZero>"
        );
    }
    Ok(())
}

#[test]
fn separate_alternatives_can_each_supply_a_required_pattern() -> TestResult {
    for (expr, pat, input, subject, second) in [
        (
            "y%1",
            "Ok(_)",
            "Int",
            "Option<String> | Result<Int, DivisionByZero>",
            "2",
        ),
        ("y+1", "0.0", "Number", "Number | Option<String>", "0"),
    ] {
        for (cond, expected) in [("true", "1"), ("false", second)] {
            // The first requirement has two possible suppliers until Some fixes x.
            for arms in [
                format!("{pat}=>2;Some(_)=>1;"),
                format!("Some(_)=>1;{pat}=>2;"),
            ] {
                let decl =
                    format!("function f(x,y)=>match(if({cond})x else {expr}){{{arms}_=>0;}};");
                let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
                let f = &tree["functions"][0];
                assert_eq!(f["parameters"][0]["type"], "Option<String>");
                assert_eq!(f["parameters"][1]["type"], input);
                assert_eq!(f["body"]["children"][0]["type"], subject);
                assert_eq!(f["result"], "Number");
                check(
                    &format!("{decl}f(readLine(),2)"),
                    "Ada\n",
                    "Number",
                    expected,
                    "",
                )?;
            }
        }
    }
    Ok(())
}

#[test]
fn supplier_constraints_propagate_between_matches_but_do_not_guess() -> TestResult {
    let a = "match(if(true)x else y%1){Ok(_)=>1;_=>0;}";
    let b = "match(if(true)x else z+1){Some(_)=>1;0.0=>2;_=>0;}";
    for body in [format!("{a};{b}"), format!("{b};{a}")] {
        compile(&format!("function f(x,y,z){{{body}}}()"))?;
    }
    for source in [
        "function f(x,y)=>match(if(true)x else y){Some(_)=>1;Ok(_)=>2;_=>0;};()",
        "function f(x,y)=>match(if(true)x else y%1){Ok(_)=>1;_=>0;};()",
        "function f(x,y)=>match(if(true)x else y){0.0=>1;_=>0;};()",
    ] {
        assert_eq!(
            compile(source).err().ok_or("guessed a supplier")?.code,
            "ambiguous_parameter",
            "{source}"
        );
    }
    Ok(())
}

#[test]
fn built_in_sums_agree_on_coverage_payload_types_and_runtime_tags() -> TestResult {
    for (subject, input, pattern, payload, expected) in [
        ("readLine()", "Ada\n", "Some(?v)", "String", "Ada"),
        ("readLine()", "", "None", "Unit", "()"),
        ("Int(3)", "", "Ok(?v)", "Int", "3"),
        ("Int(0.5)", "", "Err(?v)", "ConversionError", "Fractional"),
        ("div(4,2)", "", "Ok(?v)", "Int", "2"),
        (
            "div(4,0)",
            "",
            "Err(?v)",
            "DivisionByZero",
            "DivisionByZero",
        ),
        ("range(0,2,1)", "", "Ok(?v)", "Range", "Range(0, 2, 1)"),
        ("range(0,2,0)", "", "Err(?v)", "ZeroStep", "ZeroStep"),
    ] {
        let other = match pattern {
            "Some(?v)" => "None",
            "None" => "Some(_)",
            "Ok(?v)" => "Err(_)",
            _ => "Ok(_)",
        };
        let body = if pattern == "None" { "()" } else { "v" };
        let source = format!("match({subject}){{{pattern}=>{body};{other}=>false;}}");
        let p = compile(&source)?;
        let tree = serde_json::to_value(&p)?;
        let arm = &tree["root"]["arms"][0];
        assert_eq!(arm["body"]["type"], payload, "{source}");
        assert_eq!(arm["pattern"]["name"], pattern.trim_end_matches("(?v)"));
        if pattern == "None" {
            assert_eq!(
                arm["pattern"].get("argument"),
                Some(&serde_json::Value::Null)
            );
        } else {
            assert_eq!(arm["pattern"]["argument"]["type"], payload, "{source}");
        }
        let result = run(&p, &mut input.as_bytes(), &mut Vec::new(), &mut Vec::new())?;
        assert_eq!(result.to_string(), expected, "{source}");
    }
    Ok(())
}

#[test]
fn a_unique_payload_type_can_identify_its_supplier() -> TestResult {
    for equality in ["s==y", "y==s"] {
        for arm in [
            format!("Some(?s) if {equality}=>1"),
            format!("Some(?s)=>if({equality})1 else 0"),
        ] {
            let decl = format!("function f(x,y)=>match(if(true)x else y){{{arm};_=>0;}};");
            let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
            let params = &tree["functions"][0]["parameters"];
            assert_eq!(params[0]["type"], "Option<String>");
            assert_eq!(params[1]["type"], "String");
            check(
                &format!("{decl}f(readLine(),\"Ada\")"),
                "Ada\n",
                "Number",
                "1",
                "",
            )?;
        }
    }
    let ambiguous = "function f(x,y)=>match(if(true)x else y){Some(?s) if true=>1;_=>0;};()";
    assert_eq!(
        compile(ambiguous).err().ok_or("guessed a supplier")?.code,
        "ambiguous_parameter"
    );
    Ok(())
}

#[test]
fn joint_pattern_requirements_constrain_shared_parameters() -> TestResult {
    let a = "match(if(true)x else y){true=>1;()=>2;_=>0;}";
    let b = "match(if(true)y else z){()=>2;Some(_)=>3;_=>0;}";
    for (first, last, value) in [(a, b, "2"), (b, a, "1")] {
        let decl = format!("function f(x,y,z){{{first};{last}}}");
        let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
        let params = &tree["functions"][0]["parameters"];
        assert_eq!(params[0]["type"], "Boolean");
        assert_eq!(params[1]["type"], "Unit");
        assert_eq!(params[2]["type"], "Option<String>");
        check(
            &format!("{decl}f(true,(),readLine())"),
            "Ada\n",
            "Number",
            value,
            "",
        )?;
    }
    for (args, body) in [("x,y", a), ("y,z", b)] {
        let source = format!("function f({args})=>{body};()");
        assert_eq!(
            compile(&source).err().ok_or("guessed a permutation")?.code,
            "ambiguous_parameter"
        );
    }
    Ok(())
}

#[test]
fn remainder_payloads_constrain_operand_types_in_guards_and_bodies() -> TestResult {
    for (condition, loop_value, guard_value) in [("true", "()", "0"), ("false", "0", "1")] {
        let subject = format!("match(if({condition})x%1 else range(0,1,1))");
        for (result, arms, ty, value) in [
            (
                ":Range",
                "Ok(?r)=>r;_=>range(0,1);",
                "Range",
                "Range(0, 1, 1)",
            ),
            ("", "Ok(?r)=>for(i in r)i;_=>();", "Int | Unit", loop_value),
            (
                "",
                "Ok(?r) if {for(i in r)i;true}=>1;_=>0;",
                "Number",
                guard_value,
            ),
        ] {
            let decl = format!("function f(x){result}=>{subject}{{{arms}}};");
            let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
            assert_eq!(tree["functions"][0]["parameters"][0]["type"], "Number");
            check(&format!("{decl}f(2)"), "", ty, value, "")?;
        }
    }
    let error =
        "function f(x):ConversionError=>match(if(false)x%1 else Int(0.5)){Err(?e)=>e;_=>f(2);};";
    let tree = serde_json::to_value(compile(&format!("{error}()"))?)?;
    assert_eq!(tree["functions"][0]["parameters"][0]["type"], "Number");
    check(
        &format!("{error}f(2)"),
        "",
        "ConversionError",
        "Fractional",
        "",
    )?;
    let ambiguous =
        "function f(x)=>match(if(true)x%1 else range(0,1,1)){Ok(?r)=>r;_=>range(0,1);};f(2)";
    assert_eq!(
        compile(ambiguous)
            .err()
            .ok_or("guessed a payload type")?
            .code,
        "ambiguous_parameter"
    );
    Ok(())
}

#[test]
fn a_fallback_requires_a_reachable_subject_alternative() -> TestResult {
    for (condition, value) in [("true", "3"), ("false", "1")] {
        for fallback in ["_", "?other"] {
            let decl = format!(
                "function f(x)=>match(if({condition})x%1 else div(1,1)){{Ok(_)=>1;Err(_)=>2;{fallback}=>3;}};"
            );
            let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
            assert_eq!(tree["functions"][0]["parameters"][0]["type"], "Number");
            check(&format!("{decl}f(2)"), "", "Number", value, "")?;
        }
    }
    let exhaustive = "function f(x)=>match(if(true)x%1 else div(1,1)){Ok(_)=>1;Err(_)=>2;};()";
    let tree = serde_json::to_value(compile(exhaustive)?)?;
    assert_eq!(tree["functions"][0]["parameters"][0]["type"], "Int");
    let ambiguous =
        "function f(x)=>match(if(true)x%1 else div(1,1)){Ok(_) if true=>1;Err(_)=>2;_=>3;};f(2)";
    assert_eq!(
        compile(ambiguous)
            .err()
            .ok_or("guard counted as coverage")?
            .code,
        "ambiguous_parameter"
    );
    Ok(())
}

#[test]
fn nested_payload_constraints_reach_the_original_supplier() -> TestResult {
    for (condition, value) in [("true", "1"), ("false", "0")] {
        for arm in [
            "Ok(?v)=>match(v){0=>1;_=>0;}",
            "Ok(?v) if match(v){0=>true;_=>false;}=>1",
            "Ok(0)=>1",
        ] {
            let decl = format!(
                "function f(x)=>match(if({condition})x%1 else range(0,1,1)){{{arm};_=>0;}};"
            );
            let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
            assert_eq!(tree["functions"][0]["parameters"][0]["type"], "Int");
            assert_eq!(tree["functions"][0]["result"], "Number");
            check(&format!("{decl}f(2)"), "", "Number", value, "")?;
        }
    }
    let decl = "function f(x)=>match(if(false)x else readLine()){Some(?s)=>match(if(false)s else x){true=>1;_=>0;};_=>0;};";
    let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
    assert_eq!(tree["functions"][0]["parameters"][0]["type"], "Boolean");
    check(&format!("{decl}f(true)"), "Ada\n", "Number", "1", "")?;
    let ambiguous = "function f(x)=>match(if(true)x%1 else range(0,1,1)){Ok(?v)=>match(if(true)v else 0){0=>1;_=>0;};_=>0;};f(2)";
    assert_eq!(
        compile(ambiguous).err().ok_or("guessed a supplier")?.code,
        "ambiguous_parameter"
    );
    Ok(())
}

#[test]
fn digit_usefulness_depends_on_the_entire_subject() -> TestResult {
    let decl = "function f(x)=>match(if(true)x+1 else Int(0)!){9007199254740992=>0;9007199254740993=>1;_=>2;};";
    let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
    assert_eq!(tree["functions"][0]["parameters"][0]["type"], "Int");
    check(&format!("{decl}f(9007199254740992)"), "", "Number", "1", "")?;
    let rounded = decl.replace("f(x)", "f(x:Number)") + "()";
    assert_eq!(
        compile(&rounded)
            .err()
            .ok_or("accepted rounded duplicates")?
            .code,
        "unreachable_arm"
    );
    let ambiguous = "function f(x)=>match(if(true)x+1 else Int(0)!){1=>0;2=>1;_=>2;};f(1)";
    assert_eq!(
        compile(ambiguous)
            .err()
            .ok_or("guessed numeric overload")?
            .code,
        "ambiguous_parameter"
    );
    Ok(())
}

#[test]
fn pattern_depth_is_independent_of_expression_height() -> TestResult {
    for n in 93..=95 {
        let expr = "match(readLine()){Some(_)=>1;None=>0;}";
        for (src, want) in [
            ("(".repeat(n) + expr + &")".repeat(n), "1"),
            ("-".repeat(n) + expr, if n % 2 == 0 { "1" } else { "-1" }),
            (expr.to_string() + &"+0".repeat(n), "1"),
        ] {
            if n + 2 <= 96 {
                check(&src, "Ada\n", "Number", want, "")?;
            } else {
                assert_eq!(
                    compile(&src).err().ok_or("accepted height 97")?.code,
                    "nesting_limit"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn arithmetic_literals_wait_for_the_payload_type() -> TestResult {
    check(
        "function f(x)=>match(x%1){Ok(?v)=>v+1;Err(_)=>Int(0)!;};f(2)",
        "",
        "Int",
        "1",
        "",
    )
}

#[test]
fn blocks_check_each_alias_use_and_forward_only_the_last_term() -> TestResult {
    let source = "function f(x,y):Int=>match(if(true)x else y){?s=>{s;s;true;s};};f(2,3)";
    let invalid = "function f(x,y):Int=>match(if(true)x else y){?s=>{s;s;!s;s};};f(2,3)";
    assert_eq!(
        compile(invalid)
            .err()
            .ok_or("accepted invalid alias use")?
            .code,
        "operand_type"
    );
    check(source, "", "Int", "2", "")
}

#[test]
fn matching_operands_constrain_all_ok_suppliers() -> TestResult {
    for (left, first) in [("x%1", "f(2,2)"), ("x", "f(0,2)")] {
        for equality in ["v==y", "y==v"] {
            for (cond, call, value) in [("true", first, "2"), ("false", "f(2,0)", "1")] {
                let decl = format!(
                    "function f(x,y)=>match(if({cond}){left} else y%1){{Ok(?v) if {equality}=>1;0.0=>2;_=>0;}};"
                );
                let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
                let f = &tree["functions"][0];
                assert_eq!(f["parameters"][0]["type"], "Number");
                assert_eq!(f["parameters"][1]["type"], "Int");
                assert_eq!(f["body"]["arms"][0]["pattern"]["argument"]["type"], "Int");
                check(&format!("{decl}{call}"), "", "Number", value, "")?;
                let ambiguous = decl.replace(equality, "true") + call;
                // A bare x supplied by digits cannot be a Result. With
                // two remainders either operand can supply Ok instead.
                if left == "x" {
                    check(&ambiguous, "", "Number", value, "")?;
                    ambiguous_without_call(&ambiguous)?;
                    continue;
                }
                assert_eq!(
                    compile(&ambiguous)
                        .err()
                        .ok_or("specialized a constant guard")?
                        .code,
                    "ambiguous_parameter"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn cycles_preserve_correlations_between_operand_classes() -> TestResult {
    let a = "match(if(true)x%1 else y%1){Ok(_)=>1;0.0=>2;_=>0;}";
    let b = "match(if(true)y%1 else z%1){Ok(_)=>1;0.0=>2;_=>0;}";
    let c = "match(if(true)x%1 else z%1){Ok(_)=>1;_=>0;}";
    for (first, second, last, expected) in [(a, b, c, "1"), (c, b, a, "1"), (a, c, b, "2")] {
        let decl = format!("function f(x,y,z){{{first};{second};{last}}}");
        let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
        let params = &tree["functions"][0]["parameters"];
        for (slot, ty) in ["Int", "Number", "Int"].into_iter().enumerate() {
            assert_eq!(params[slot]["type"], ty);
        }
        check(&format!("{decl}f(2,2,2)"), "", "Number", expected, "")?;
    }
    for body in [format!("{a};{b}"), format!("{a};{b};{a}")] {
        let ambiguous = format!("function f(x,y,z){{{body}}}f(2,2,2)");
        assert_eq!(
            compile(&ambiguous)
                .err()
                .ok_or("guessed a cyclic solution")?
                .code,
            "ambiguous_parameter"
        );
    }
    Ok(())
}

#[test]
fn extraction_cannot_supply_a_constructor() -> TestResult {
    let decl = "function f(x)=>match(if(true)x else x!){Some(_)=>1;_=>0;};";
    let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
    assert_eq!(
        tree["functions"][0]["parameters"][0]["type"],
        "Option<String>"
    );
    check(&format!("{decl}f(readLine())"), "Ada\n", "Number", "1", "")?;
    let independent = decl.replace("x!", "readLine()") + "f(readLine())";
    check(&independent, "Ada", "Number", "1", "")?;
    ambiguous_without_call(&independent)?;
    Ok(())
}

#[test]
fn recursive_results_share_their_original_suppliers() -> TestResult {
    let ty = "Number | Option<String>";
    for (params, subject, call) in [
        (
            "x,b:Boolean",
            "if(b)x else f(x,true)",
            "f(readLine(),false)",
        ),
        (
            "x,b:Boolean",
            "if(!b)f(x,true) else x",
            "f(readLine(),false)",
        ),
        ("x", "if(true)x else f(x)", "f(readLine())"),
    ] {
        let decl = format!("function f({params})=>match({subject}){{Some(_)=>x;_=>0;}};");
        let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
        assert_eq!(
            tree["functions"][0]["parameters"][0]["type"],
            "Option<String>"
        );
        assert_eq!(tree["functions"][0]["result"], ty);
        let source = format!("{decl}{call}");
        check(&source, "Ada\n", ty, r#"Some("Ada")"#, "")?;
        check(&source, "", ty, "0", "")?;
    }
    Ok(())
}

#[test]
fn cyclic_choices_need_a_joint_witness() -> TestResult {
    let mut arms = [
        "match(if(true)c else d){None=>1;Some(_)=>0;()=>2;}",
        "match(if(true)a else e){None=>1;Some(_)=>0;()=>2;}",
        "match(if(true)b else if(true)d else e){None=>1;Some(_)=>0;()=>2;}",
        "match(if(true)a else if(true)b else d){None=>1;Some(_)=>0;()=>2;}",
        "match(if(true)b else if(true)c else e){None=>1;Some(_)=>0;()=>2;}",
        "match(if(true)a else if(true)b else c){None=>1;_=>2;}",
    ];
    let ambiguous = format!("function f(a,b,c,d,e){{{}}}()", arms[..5].join(";"));
    assert_eq!(
        compile(&ambiguous)
            .err()
            .ok_or("lost inverse solution")?
            .code,
        "ambiguous_parameter"
    );
    for _ in 0..2 {
        let decl = format!("function f(a,b,c,d,e){{{}}}", arms.join(";"));
        let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
        for i in 0..5 {
            assert_eq!(
                tree["functions"][0]["parameters"][i]["type"],
                if i < 3 { "Option<String>" } else { "Unit" }
            );
        }
        check(
            &format!("{decl}f(readLine(),readLine(),readLine(),(),())"),
            "",
            "Number",
            "1",
            "",
        )?;
        arms.reverse();
    }
    Ok(())
}

#[test]
fn mutual_calls_forward_the_original_match_source() -> TestResult {
    let f = "function f(x)=>match(if(true)x else g()){Some(_)=>x;_=>0;};";
    let g = "function g()=>f(readLine());";
    for decl in [format!("{f}{g}"), format!("{g}{f}")] {
        compile(&format!("{decl}()"))?;
        check(
            &format!("{decl}g()"),
            "Ada\n",
            "Number | Option<String>",
            r#"Some("Ada")"#,
            "",
        )?;
        let independent = decl.replace("else g()", "else readLine()");
        check(
            &format!("{independent}g()"),
            "Ada",
            "Number | Option<String>",
            r#"Some("Ada")"#,
            "",
        )?;
        compile(&format!("{independent}()"))?;
    }
    Ok(())
}

#[test]
fn let_preserves_extraction_outputs_without_specializing_the_initializer() -> TestResult {
    let decl = "function f(x)=>match(if(true)x else (let a=x! in a)){Some(_)=>1;_=>0;};";
    let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
    assert_eq!(
        tree["functions"][0]["parameters"][0]["type"],
        "Option<String>"
    );
    let call = format!("{decl}f(readLine())");
    check(&call, "Ada\n", "Number", "1", "")?;
    check(&call, "", "Number", "0", "")?;
    let other = call.replace("true", "false");
    check(&other, "Ada\n", "Number", "0", "")?;
    empty_option(&other)?;
    let direct = call.replace("x!", "readLine()");
    check(&direct, "Ada", "Number", "1", "")?;
    ambiguous_without_call(&direct)?;
    let via_alias = r#"function f(x)=>let a=x! in a=="";()"#;
    let tree = serde_json::to_value(compile(via_alias)?)?;
    assert_eq!(
        tree["functions"][0]["parameters"][0]["type"],
        "Option<String>"
    );
    Ok(())
}

fn empty_option(source: &str) -> TestResult {
    let program = compile(source)?;
    let error = run(&program, &mut &b""[..], &mut Vec::new(), &mut Vec::new())
        .err()
        .ok_or("extraction succeeded at EOF")?;
    assert_eq!(error.code, "empty_option");
    Ok(())
}

#[test]
fn recursive_payloads_only_supply_their_possible_types() -> TestResult {
    let result = "Option<String> | Result<Int, ConversionError>";
    for tag in ["Ok", "Err"] {
        let decl = format!(
            "function f(x)=>match(if(true)x else match(f(x)){{{tag}(?v)=>v;_=>();}}){{Some(_)=>x;_=>Int(1);}};"
        );
        let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
        assert_eq!(
            tree["functions"][0]["parameters"][0]["type"],
            "Option<String>"
        );
        assert_eq!(tree["functions"][0]["result"], result);
        let call = format!("{decl}f(readLine())");
        check(&call, "Ada\n", result, r#"Some("Ada")"#, "")?;
        check(&call, "", result, "Ok(1)", "")?;
        let independent = call.replace("_=>();", "_=>readLine();");
        check(&independent, "Ada", result, r#"Some("Ada")"#, "")?;
        ambiguous_without_call(&independent)?;
    }
    Ok(())
}

#[test]
fn extraction_requires_the_same_concrete_sum_across_arms() -> TestResult {
    for (known, input, arg, result, value) in [
        (
            "readLine()",
            "Option<String>",
            "readLine()",
            "String",
            "Ada",
        ),
        (
            "div(1,1)",
            "Result<Int, DivisionByZero>",
            "div(9,3)",
            "Int",
            "3",
        ),
    ] {
        for arms in [
            format!("true=>x;false=>{known};"),
            format!("false=>{known};true=>x;"),
        ] {
            let decl = format!("function f(x)=>match(true){{{arms}}}!;");
            let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
            assert_eq!(tree["functions"][0]["parameters"][0]["type"], input);
            let call = format!("{decl}f({arg})");
            check(&call, "Ada\n", result, value, "")?;
            if known == "readLine()" {
                empty_option(&call)?;
            }
        }
    }
    let linked = "function f(x,y){match(x){Some(_)=>1;_=>0;};match(false){true=>x;false=>y;}!}f(readLine(),readLine())";
    check(linked, "first\nsecond\n", "String", "second", "")?;
    let mixed = "match(true){true=>div(1,1);false=>Int(1);}!";
    assert_eq!(
        compile(mixed)
            .err()
            .ok_or("extracted a union of distinct results")?
            .code,
        "operand_type"
    );
    let ambiguous = "function f(x,y)=>match(true){true=>x;false=>y;}!;f(readLine(),readLine())";
    check(ambiguous, "first\nsecond", "String", "first", "")?;
    ambiguous_without_call(ambiguous)?;
    Ok(())
}

#[test]
fn projected_remainder_constrains_extraction_in_both_guard_orders() -> TestResult {
    for (guard, side) in [("(v%1)! == y", 0), ("y == (v%1)!", 1)] {
        let decl = format!(
            "function f(x,y)=>match(if(true)x%1 else y%1){{Ok(?v) if {guard} =>1;0.0=>2;_=>0;}};"
        );
        let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
        let f = &tree["functions"][0];
        assert_eq!(f["parameters"][0]["type"], "Number");
        assert_eq!(f["parameters"][1]["type"], "Int");
        let arm = &f["body"]["arms"][0];
        assert_eq!(arm["pattern"]["argument"]["slot"], 2);
        assert_eq!(arm["pattern"]["argument"]["type"], "Int");
        assert_eq!(arm["guard"]["type"], "Boolean");
        let extract = &arm["guard"]["children"][side];
        assert_eq!(extract["type"], "Int");
        let remainder = &extract["children"][0]["children"][0];
        assert_eq!(remainder["type"], "Result<Int, DivisionByZero>");
        assert_eq!(remainder["children"][0]["slot"], 2);
        check(&format!("{decl}f(2,2)"), "", "Number", "2", "")?;
        check(
            &(decl.replace("if(true)", "if(false)") + "f(2,0)"),
            "",
            "Number",
            "1",
            "",
        )?;
        assert_eq!(
            compile(&(decl.replace(guard, "true") + "()"))
                .err()
                .ok_or("specialized a constant guard")?
                .code,
            "ambiguous_parameter"
        );
    }
    Ok(())
}

#[test]
fn projected_remainder_cannot_supply_a_floating_pattern() -> TestResult {
    let decl = "function f(x,y)=>match(if(true)x%1 else y%1){Ok(?v)=>match(if(true)y%1 else v%1){0.0=>1;_=>2;};0.0=>2;_=>0;};";
    let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
    let params = &tree["functions"][0]["parameters"];
    assert_eq!(params[0]["type"], "Int");
    assert_eq!(params[1]["type"], "Number");
    check(&format!("{decl}f(2,2)"), "", "Number", "1", "")?;
    check(
        &(decl.replacen("if(true)", "if(false)", 1) + "f(2,0)"),
        "",
        "Number",
        "2",
        "",
    )
}

#[test]
fn projected_operands_must_agree_in_guards_and_bodies() -> TestResult {
    for equality in ["v==y!", "y! ==v"] {
        for (arms, result, success, failure) in [
            (
                format!("None=>();Ok(?v)=>{equality};Err(?e)=>let a:DivisionByZero=e in ();_=>();"),
                "Boolean | Unit",
                "true",
                "()",
            ),
            (
                format!(
                    "None=>1;Ok(?v) if {equality} =>2;Err(?e)=>let a:DivisionByZero=e in 3;_=>0;"
                ),
                "Number",
                "2",
                "3",
            ),
        ] {
            let decl = format!("function f(x,y)=>match(if(false)x else y){{{arms}}};");
            let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
            let f = &tree["functions"][0];
            assert_eq!(f["parameters"][0]["type"], "Option<String>");
            assert_eq!(f["parameters"][1]["type"], "Result<Int, DivisionByZero>");
            assert_eq!(f["result"], result);
            for (divisor, value) in [(1, success), (0, failure)] {
                check(
                    &format!("{decl}f(readLine(),div(2,{divisor}))"),
                    "",
                    result,
                    value,
                    "",
                )?;
            }
            let control = decl.replace(equality, "true") + "f(readLine(),div(2,1))";
            check(&control, "", result, success, "")?;
            ambiguous_without_call(&control)?;
        }
    }
    Ok(())
}

#[test]
fn matching_extractions_constrain_both_source_parameters() -> TestResult {
    for (arm, ty, equal, unequal, eof) in [
        (
            "None=>false;_=>x! == y!;",
            "Boolean",
            "true",
            "false",
            "false",
        ),
        (
            "None=>false;_=>x! != y!;",
            "Boolean",
            "false",
            "true",
            "false",
        ),
        (
            "None=>false;_=>x! < y!;",
            "Boolean",
            "false",
            "true",
            "false",
        ),
        ("Some(_) if x! == y! =>1;_=>0;", "Number", "1", "0", "0"),
        ("Some(_) if y! == x! =>1;_=>0;", "Number", "1", "0", "0"),
    ] {
        let decl = format!("function f(x,y)=>match(if(true)x else y){{{arm}}};");
        let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
        let f = &tree["functions"][0];
        for i in 0..2 {
            assert_eq!(f["parameters"][i]["type"], "Option<String>");
        }
        let arms = &f["body"]["arms"];
        let cmp = if ty == "Boolean" {
            &arms[1]["body"]
        } else {
            &arms[0]["guard"]
        };
        for i in 0..2 {
            assert_eq!(cmp["children"][i]["type"], "String");
        }
        let source = format!("{decl}f(readLine(),readLine())");
        check(&source, "Ada\nAda\n", ty, equal, "")?;
        check(&source, "Ada\nBen\n", ty, unequal, "")?;
        check(&source, "", ty, eof, "")?;
        let error = run(
            &compile(&source)?,
            &mut &b"Ada\n"[..],
            &mut Vec::new(),
            &mut Vec::new(),
        )
        .err()
        .ok_or("missing extraction failure")?;
        assert_eq!(error.code, "empty_option");
    }
    let control = "function f(x,y)=>match(if(true)x else y){Some(_) if true =>1;_=>0;};f(readLine(),readLine())";
    check(control, "line", "Number", "1", "")?;
    ambiguous_without_call(control)?;
    let distinct = "function f(x,y){
        match(x){Err(?e)=>let a:ConversionError=e in ();Ok(_)=>();};
        match(y){Err(?e)=>let b:DivisionByZero=e in ();Ok(_)=>();};
        x! == y!
    } f(Int(2),div(4,2))";
    check(distinct, "", "Boolean", "true", "")?;
    let ambiguous = "function f(x,y)=>x! == y!;f(Int(2),div(4,2))";
    check(ambiguous, "", "Boolean", "true", "")?;
    ambiguous_without_call(ambiguous)?;
    check("Int(2)! == div(4,2)!", "", "Boolean", "true", "")
}

#[test]
fn recursive_payload_constraints_reach_the_original_result_slots() -> TestResult {
    for (tag, payload, sum, arg, value) in [
        (
            "Ok",
            "Range",
            "Result<Range, ZeroStep>",
            "range(1,2,1)",
            "Ok(Range(1, 2, 1))",
        ),
        (
            "Err",
            "DivisionByZero",
            "Result<Int, DivisionByZero>",
            "div(1,0)",
            "Err(DivisionByZero)",
        ),
    ] {
        for subject in ["f(x,true)", "x"] {
            for requirement in [
                format!("=>let a:{payload}=v in x"),
                format!(" if let a:{payload}=v in true=>x"),
            ] {
                let decl = format!(
                    "function f(x,b:Boolean)=>if(b)x else match({subject}){{{tag}(?v){requirement};_=>x;}};"
                );
                let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
                let f = &tree["functions"][0];
                assert_eq!(f["parameters"][0]["type"], sum);
                assert_eq!(f["result"], sum);
                let binding = &f["body"]["children"][2]["arms"][0]["pattern"]["argument"];
                assert_eq!(binding["slot"], 2);
                assert_eq!(binding["type"], payload);
                check(&format!("{decl}f({arg},false)"), "", sum, value, "")?;
            }
            let control = format!(
                "function f(x,b:Boolean)=>if(b)x else match({subject}){{{tag}(?v)=>x;_=>x;}};f({arg},false)"
            );
            check(&control, "", sum, value, "")?;
            ambiguous_without_call(&control)?;
        }
    }
    for source in [
        "function f(x,b:Boolean)=>if(b)x else match(f(x,true)){Ok(?v)=>let a=v in let r:Range=a in x;_=>x;};()",
        "function g(y)=>y;function f(x)=>match(g(x)){Ok(?v)=>let a:Range=v in x;_=>x;};()",
    ] {
        let tree = serde_json::to_value(compile(source)?)?;
        assert_eq!(
            tree["functions"][0]["parameters"][0]["type"],
            "Result<Range, ZeroStep>"
        );
    }
    Ok(())
}

#[test]
fn recursive_subjects_forward_slots_before_extraction_or_binding() -> TestResult {
    for (body, ty, arg, value) in [
        (
            "match(f(x,true)){?v=>let a:Range=v in x;}",
            "Range",
            "range(1,2)",
            "Range(1, 2, 1)",
        ),
        (
            r#"match(f(x,true)!) {""=>x;_=>x;}"#,
            "Option<String>",
            "readLine()",
            r#"Some("Ada")"#,
        ),
    ] {
        let decl = format!("function f(x,b:Boolean)=>if(b)x else {body};");
        let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
        assert_eq!(tree["functions"][0]["parameters"][0]["type"], ty);
        check(&format!("{decl}f({arg},false)"), "Ada\n", ty, value, "")?;
    }
    Ok(())
}

#[test]
fn returned_recursive_payload_keeps_its_supplier() -> TestResult {
    for arm in ["0=>x;", "0 if true=>x;", ""] {
        let decl = format!(
            "function f(x,n:Number)=>let mut z=if(true)div(1,1) else range(0,1,1) in \
             {{z:=x;if(n==0)x else match(f(x,n-1)){{Ok(?v)=>v;{arm}_=>x;}}}};"
        );
        let unused = compile(&format!("{decl}()"));
        if arm.is_empty() {
            assert_eq!(
                unused.err().ok_or("specialized an ambiguous union")?.code,
                "ambiguous_parameter"
            );
            continue;
        }
        let tree = serde_json::to_value(unused?)?;
        let result = "Int | Result<Int, DivisionByZero>";
        assert_eq!(
            tree["functions"][0]["parameters"][0]["type"],
            "Result<Int, DivisionByZero>"
        );
        assert_eq!(tree["functions"][0]["result"], result);
        for (n, value) in [(1, "0"), (2, "Ok(0)")] {
            check(&format!("{decl}f(div(0,1),{n})"), "", result, value, "")?;
        }
    }
    Ok(())
}

#[test]
fn mutual_result_extraction_reaches_the_returning_function() -> TestResult {
    let f = r#"function f(x,b:Boolean)=>if(b)x else match(g()){""=>x;_=>x;};"#;
    let g = "function g()=>f(readLine(),true)!;";
    for decl in [format!("{f}{g}"), format!("{g}{f}")] {
        compile(&format!("{decl}()"))?;
        check(
            &format!("{decl}f(readLine(),false)"),
            "Ada\n\n",
            "Option<String>",
            r#"Some("Ada")"#,
            "",
        )?;
    }
    let independent = format!("{f}function g()=>readLine()!;()");
    assert_eq!(
        compile(&independent)
            .err()
            .ok_or("specialized an independent result")?
            .code,
        "ambiguous_parameter"
    );
    Ok(())
}

#[test]
fn mutual_remainder_keeps_the_returning_functions_operand() -> TestResult {
    let g = "function g()=>f(1,true)%1;";
    for (pattern, operand, result) in [
        ("Ok(_)", "Int", "Result<Int, DivisionByZero>"),
        ("Err(_)", "Int", "Result<Int, DivisionByZero>"),
        ("0.0", "Number", "Number"),
    ] {
        let f = format!("function f(x,b:Boolean)=>if(b)x else match(g()){{{pattern}=>x;_=>x;}};");
        for (decl, index) in [(format!("{f}{g}"), 0), (format!("{g}{f}"), 1)] {
            let tree = serde_json::to_value(compile(&format!("{decl}()"))?)?;
            let functions = &tree["functions"];
            assert_eq!(functions[index]["parameters"][0]["type"], operand);
            assert_eq!(functions[index]["result"], operand);
            assert_eq!(functions[1 - index]["result"], result);
            check(&format!("{decl}f(3,false)"), "", operand, "3", "")?;
        }
    }
    for source in [
        format!("function f(x,b:Boolean)=>if(b)x else match(g()){{_=>x;}};{g}f(3,false)"),
        "function f(x,b:Boolean)=>if(b)x else match(g()){Ok(_)=>x;_=>x;};function g()=>div(1,1);f(3,false)".to_owned(),
    ] {
        assert_eq!(compile(&source).err().ok_or("specialized from the call")?.code, "ambiguous_parameter");
    }
    Ok(())
}

#[test]
fn mutual_remainder_can_forward_a_payload_through_another_helper() -> TestResult {
    for helper in ["g()!", "match(g()){Ok(?v)=>v;_=>();}"] {
        let decl = format!(
            "function f(x,b:Boolean)=>if(b)x else match(h()){{0=>x;_=>x;}};\
             function h()=>{helper};function g()=>f(1,true)%1;"
        );
        compile(&format!("{decl}()"))?;
        check(&format!("{decl}f(3,false)"), "", "Int", "3", "")?;
    }
    Ok(())
}

fn ambiguous_without_call(source: &str) -> TestResult {
    let (head, _) = source.rsplit_once(";f(").ok_or("missing entry call")?;
    let d = compile(&format!("{head};()"))
        .err()
        .ok_or_else(|| format!("unique without call: {head}"))?;
    assert_eq!(d.code, "ambiguous_parameter", "{source}");
    Ok(())
}

#[test]
fn integer_pattern_uses_number_only_when_the_subject_contains_it() -> TestResult {
    // Adjacent integers above 2^53 round to the same binary64 value.
    // They remain distinct with Int. Both patterns must be useful.
    let decl = "function f(x)=>match(x){9007199254740992=>0;9007199254740993=>1;_=>2;};";
    check(&format!("{decl}f(9007199254740993)"), "", "Number", "1", "")?;
    let mixed = decl.replace("match(x)", "match(if(true)x else Int(0)!)");
    let d = compile(&format!("{mixed}()"))
        .err()
        .ok_or("chose an unrelated type")?;
    assert_eq!(d.code, "ambiguous_parameter");
    assert!(!d.message.contains("Number"));
    assert!(d.message.contains("Int, String"));
    check(
        &format!("{mixed}f(9007199254740993)"),
        "",
        "Number",
        "1",
        "",
    )?;
    Ok(())
}
