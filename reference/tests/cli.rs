use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::Seek,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn invoke(mode: &str, source: Option<&[u8]>, input: &[u8]) -> TestResult<Output> {
    invoke_with(
        &mut Command::new(env!("CARGO_BIN_EXE_hulk")),
        mode,
        source,
        input,
    )
}

fn invoke_with(
    command: &mut Command,
    mode: &str,
    source: Option<&[u8]>,
    input: &[u8],
) -> TestResult<Output> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "hulk-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir)?;
    if let Some(bytes) = source {
        fs::write(dir.join("case.hulk"), bytes)?;
    }
    fs::write(dir.join("input"), input)?;
    let mut stream = File::open(dir.join("input"))?;
    let result = command
        .current_dir(&dir)
        .args([mode, "case.hulk"])
        .stdin(stream.try_clone()?)
        .output()?;
    if mode == "compile" || result.stderr.windows(6).any(|s| s == b"check[") {
        assert_eq!(stream.stream_position()?, 0);
    }
    fs::remove_dir_all(dir)?;
    Ok(result)
}

fn report(source: Option<&[u8]>, status: i32) -> TestResult<Value> {
    let output = invoke("compile", source, b"untouched\n")?;
    assert_eq!(output.status.code(), Some(status));
    assert!(output.stderr.is_empty());
    let doc: Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(doc["ok"], status == 0);
    assert_eq!(doc["file"], "case.hulk");
    Ok(doc)
}

#[test]
fn verified_tree_without_execution() -> TestResult {
    let source = "{print(\"é\\n\");\n debug(readLine()! @@ // gap\n (2 + 3)); true}";
    let doc = report(Some(source.as_bytes()), 0)?;
    assert!(doc.get("diagnostics").is_none());
    assert_eq!(doc["program"]["source"], source);
    let root = &doc["program"]["root"];
    fn check_positions(node: &Value, source: &str) -> TestResult {
        assert!(node["type"].is_string() && node["kind"].is_string());
        for key in ["span", "site"] {
            let range = &node[key];
            for endpoint in ["start", "end"] {
                let p = &range[endpoint];
                let prefix = &source[..p["offset"].as_u64().ok_or("missing offset")? as usize];
                assert_eq!(p["line"], prefix.matches('\n').count() + 1);
                assert_eq!(
                    p["column"],
                    prefix
                        .rsplit('\n')
                        .next()
                        .ok_or("missing column")?
                        .chars()
                        .count()
                        + 1
                );
            }
        }
        for child in node["children"].as_array().ok_or("missing children")? {
            check_positions(child, source)?;
        }
        Ok(())
    }
    check_positions(root, source)?;
    assert_eq!(root["type"], "Boolean");
    assert_eq!(root["kind"], "block");
    let list = &root["children"];
    assert_eq!(list[0]["builtin"]["name"], "print");
    assert_eq!(list[0]["type"], "Unit");
    assert_eq!(list[0]["children"][0]["value"], "é\n");
    assert_eq!(
        list[1]["builtin"],
        json!({"name":"debug","expression":"readLine()! @@ (2 + 3)"})
    );
    let concat = &list[1]["children"][0];
    assert_eq!(concat["kind"], "concat_space");
    let extract = &concat["children"][0];
    assert_eq!(extract["kind"], "extract");
    assert_eq!(extract["type"], "String");
    assert_eq!(extract["children"][0]["builtin"]["name"], "readLine");
    assert_eq!(extract["children"][0]["type"], "Option<String>");
    let sum = &concat["children"][1]["children"][0];
    assert_eq!(sum["kind"], "add");
    assert_eq!(sum["children"][0]["value"], 2.0);
    assert_eq!(list[2]["value"], true);
    assert_eq!(
        report(Some(b"1e500"), 0)?["program"]["root"]["value"],
        "Infinity"
    );
    Ok(())
}

