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
fn signatures_are_independent_of_callers() -> TestResult {
    for (source, code) in [
        ("let n:Int = 3 in (if(true) n else 1) + 1", "operand_type"),
        ("function f(x) => x+1; f(1.0)", "ambiguous_parameter"),
        (
            "function f(x) => let y=x in y/2; f(1)",
            "ambiguous_parameter",
        ),
        (
            "function f(x) => x; function g(): Int => f(1); g()",
            "ambiguous_parameter",
        ),
        ("function f(x: Int) => x; let n=1 in f(n)", "operand_type"),
        ("function f() => 1; let x:Int=f() in x", "operand_type"),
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