#[test]
fn rejected_without_tree() -> TestResult {
    for (source, phase, code, line, column) in [
        (None, "file", "read_file", 1, 1),
        (Some(&[0xff][..]), "file", "read_file", 1, 1),
        (
            Some("\"é\" @ $".as_bytes()),
            "lex",
            "unexpected_character",
            1,
            7,
        ),
        (Some(b"1 +\n)"), "parse", "expected_expression", 2, 1),
        (Some(b"print(1) / 2"), "check", "operand_type", 1, 10),
        (Some(b"foo()"), "check", "unknown_function", 1, 1),
    ] {
        let doc = report(source, 1)?;
        assert!(doc.get("program").is_none());
        let d = &doc["diagnostics"][0];
        assert_eq!(d["phase"], phase);
        if code != "operand_type" {
            assert!(d.get("expected").is_none() && d.get("actual").is_none());
        }
        assert_eq!(d["code"], code);
        assert!(!d["message"].as_str().ok_or("missing message")?.is_empty());
        assert_eq!(d["span"]["start"]["line"], line);
        assert_eq!(d["span"]["start"]["column"], column);
    }
    Ok(())
}

#[test]
fn run_streams_and_status() -> TestResult {
    for (src, input, out, err) in [
        ("(80+90)/2", "", "", ""),
        (
            "print(debug(readLine()!))",
            "Ada\r\n",
            "Ada\n",
            "readLine()! = \"Ada\"\n",
        ),
        ("print(readLine()!)", "\n", "\n", ""),
        ("print(readLine()!)", "last", "last\n", ""),
    ] {
        let r = invoke("run", Some(src.as_bytes()), input.as_bytes())?;
        assert_eq!(r.status.code(), Some(0));
        assert_eq!(r.stdout, out.as_bytes());
        assert_eq!(r.stderr, err.as_bytes());
    }
    let r = invoke("run", Some(b"{print(readLine()!); print(1)/2}"), b"unread")?;
    assert_eq!(r.status.code(), Some(1));
    assert!(r.stdout.is_empty());
    assert!(String::from_utf8(r.stderr)?.contains("check[operand_type]"));
    let r = invoke("run", Some(b"{print(1);\n debug(readLine()!)}"), b"")?;
    assert_eq!(r.status.code(), Some(1));
    assert_eq!(r.stdout, b"1\n");
    assert_eq!(
        String::from_utf8(r.stderr)?,
        "case.hulk:2:18: runtime[empty_option]: readLine()! cannot extract a value from None\n"
    );
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn compile_checks_buffered_and_large_writes() -> TestResult {
    // The short document fits in stdout's line buffer until flush.
    for source in ["1".to_owned(), " ".repeat(8192) + "1"] {
        let output = invoke_with(
            Command::new(env!("CARGO_BIN_EXE_hulk"))
                .stdout(File::options().write(true).open("/dev/full")?),
            "compile",
            Some(source.as_bytes()),
            b"",
        )?;
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stderr.is_empty());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn failed_stderr_preserves_exit_status() -> TestResult {
    for (mode, source, status) in [
        ("run", "debug(1)", 1),
        ("run", "1!", 1),
        ("unknown", "1", 2),
    ] {
        let output = invoke_with(
            Command::new(env!("CARGO_BIN_EXE_hulk"))
                .stderr(File::options().write(true).open("/dev/full")?),
            mode,
            Some(source.as_bytes()),
            b"",
        )?;
        assert_eq!(output.status.code(), Some(status));
    }
    Ok(())
}

#[test]
fn option_equality_compares_constructors_and_payloads() -> TestResult {
    for (input, equal) in [
        ("same\nsame\n", true),
        ("left\nright\n", false),
        ("\n\n", true),
        ("\n", false),
        ("", true),
    ] {
        for (op, expected) in [("==", equal), ("!=", !equal)] {
            let source = format!("print(readLine() {op} readLine())");
            let r = invoke("run", Some(source.as_bytes()), input.as_bytes())?;
            assert_eq!(
                r.status.code(),
                Some(0),
                "{source}: {}",
                String::from_utf8_lossy(&r.stderr)
            );
            assert_eq!(r.stdout, format!("{expected}\n").as_bytes());
            assert!(r.stderr.is_empty());
        }
    }
    Ok(())
}

#[test]
fn operand_diagnostics_describe_types_and_spans() -> TestResult {
    let doc = report(Some(b"print(1) / 2"), 1)?;
    let d = &doc["diagnostics"][0];
    assert_eq!(d["expected"], json!({"types":["Number"],"same_type":true}));
    assert_eq!(d["actual"][0]["type"], "Unit");
    assert_eq!(d["actual"][1]["type"], "Number");
    assert_eq!(d["actual"][0]["span"]["start"]["offset"], 0);
    assert_eq!(d["actual"][0]["span"]["end"]["offset"], 8);
    assert_eq!(d["actual"][1]["span"]["start"]["offset"], 11);
    assert_eq!(d["actual"][1]["span"]["end"]["offset"], 12);
    for op in ["<", ">", "<=", ">="] {
        let source = format!("readLine() {op} readLine()");
        let doc = report(Some(source.as_bytes()), 1)?;
        let d = &doc["diagnostics"][0];
        assert_eq!(d["code"], "operand_type");
        assert_eq!(
            d["expected"],
            json!({"types":["Number","Int","String"], "same_type":true})
        );
        assert_eq!(d["actual"][0]["type"], "Option<String>");
        assert!(
            d["message"]
                .as_str()
                .ok_or("missing message")?
                .contains("found Option<String>, Option<String>")
        );
    }
    for source in [
        "print(readLine())",
        "debug(readLine())",
        "readLine() @ 1",
        "readLine() == 1",
    ] {
        let doc = report(Some(source.as_bytes()), 1)?;
        let d = &doc["diagnostics"][0];
        assert_eq!(d["actual"][0]["type"], "Option<String>");
        assert!(
            d["message"]
                .as_str()
                .ok_or("missing message")?
                .contains("found Option<String>")
        );
    }
    let doc = report(Some(b"1!"), 1)?;
    assert_eq!(
        doc["diagnostics"][0]["expected"]["types"],
        json!([
            "Option<String>",
            "Result<Int, ConversionError>",
            "Result<Int, DivisionByZero>",
            "Result<Range, ZeroStep>"
        ])
    );
    Ok(())
}

#[test]
fn read_one_complete_document_at_height_limit() -> TestResult {
    use serde::Deserialize;
    for height in [62, 63, 96, 97] {
        let source = "-".repeat(height - 1) + "1";
        let output = invoke("compile", Some(source.as_bytes()), b"")?;
        assert!(output.stderr.is_empty());
        // Only disable the guard for this locally generated, bounded tree.
        let mut reader = serde_json::Deserializer::from_slice(&output.stdout);
        reader.disable_recursion_limit();
        let doc = Value::deserialize(&mut reader)?;
        reader.end()?;
        if height == 97 {
            assert_eq!(output.status.code(), Some(1));
            assert_eq!(doc["diagnostics"][0]["code"], "nesting_limit");
            assert!(doc.get("program").is_none());
            continue;
        }
        assert_eq!(output.status.code(), Some(0));
        let mut node = &doc["program"]["root"];
        for _ in 1..height {
            assert_eq!(node["kind"], "negate");
            node = &node["children"][0];
        }
        assert_eq!(node["value"], 1.0);
    }
    Ok(())
}

#[test]
fn exact_loop_tree_and_cli_effects() -> TestResult {
    let source = "let n: Int = 9007199254740993 in for (k in range(0, 2)) debug(k + n)";
    let doc = report(Some(source.as_bytes()), 0)?;
    let children = &doc["program"]["root"]["children"];
    let lit = &children[0]["children"][0];
    assert_eq!(lit["kind"], "int");
    assert_eq!(lit["value"], "9007199254740993");
    let node = &children[1];
    assert_eq!(node["kind"], "for");
    assert_eq!(node["binding"]["start"]["offset"], 38);
    assert_eq!(node["slot"], 1);
    assert_eq!(node["name"], "k");
    assert_eq!(node["type"], "Int | Unit");
    assert_eq!(node["children"][0]["type"], "Range");
    let add = &node["children"][1]["children"][0];
    assert_eq!(add["type"], "Int");
    assert_eq!(add["children"][0]["mutable"], false);
    assert_eq!(add["children"][0]["slot"], 1);
    assert_eq!(add["children"][1]["slot"], 0);
    let output = invoke("run", Some(source.as_bytes()), b"")?;
    assert!(output.status.success() && output.stdout.is_empty());
    assert_eq!(
        output.stderr,
        b"k + n = 9007199254740993\nk + n = 9007199254740994\n"
    );
    let output = invoke(
        "run",
        Some(b"{print(readLine()!); for (k in range(0,0)) k := 1}"),
        b"unread\n",
    )?;
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr)?.contains("check[read_only]"));
    let output = invoke("run", Some(b"{print(1); while (true) div(1,0)!}"), b"")?;
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"1\n");
    assert!(String::from_utf8(output.stderr)?.contains("runtime[failed_result]"));
    Ok(())
}

#[test]
fn function_documents_and_failures() -> TestResult {
    let source = "function más(x, y: Int): Int => x + y;\nmás(9007199254740993, 1)";
    let doc = report(Some(source.as_bytes()), 0)?;
    let f = &doc["program"]["functions"][0];
    assert_eq!(f["span"]["start"]["offset"], 0);
    assert_eq!(
        f["span"]["end"]["offset"],
        source.find('\n').ok_or("newline")?
    );
    assert_eq!(f["site"]["start"]["column"], 10);
    assert_eq!(f["site"]["end"]["column"], 13);
    assert_eq!(f["site"]["end"]["offset"], 13);
    assert_eq!(f["parameters"][0]["type"], "Int");
    assert_eq!(f["parameters"][1]["slot"], 1);
    assert_eq!(f["body"]["children"][1]["mutable"], false);
    let call = &doc["program"]["root"];
    assert_eq!(call["name"], "más");
    assert_eq!(call["children"][0]["value"], "9007199254740993");
    assert_eq!(call["children"][1]["value"], "1");

    let invalid = b"function f(a: String, b: Int) => a; f(readLine()!, 1.5)";
    let bad = report(Some(invalid), 1)?;
    let diagnostic = &bad["diagnostics"][0];
    assert_eq!(diagnostic["code"], "operand_type");
    assert_eq!(diagnostic["expected"]["types"], json!(["Int"]));
    assert_eq!(diagnostic["actual"][0]["type"], "Number");
    let output = invoke("run", Some(invalid), b"unread\n")?;
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());

    let source = b"function line() => readLine()!;\n{print(line());print(line());print(3)}";
    let output = invoke("run", Some(source), b"first\n")?;
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"first\n");
    assert!(String::from_utf8(output.stderr)?.contains("1:30: runtime[empty_option]"));
    Ok(())
}

#[test]
fn independent_requirements_do_not_hide_an_inconsistent_triangle() -> TestResult {
    for (parameters, shared, patterns, count) in [
        ("z", "z!", "", 10),
        ("z,w", "z else if(true)w", "None=>1;()=>2;", 8),
    ] {
        let pair = |u: &str, v: &str| {
            format!(
                "match(if(true){shared} else if(true){u}%1 else {v}%1){{{patterns}Ok(_)=>1;0.0=>2;_=>0;}}"
            )
        };
        let mut params = format!("{parameters},a,b,c");
        let mut pairs = Vec::new();
        for i in 0..count {
            params.push_str(&format!(",x{i},y{i}"));
            pairs.push(pair(&format!("x{i}"), &format!("y{i}")));
        }
        let pairs = pairs.join(";");
        let triangle = [pair("a", "b"), pair("b", "c"), pair("c", "a")].join(";");
        for body in [
            format!("{pairs};{triangle};{pairs}"),
            format!("{pairs};{pairs};{triangle}"),
        ] {
            let source = format!("function f({params}){{{body}}}()");
            let doc = report(Some(source.as_bytes()), 1)?;
            // Each edge needs opposite remainder overloads. An odd cycle
            // cannot satisfy that constraint, even with independent pairs.
            assert_eq!(doc["diagnostics"][0]["code"], "operand_type");
            assert!(doc.get("program").is_none());
        }
    }
    Ok(())
}

#[test]
fn one_signature_for_all_calls_and_all_aliases() -> TestResult {
    let decl = "function next(x)=>x+1;";
    for (entry, expected) in [
        ("next(5.0)", "Number"),
        ("let n=5,r:Int=next(n) in r", "Int"),
        ("let n=9007199254740993,r:Int=next(n) in r", "Int"),
    ] {
        let doc = report(Some(format!("{decl}{entry}").as_bytes()), 0)?;
        let f = &doc["program"]["functions"][0];
        assert_eq!(f["parameters"][0]["type"], expected);
        assert_eq!(f["result"], expected);
        assert_eq!(f["body"]["children"][1]["type"], expected);
        assert_eq!(doc["program"]["root"]["type"], expected);
    }
    let conflict =
        "function unused(y)=>y;\nfunction next(x)=>x+1;\n{next(5.0);\nlet r:Int=next(5) in r}";
    let doc = report(Some(conflict.as_bytes()), 1)?;
    let d = &doc["diagnostics"][0];
    assert_eq!(d["code"], "operand_type");
    assert_eq!(d["span"]["start"]["line"], 4);
    let message = d["message"].as_str().ok_or("missing message")?;
    for site in ["next declared at 2:10", "call at 3:2", "call at 4:11"] {
        assert!(message.contains(site), "{message}");
    }
    for entry in ["next(5)", "()"] {
        let doc = report(Some(format!("{decl}{entry}").as_bytes()), 1)?;
        let d = &doc["diagnostics"][0];
        assert_eq!(d["code"], "ambiguous_parameter");
        assert_eq!(d["span"]["start"]["column"], 15);
        assert!(
            d["message"]
                .as_str()
                .is_some_and(|s| s.ends_with("Number, Int"))
        );
    }
    Ok(())
}

#[test]
fn equivalence_preserves_choices_and_dense_graphs_hit_the_limit() -> TestResult {
    // Every pair needs at least one Option. Choosing Option for all
    // other parameters permits every concrete type for the first.
    for n in [5, 18] {
        let names: Vec<_> = (0..n).map(|i| format!("x{i}")).collect();
        let mut edges = Vec::new();
        for (i, x) in names.iter().enumerate() {
            for y in &names[..i] {
                edges.push(format!("match(if(true){x} else {y}){{None=>1;_=>0;}}"));
            }
        }
        let source = format!("function f({}){{{}}}()", names.join(","), edges.join(";"));
        let doc = report(Some(source.as_bytes()), 1)?;
        let d = &doc["diagnostics"][0];
        if n == 5 {
            assert_eq!(d["code"], "ambiguous_parameter");
            assert_eq!(
                d["message"],
                "annotate x0: supported types are Number, Int, String, Boolean, Unit, Option<String>, Range, Result<Int, ConversionError>, Result<Int, DivisionByZero>, Result<Range, ZeroStep>, ConversionError, DivisionByZero, ZeroStep"
            );
        } else {
            assert_eq!(d["code"], "inference_limit");
        }
        let annotated = source.replacen(
            &names.join(","),
            &names
                .iter()
                .map(|x| format!("{x}:Option<String>"))
                .collect::<Vec<_>>()
                .join(","),
            1,
        );
        report(Some(annotated.as_bytes()), 0)?;
    }
    Ok(())
}

#[test]
fn failures_preserve_independent_types_and_operator_sites() -> TestResult {
    for (s, site, types) in [
        ("function f()=>1;f()+false", "+", &["Number", "Boolean"][..]),
        ("true +range(1,2)", "+", &["Boolean", "Range"]),
        (
            "let x:Int=1 in print(readLine())",
            "print",
            &["Option<String>"],
        ),
        (
            "{match(1%2){Ok(_)=>1;_=>0;};true+1}",
            "+",
            &["Boolean", "Number"],
        ),
        ("{(1%2)!;true+1}", "+", &["Boolean", "Number"]),
        ("function f()=>1+2;f()+false", "+", &["Number", "Boolean"]),
    ] {
        let d = &report(Some(s.as_bytes()), 1)?["diagnostics"][0];
        let offset = s.rfind(site).ok_or("missing site")?;
        assert_eq!(d["code"], "operand_type", "{s}");
        assert_eq!(d["span"]["start"]["offset"], offset, "{s}");
        assert_eq!(d["span"]["end"]["offset"], offset + site.len(), "{s}");
        let actual = d["actual"].as_array().ok_or("no operand evidence")?;
        assert_eq!(actual.len(), types.len());
        for (a, t) in actual.iter().zip(types) {
            assert_eq!(a["type"], *t, "{s}");
        }
    }
    Ok(())
}

#[test]
fn an_annotated_argument_identifies_the_bad_call() -> TestResult {
    for (params, body, bad, good) in [
        ("x,y:Int", "x", "f(true,false)", "f(true,2)"),
        ("y:Int,x", "x", "f(false,true)", "f(2,true)"),
        ("x,y:Int", "x", "f(1,false)", "f(1,2)"),
        ("x,y:Int", "x+y", "f(1,false)", "f(1,2)"),
    ] {
        for entry in [
            bad.into(),
            format!("{{{bad};{good}}}"),
            format!("{{{good};{bad}}}"),
        ] {
            let s = format!("function f({params})=>{body};{entry}");
            let d = &report(Some(s.as_bytes()), 1)?["diagnostics"][0];
            let call = s.find(bad).ok_or("missing call")?;
            let arg = s.find("false").ok_or("missing argument")?;
            assert_eq!(d["code"], "operand_type");
            assert_eq!(d["span"]["start"]["offset"], call);
            assert_eq!(d["span"]["end"]["offset"], call + 1);
            assert_eq!(d["expected"]["types"], json!(["Int"]));
            assert_eq!(d["actual"].as_array().map(Vec::len), Some(1));
            let a = &d["actual"][0];
            assert_eq!(a["type"], "Boolean");
            assert_eq!(a["span"]["start"]["offset"], arg);
            assert_eq!(a["span"]["end"]["offset"], arg + 5);
        }
    }
    Ok(())
}

#[test]
fn compound_arguments_are_checked_at_their_own_call() -> TestResult {
    for (expr, ty) in [
        ("-2.0", "Number"),
        ("2.0+1.0", "Number"),
        ("readLine()!", "String"),
        ("1.0%2.0", "Number"),
        ("(1.0+2.0)*2", "Number"),
    ] {
        for body in ["x+y", "x"] {
            for (params, bad, good) in [
                ("x,y:Int", format!("f(1,{expr})"), "f(1,2)"),
                ("y:Int,x", format!("f({expr},1)"), "f(2,1)"),
            ] {
                for entry in [format!("{{{bad};{good}}}"), format!("{{{good};{bad}}}")] {
                    let s = format!("function f({params})=>{body};{entry}");
                    let d = &report(Some(s.as_bytes()), 1)?["diagnostics"][0];
                    let call = s.find(&bad).ok_or("missing call")?;
                    let arg = s.find(expr).ok_or("missing argument")?;
                    assert_eq!(d["code"], "operand_type", "{s}");
                    assert_eq!(d["span"]["start"]["offset"], call, "{s}");
                    assert_eq!(d["span"]["end"]["offset"], call + 1);
                    assert_eq!(d["expected"]["types"], json!(["Int"]), "{s}");
                    assert_eq!(d["actual"].as_array().map(Vec::len), Some(1));
                    let a = &d["actual"][0];
                    assert_eq!(a["type"], ty);
                    assert_eq!(a["span"]["start"]["offset"], arg);
                    assert_eq!(a["span"]["end"]["offset"], arg + expr.len());
                }
            }
        }
    }
    Ok(())
}

fn bad_argument(source: &str, call: &str, arg: &str, expected: &str, actual: &str) -> TestResult {
    let d = &report(Some(source.as_bytes()), 1)?["diagnostics"][0];
    let site = source.find(call).ok_or("no failing call")?;
    let start = site + call.find(arg).ok_or("no argument")?;
    assert_eq!(d["phase"], "check");
    assert_eq!(d["code"], "operand_type", "{source}");
    assert_eq!(d["span"]["start"]["offset"], site, "{source}");
    assert_eq!(d["span"]["end"]["offset"], site + 1);
    assert_eq!(
        d["expected"],
        json!({"types":[expected],"same_type":false}),
        "{source}"
    );
    assert_eq!(d["actual"].as_array().map(Vec::len), Some(1));
    let a = &d["actual"][0];
    assert_eq!(a["type"], actual, "{source}");
    assert_eq!(a["span"]["start"]["offset"], start);
    assert_eq!(a["span"]["end"]["offset"], start + arg.len());
    Ok(())
}

#[test]
fn irrelevant_subject_alternatives_do_not_hide_a_concrete_payload() -> TestResult {
    for other in ["1", "1.0", "1%2"] {
        for subject in [
            format!("if(true)readLine() else {other}"),
            format!("if(true){other} else readLine()"),
        ] {
            for (params, bad, good) in [
                ("x,y:Int", "f(1,s)", "f(1,2)"),
                ("y:Int,x", "f(s,1)", "f(2,1)"),
            ] {
                let src = format!(
                    "function f({params})=>x+y;match({subject}){{Some(?s)=>{bad};_=>{good};}}"
                );
                bad_argument(&src, bad, "s", "Int", "String")?;
                report(Some(src.replace(bad, good).as_bytes()), 0)?;
            }
        }
    }
    Ok(())
}

#[test]
fn match_suppliers_constrain_arguments_before_call_expectations() -> TestResult {
    for (expected, other, actual, valid) in [
        ("Number", "0.0", "Number | Int", "1.0"),
        ("Int", "false", "Int | Boolean", "1"),
    ] {
        for subject in ["1%2", "div(1,2)"] {
            let arg = format!("match({subject}){{Ok(?i)=>i;_=>{other};}}");
            let standalone = report(Some(arg.as_bytes()), 0)?;
            assert_eq!(standalone["program"]["root"]["type"], actual);
            for (params, body, bad, good) in [
                (
                    format!("y:{expected}"),
                    "y",
                    format!("f({arg})"),
                    format!("f({valid})"),
                ),
                (
                    format!("x,y:{expected}"),
                    "x",
                    format!("f(1,{arg})"),
                    format!("f(1,{valid})"),
                ),
                (
                    format!("y:{expected},x"),
                    "x",
                    format!("f({arg},true)"),
                    format!("f({valid},true)"),
                ),
            ] {
                for entry in [
                    bad.clone(),
                    format!("{{{bad};{good}}}"),
                    format!("{{{good};{bad}}}"),
                ] {
                    let src = format!("function f({params})=>{body};{entry}");
                    bad_argument(&src, &bad, &arg, expected, actual)?;
                }
            }
        }
    }
    Ok(())
}

#[test]
fn joint_suppliers_preserve_only_guaranteed_payload_types() -> TestResult {
    // At least one remainder must be checked. Either way Ok carries Int.
    let arg = "match(if(true)1%2 else 3%4){Ok(?i)=>i;_=>0.0;}";
    let call = format!("f({arg})");
    bad_argument(
        &format!("function f(y:Number)=>y;{call}"),
        &call,
        arg,
        "Number",
        "Number | Int",
    )?;

    // A checked range can supply Ok by itself. The Int payload from
    // remainder is optional and the Range requirement rules it out.
    let s =
        "function f(y:Range)=>y;match(if(true)1%2 else range(0,1,1)){Ok(?i)=>f(i);_=>range(0,1);}";
    let doc = report(Some(s.as_bytes()), 0)?;
    assert_eq!(doc["program"]["root"]["type"], "Range");
    assert_eq!(
        doc["program"]["root"]["arms"][0]["pattern"]["argument"]["type"],
        "Range"
    );
    Ok(())
}
