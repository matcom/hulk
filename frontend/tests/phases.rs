use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Case(PathBuf);
impl Case {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        Self(std::env::temp_dir().join(format!(
            "hulk-phase-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )))
    }
    fn reject(&self, doc: &Value) -> Result {
        self.reject_at(doc, "execute")
    }
    fn reject_at(&self, doc: &Value, phase: &str) -> Result {
        let data = doc.to_string();
        fs::write(&self.0, &data)?;
        let out = Command::new(env!("CARGO_BIN_EXE_hulk"))
            .arg("resume")
            .arg(&self.0)
            .args(["--until", phase])
            .output()?;
        assert_eq!(out.status.code(), Some(1));
        assert!(
            out.stdout.is_empty(),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
        assert!(String::from_utf8_lossy(&out.stderr).contains("document"));
        let mut input = &b"abc\n"[..];
        let mut output = vec![];
        let error =
            hulk_frontend::inspect("saved.json", data, true, phase, &mut input, &mut output);
        assert_eq!(input, b"abc\n");
        assert!(output.is_empty());
        assert!(error.is_err_and(|e| e.contains("document")));
        Ok(())
    }
    fn run(
        &self,
        command: &str,
        data: &str,
        phase: &str,
        stdin: &str,
        status: i32,
    ) -> Result<Value> {
        fs::write(&self.0, data)?;
        let mut child = Command::new(env!("CARGO_BIN_EXE_hulk"))
            .arg(command)
            .arg(&self.0)
            .args(["--until", phase])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut pipe) = child.stdin.take()
            && phase == "execute"
        {
            pipe.write_all(stdin.as_bytes())?;
        }
        let out = child.wait_with_output()?;
        assert_eq!(
            out.status.code(),
            Some(status),
            "{command} {phase}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.stderr.is_empty());
        Ok(serde_json::from_slice(&out.stdout)?)
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
const PHASES: [&str; 8] = [
    "lexer",
    "parser",
    "resolve",
    "typecheck",
    "lower",
    "corecheck",
    "evaluate",
    "execute",
];

#[test]
fn every_boundary_replays_in_a_new_process() -> Result {
    let case = Case::new();
    let source = r#"{print("é");debug(readLine()!);print(80+91)}"#;
    let input = "hi\r\nunused\n";
    let mut previous: Option<String> = None;
    for phase in PHASES {
        let direct = case.run("compile", source, phase, input, 0)?;
        assert_eq!(direct["phase"], phase);
        assert_eq!(direct["diagnostics"], json!([]));
        if let Some(doc) = previous {
            assert_eq!(direct, case.run("resume", &doc, phase, input, 0)?);
        }
        match phase {
            "lexer" => assert_eq!(direct["result"]["tokens"][3]["span"], json!([7, 11])),
            "resolve" => assert_eq!(
                direct["result"]["nodes"][1]["kind"]["Call"]["name"],
                "Prelude.print"
            ),
            "typecheck" => assert_eq!(
                direct["result"]["nodes"][7]["kind"]["operation"]["Arithmetic"],
                "add"
            ),
            "corecheck" => assert_eq!(
                direct["result"]["types"].as_array().ok_or("types")?.len(),
                direct["result"]["core"]["terms"]
                    .as_array()
                    .ok_or("terms")?
                    .len()
            ),
            "execute" => {
                let obs = &direct["result"];
                assert_eq!(obs["stdin"], "hi\r\n");
                assert_eq!(obs["stdout"], "é\n171\n");
                assert_eq!(obs["stderr"], "readLine()! = \"hi\"\n");
            }
            _ => (),
        }
        previous = Some(direct.to_string());
    }
    Ok(())
}

#[test]
fn static_errors_stop_at_the_responsible_phase() -> Result {
    let case = Case::new();
    for (source, phase, site) in [
        (r#""\q""#, "lexer", [1, 2]),
        ("1+", "parser", [2, 2]),
        ("missing(1)", "resolve", [0, 7]),
        (r#"("é"+1)"#, "typecheck", [5, 6]),
        ("print(1)/2", "typecheck", [8, 9]),
    ] {
        let failure = case.run("compile", source, "execute", "", 1)?;
        assert_eq!(failure["phase"], phase);
        assert!(failure["result"].is_null());
        assert_eq!(failure["diagnostics"][0]["span"], json!(site));
        if let Some(i) = PHASES.iter().position(|&s| s == phase)
            && i > 0
        {
            let earlier = case.run("compile", source, PHASES[i - 1], "", 0)?;
            assert_eq!(
                failure,
                case.run("resume", &earlier.to_string(), "execute", "", 1)?
            );
        }
    }
    Ok(())
}

#[test]
fn execution_uses_saved_action_and_preserves_writes_on_failure() -> Result {
    let case = Case::new();
    let src = r#"{print("é");readLine()!}"#;
    let mut doc = case.run("compile", src, "evaluate", "", 0)?;
    let failure = case.run("resume", &doc.to_string(), "execute", "", 1)?;
    assert_eq!(failure, case.run("compile", src, "execute", "", 1)?);
    assert_eq!(failure["diagnostics"][0]["span"], json!([23, 24]));
    assert_eq!(failure["result"]["stdout"], "é\n");
    // Changing only the pending message distinguishes restoration from re-evaluation.
    let values = doc["result"]["action"]["values"]
        .as_array_mut()
        .ok_or("values")?;
    let message = values
        .iter_mut()
        .find(|x| x["Text"] == "é")
        .ok_or("message")?;
    message["Text"] = json!("new");
    let resumed = case.run("resume", &doc.to_string(), "execute", "line\n", 0)?;
    assert_eq!(resumed["result"]["stdout"], "new\n");
    Ok(())
}

#[test]
fn numeric_documents_preserve_spelling_types_and_exact_values() -> Result {
    let c = Case::new();
    let spelling = "09.007199254740993E+15";
    let source = format!("let x: Number = ({spelling}) in {{readLine(); x}}");
    let payload = json!({"integer":"9007199254740993"});
    for (phase, path) in [
        ("typecheck", "/result/nodes/0/kind/operation/Number"),
        ("lower", "/result/constants/0/1/Number"),
        ("corecheck", "/result/core/constants/0/1/Number"),
        ("evaluate", "/result/action/values/0/Number"),
    ] {
        let mut saved = c.run("compile", &source, phase, "", 0)?;
        assert_eq!(saved["version"], 8);
        assert_eq!(saved.pointer(path), Some(&payload));
        for bad in [
            json!("4340000000000000"),
            json!(9007199254740993u64),
            json!({"integer":"-0"}),
            json!({"integer":"01"}),
            json!({"integer":"+1"}),
            json!({"integer":"1","binary64":"8000000000000000"}),
            json!({"binary64":"0000000000000000"}),
            json!({"binary64":"3ff0000000000000"}),
            json!({"binary64":"7FF0000000000000"}),
            json!({"binary64":"7ff8000000000001"}),
        ] {
            *saved.pointer_mut(path).ok_or("numeric payload")? = bad;
            c.reject(&saved)?;
        }
    }
    for (phase, path) in [
        ("lexer", "/result/tokens/6/value"),
        ("parser", "/result/nodes/0/kind/Literal"),
        ("resolve", "/result/nodes/0/kind/Literal"),
    ] {
        let mut saved = c.run("compile", &source, phase, "", 0)?;
        let value = saved.pointer_mut(path).ok_or("literal")?;
        assert_eq!(value["digits"], spelling);
        value["digits"] = json!("2");
        c.reject(&saved)?;
    }
    let doc = replay(&source, "a\nextra", "execute", 0)?;
    assert_eq!(doc["result"]["stdin"], "a\n");
    assert_eq!(doc["result"]["source_type"], "Number");
    assert_eq!(doc["result"]["concrete_type"], "Number");
    assert_eq!(doc["result"]["value"]["values"][0]["Number"], payload);
    Ok(())
}

#[test]
fn imported_numerals_require_complete_source_tokens_before_io() -> Result {
    let c = Case::new();
    for (spelling, offset, part) in [
        ("23", 0, "2"),
        ("1.5", 0, "1"),
        ("1e5", 0, "1"),
        ("23", 1, "3"),
    ] {
        let source = format!("{{print({spelling});readLine()}}");
        let start = source.find(spelling).ok_or("missing numeral")? + offset;
        let span = json!([start, start + part.len()]);
        for phase in ["lexer", "parser", "resolve", "typecheck"] {
            let mut doc = c.run("compile", &source, phase, "", 0)?;
            if phase == "lexer" {
                let token = &mut doc["result"]["tokens"][3];
                assert_eq!(token["lexeme"], spelling);
                token["span"] = span.clone();
                token["lexeme"] = json!(part);
                token["value"]["digits"] = json!(part);
            } else {
                let node = &mut doc["result"]["nodes"][0];
                node["site"] = span.clone();
                if phase == "typecheck" {
                    node["kind"]["operation"]["Number"] = json!({"integer":part});
                } else {
                    node["kind"]["Literal"]["digits"] = json!(part);
                }
            }
            c.reject(&doc)?;
        }
    }
    Ok(())
}

#[test]
fn numeric_sites_survive_grouping_and_cannot_disappear() -> Result {
    let c = Case::new();
    let source = "{print((23));readLine()}";
    for phase in ["parser", "resolve"] {
        let mut doc = c.run("compile", source, phase, "", 0)?;
        doc["result"]["nodes"][0]["kind"]["Literal"] = json!(true);
        c.reject(&doc)?;
    }
    let source = "{print(\"é23\"); // 42\n let x9 = (23) in x9 + (1e2)}";
    let doc = replay(source, "", "execute", 0)?;
    assert_eq!(
        doc["result"]["value"]["values"][0]["Number"],
        json!({"integer":"123"})
    );
    Ok(())
}

#[test]
fn imported_infix_operations_match_whole_tokens_before_io() -> Result {
    let c = Case::new();
    for phase in ["parser", "resolve", "typecheck"] {
        for (expr, op, replacement, site) in [
            ("3+2", "*", json!({"Arithmetic":"mul"}), [8, 9]),
            (
                "3>=2",
                ">",
                json!({"Compare":{"operator":">","operand":"Number"}}),
                [8, 9],
            ),
            (
                "3==2",
                "!=",
                json!({"Compare":{"operator":"!=","operand":"Number"}}),
                [8, 10],
            ),
            ("3@@2", "@", json!({"Concat":{"space":false}}), [8, 9]),
        ] {
            let source = format!("{{print({expr});readLine()}}");
            let mut doc = c.run("compile", &source, phase, "", 0)?;
            let node = &mut doc["result"]["nodes"][2];
            node["site"] = json!(site);
            if phase == "typecheck" {
                node["kind"]["operation"] = replacement;
            } else {
                node["kind"]["Binary"] = json!(op);
            }
            c.reject(&doc)?;
        }
    }
    Ok(())
}

#[test]
fn imported_negation_requires_its_own_prefix_token() -> Result {
    let c = Case::new();
    for phase in ["parser", "resolve", "typecheck"] {
        let mut doc = c.run("compile", "{print(0);readLine()}", phase, "", 0)?;
        let nodes = doc["result"]["nodes"].as_array_mut().ok_or("nodes")?;
        let kind = if phase == "typecheck" {
            json!({"ty":"Number","operation":"Neg"})
        } else {
            json!("Neg")
        };
        nodes.insert(
            1,
            json!({"site":[7,7],"span":[7,8],"children":[0],"kind":kind}),
        );
        nodes[2]["children"] = json!([1]);
        nodes[4]["children"] = json!([2, 3]);
        c.reject(&doc)?;

        let mut doc = c.run("compile", "{print(-0);readLine()}", phase, "", 0)?;
        doc["source"]["text"] = json!("{print( 0);readLine()}");
        c.reject(&doc)?;
        let mut doc = c.run("compile", "{print( 0);readLine()}", phase, "", 0)?;
        doc["source"]["text"] = json!("{print(-0);readLine()}");
        c.reject(&doc)?;
    }
    let obs = replay(
        "{print((-(-0)) + 2 * -3);readLine()}",
        "abc\n",
        "execute",
        0,
    )?;
    assert_eq!(obs["result"]["stdout"], "-6\n");
    Ok(())
}

#[test]
fn only_computed_zero_can_be_negative() -> Result {
    let c = Case::new();
    let mut typed = c.run("compile", "0e400", "typecheck", "", 0)?;
    let negative = json!({"binary64":"8000000000000000"});
    typed["result"]["nodes"][0]["kind"]["operation"]["Number"] = negative.clone();
    c.reject(&typed)?;

    // Change just the capture. Re-evaluating the entry would give +Infinity.
    let mut pending = c.run(
        "compile",
        "let x = 0 in {readLine(); 1/x}",
        "evaluate",
        "",
        0,
    )?;
    let capture = &mut pending["result"]["action"]["values"][0]["Number"];
    assert_eq!(*capture, json!({"integer":"0"}));
    *capture = negative;
    let obs = c.run("resume", &pending.to_string(), "execute", "a\n", 0)?;
    assert_eq!(
        obs["result"]["value"]["values"][0]["Number"],
        json!({"binary64":"fff0000000000000"})
    );
    Ok(())
}

#[test]
fn arithmetic_survives_suspension() -> Result {
    for (expr, payload, display) in [
        ("-0e400", json!({"binary64":"8000000000000000"}), "-0"),
        ("0e400", json!({"integer":"0"}), "0"),
        ("1/-0", json!({"binary64":"fff0000000000000"}), "-Infinity"),
        ("1/0", json!({"binary64":"7ff0000000000000"}), "Infinity"),
        ("0/0", json!({"binary64":"7ff8000000000000"}), "NaN"),
        ("5e-324", json!({"binary64":"0000000000000001"}), "5e-324"),
        (
            "1e999",
            json!({"integer":format!("1{}", "0".repeat(999))}),
            "1e999",
        ),
        (
            "-9007199254740993",
            json!({"integer":"-9007199254740993"}),
            "-9007199254740993",
        ),
    ] {
        let source = format!("let x = {expr} in {{readLine(); debug(x)}}");
        let doc = replay(&source, "line\n", "execute", 0)?;
        let obs = &doc["result"];
        assert_eq!(obs["stderr"], format!("x = {display}\n"));
        assert_eq!(obs["value"]["values"][0]["Number"], payload);
    }
    Ok(())
}

#[test]
fn resource_limits_are_tool_errors_before_and_after_a_write() -> Result {
    let c = Case::new();
    for (source, output) in [
        ("1e400000", ""),
        ("2^1048576", ""),
        ("{print(1);2^1048576}", "1\n"),
    ] {
        fs::write(&c.0, source)?;
        for args in [vec!["run"], vec!["compile", "--until", "execute"]] {
            let out = Command::new(env!("CARGO_BIN_EXE_hulk"))
                .arg(args[0])
                .arg(&c.0)
                .args(&args[1..])
                .output()?;
            assert_eq!(out.status.code(), Some(1));
            assert_eq!(
                out.stdout,
                if args[0] == "run" { output } else { "" }.as_bytes()
            );
            assert!(String::from_utf8_lossy(&out.stderr).contains("tool resource_limit"));
        }
    }
    Ok(())
}

#[test]
fn malformed_documents_are_rejected() -> Result {
    let case = Case::new();
    for (phase, path) in [
        ("lexer", "/version"),
        ("parser", "/result/nodes/1/children/0"),
        ("evaluate", "/result/action/root"),
    ] {
        let mut saved = case.run("compile", "print(1)", phase, "", 0)?;
        *saved.pointer_mut(path).ok_or("missing reference")? = json!(999);
        case.reject(&saved)?;
    }
    Ok(())
}

#[test]
fn evaluation_leaves_input_unread() -> Result {
    let mut input = &b"one\ntwo\n"[..];
    let mut out = vec![];
    assert!(hulk_frontend::inspect(
        "read.hulk",
        "readLine()!".into(),
        false,
        "evaluate",
        &mut input,
        &mut out
    )?);
    assert_eq!(input, b"one\ntwo\n");
    assert!(hulk_frontend::inspect(
        "saved.json",
        String::from_utf8(out)?,
        true,
        "execute",
        &mut input,
        vec![]
    )?);
    assert_eq!(input, b"two\n");
    Ok(())
}

#[test]
fn restored_actions_must_match_verified_types_before_io() -> Result {
    let c = Case::new();
    let read = c.run("compile", "readLine()!", "evaluate", "", 0)?;
    for (path, value) in [
        ("/result/action/values/4/Tag/fields/0", json!(1)),
        ("/result/action/values/4/Tag/fields/0", json!(2)),
        ("/result/action/values/4/Tag/fields/0", json!(999)),
        ("/result/action/values/3/Closure/code", json!(999)),
        ("/result/action/values/3/Closure/args", json!([])),
        (
            "/result/action/values/3/Closure/args/0",
            json!({"Data":["Unit",[]]}),
        ),
        (
            "/result/action/values/1/Closure/args/0",
            json!({"Data":["Number",[]]}),
        ),
        ("/result/action/values/3/Closure/environment", json!(999)),
        ("/result/action/environments/2/f", json!(1)),
        ("/result/action/values/4/Tag/name", json!("Write")),
    ] {
        let mut saved = read.clone();
        *saved.pointer_mut(path).ok_or("missing path")? = value;
        c.reject(&saved)?;
    }
    let mut missing = read;
    missing["result"]["action"]["environments"][2]
        .as_object_mut()
        .ok_or("scope")?
        .remove("f");
    c.reject(&missing)?;
    let mut done = c.run("compile", "1", "evaluate", "", 0)?;
    done["result"]["action"]["values"][0] = json!({"Text":"x"});
    c.reject(&done)
}

#[test]
fn comparison_requires_a_known_operation_and_matching_types() -> Result {
    let c = Case::new();
    for (expr, key, value) in [
        ("1==2", "operand", "Unit"),
        ("2>1", "operator", "?"),
        ("true==true", "operator", "<"),
    ] {
        let mut saved = c.run("compile", expr, "typecheck", "", 0)?;
        saved["result"]["nodes"][2]["kind"]["operation"]["Compare"][key] = json!(value);
        c.reject(&saved)?;
    }
    Ok(())
}

#[test]
fn extraction_sites_are_required_and_valid_in_every_core_document() -> Result {
    let c = Case::new();
    for (phase, path) in [
        ("lower", "/result"),
        ("corecheck", "/result/core"),
        ("evaluate", "/result/checked/core"),
    ] {
        let saved = c.run("compile", r#"{print("é");readLine()!}"#, phase, "", 0)?;
        for range in [None, Some([80, 81]), Some([8, 9]), Some([0, 0])] {
            let mut changed = saved.clone();
            let sites = changed.pointer_mut(path).ok_or("core")?["failure_sites"]
                .as_object_mut()
                .ok_or("sites")?;
            if let Some(span) = range {
                *sites.values_mut().next().ok_or("no extraction")? = json!(span);
            } else {
                sites.clear();
            }
            c.reject(&changed)?;
        }
    }
    Ok(())
}

#[test]
fn shared_text_has_one_value_id() -> Result {
    let c = Case::new();
    for depth in [1, 94] {
        let src = format!("{}print(\"foo\"){}", "{".repeat(depth), ";1}".repeat(depth));
        let doc = c.run("compile", &src, "evaluate", "", 0)?;
        let values = doc["result"]["action"]["values"]
            .as_array()
            .ok_or("values")?;
        assert_eq!(values.iter().filter(|v| v["Text"] == "foo").count(), 1);
        let resumed = c.run("resume", &doc.to_string(), "execute", "", 0)?;
        assert_eq!(resumed["result"]["stdout"], "foo\n");
    }
    Ok(())
}

#[test]
fn extraction_site_survives_every_boundary() -> Result {
    let c = Case::new();
    for (source, site) in [
        ("readLine()!", [0, 1]),
        ("readLine()!", [11, 11]),
        (r#"{"é";readLine()}!"#, [2, 4]),
    ] {
        for phase in ["lexer", "parser", "resolve", "typecheck"] {
            let mut saved = c.run("compile", source, phase, "", 0)?;
            let result = &mut saved["result"];
            if phase == "lexer" {
                let bang = result["tokens"]
                    .as_array_mut()
                    .ok_or("tokens")?
                    .iter_mut()
                    .find(|t| t["lexeme"] == "!")
                    .ok_or("!")?;
                bang["span"] = json!(site);
            } else {
                let node = result["nodes"]
                    .as_array_mut()
                    .ok_or("nodes")?
                    .last_mut()
                    .ok_or("extract")?;
                node["site"] = json!(site);
            }
            c.reject_at(&saved, "lower")?;
            c.reject(&saved)?;
        }
    }
    Ok(())
}

fn replay(source: &str, input: &str, stop: &str, status: i32) -> Result<Value> {
    let case = Case::new();
    let mut saved: Vec<String> = vec![];
    for phase in PHASES {
        let code = if phase == stop { status } else { 0 };
        let direct = case.run("compile", source, phase, input, code)?;
        assert_eq!(direct["phase"], phase, "{source}");
        for earlier in &saved {
            assert_eq!(direct, case.run("resume", earlier, phase, input, code)?);
        }
        if phase == stop {
            return Ok(direct);
        }
        saved.push(direct.to_string());
    }
    Err("unknown phase".into())
}

#[test]
fn bindings_sequence_effects_even_when_unused() -> Result {
    let src = "let x = debug(readLine()!), unused = debug(readLine()!), y = x @ x in debug(y)";
    let doc = replay(src, "a\r\nb\nc\n", "execute", 0)?;
    let obs = &doc["result"];
    assert_eq!(obs["stdin"], "a\r\nb\n");
    assert_eq!(
        obs["stderr"],
        "readLine()! = \"a\"\nreadLine()! = \"b\"\ny = \"aa\"\n"
    );
    assert_eq!(obs["value"]["values"][0]["Text"], "aa");
    let failure = replay(
        "let x = print(1), y = readLine()!, z = print(2) in print(3)",
        "",
        "execute",
        1,
    )?;
    assert_eq!(failure["result"]["stdout"], "1\n");
    assert_eq!(failure["diagnostics"][0]["code"], "empty_option");
    Ok(())
}

#[test]
fn declarations_and_uses_have_distinct_sites_and_stable_ids() -> Result {
    let c = Case::new();
    let src = "let x = 2, x = x + 3 in x * x";
    let resolved = c.run("compile", src, "resolve", "", 0)?;
    let nodes = &resolved["result"]["nodes"];
    for (i, id, site) in [(1, 0, [4, 5]), (5, 1, [11, 12])] {
        assert_eq!(nodes[i]["site"], json!(site));
        assert_eq!(
            nodes[i]["kind"]["Bind"]["declaration"],
            json!({"id":id,"name":"x","mutable":false})
        );
    }
    for (i, id, site) in [(2, 0, [15, 16]), (6, 1, [24, 25]), (7, 1, [28, 29])] {
        assert_eq!(nodes[i]["site"], json!(site));
        assert_eq!(nodes[i]["kind"]["Name"]["Local"], id);
    }
    let nested = "let é: Number = 1, y = let é = é + 1 in é in debug(é + y)";
    let parsed = c.run("compile", nested, "parser", "", 0)?;
    let binding = &parsed["result"]["nodes"][1];
    assert_eq!(binding["site"], json!([4, 6]));
    assert_eq!(binding["span"], json!([4, 18]));
    assert_eq!(
        binding["kind"]["Bind"]["annotation"],
        json!({"name":"Number","span":[8,14]})
    );
    let result = replay(nested, "", "execute", 0)?;
    assert_eq!(result["result"]["stderr"], "é + y = 3\n");
    Ok(())
}

#[test]
fn invalid_local_references_cannot_resume() -> Result {
    let c = Case::new();
    for (phase, path, value) in [
        ("resolve", "/1/kind/Bind/declaration/id", json!(1)),
        ("resolve", "/2/kind/Name/Local", json!(1)),
        ("resolve", "/4/kind/Name/Local", json!(0)),
        ("resolve", "/3/kind/Bind/declaration/mutable", json!(true)),
        ("typecheck", "/4/kind/operation/Local", json!(0)),
        ("typecheck", "/1/kind/ty", json!("String")),
        ("parser", "/1/kind/Bind/annotation/span", json!([0, 3])),
    ] {
        let mut saved = c.run("compile", "let x: Number = 1, x = x in x", phase, "", 0)?;
        *saved["result"]["nodes"]
            .pointer_mut(path)
            .ok_or("missing field")? = value;
        c.reject(&saved)?;
    }
    Ok(())
}

#[test]
fn invalid_bindings_fail_before_io() -> Result {
    for (src, phase, code, site) in [
        ("let in 1", "parser", "expected_name", [4, 6]),
        ("let x = 1, in x", "parser", "expected_name", [11, 13]),
        ("let x = x in x", "resolve", "unknown_name", [8, 9]),
        ("let x = y, y = 1 in x", "resolve", "unknown_name", [8, 9]),
        ("{let x = 1 in x; x}", "resolve", "unknown_name", [17, 18]),
        (
            "let a: Unknown = 1 in a",
            "typecheck",
            "unknown_type",
            [7, 14],
        ),
        (
            "let é: Number = readLine() in 1",
            "typecheck",
            "operand_type",
            [4, 6],
        ),
    ] {
        let failure = replay(src, "", phase, 1)?;
        assert_eq!(failure["diagnostics"][0]["code"], code);
        assert_eq!(failure["diagnostics"][0]["span"], json!(site));
        assert!(failure["result"].is_null());
    }
    Ok(())
}

#[test]
fn annotation_types_and_prelude_calls() -> Result {
    let c = Case::new();
    let src = r#"let print: String = "ok", b: Boolean = true, u: Unit = print(print) in debug(b)"#;
    let doc = c.run("compile", src, "execute", "", 0)?;
    assert_eq!(doc["result"]["stdout"], "ok\n");
    assert_eq!(doc["result"]["stderr"], "b = true\n");
    let mut old = c.run("compile", src, "lexer", "", 0)?;
    assert_eq!(old["version"], 8);
    old["version"] = json!(7);
    c.reject(&old)
}

#[test]
fn binding_depth_is_checked_before_lowering() -> Result {
    let c = Case::new();
    for count in [93, 94, 95] {
        let source = format!("let {}x = 1 in x", "x = 1, ".repeat(count - 1));
        if count > 94 {
            let failure = c.run("compile", &source, "execute", "", 1)?;
            assert_eq!(failure["diagnostics"][0]["code"], "nesting_limit");
        } else {
            let parsed = c.run("compile", &source, "parser", "", 0)?;
            let doc = c.run("resume", &parsed.to_string(), "execute", "", 0)?;
            assert_eq!(
                doc["result"]["value"]["values"][0]["Number"],
                json!({"integer":"1"})
            );
        }
    }
    Ok(())
}

#[test]
fn identifiers_use_letters_and_decimal_digits() -> Result {
    let case = Case::new();
    for name in ["ñ", "ñ٢", "字٣", "under_score"] {
        let source = format!("let {name} = 1 in {name}");
        case.run("compile", &source, "execute", "", 0)?;
    }
    for (name, start) in [("x½", 5), ("\u{0345}x", 4), ("x\u{0345}", 5), ("٢x", 4)] {
        let source = format!("let {name} = 1 in {name}");
        let failure = case.run("compile", &source, "execute", "", 1)?;
        assert_eq!(failure["phase"], "lexer");
        assert_eq!(failure["diagnostics"][0]["code"], "unexpected_character");
        assert_eq!(failure["diagnostics"][0]["span"], json!([start, start + 2]));
    }
    Ok(())
}

#[test]
fn boolean_precedence_and_nested_branches() -> Result {
    let c = Case::new();
    for (expr, expected) in [
        ("!false | false & false", "true"),
        ("!!true & 1 < 2 | 3 == 4", "true"),
        ("if (true) if (false) 1 else 2 else 3", "2"),
        ("if (true) 10 else 4 + 2", "10"),
        ("(if (true) 10 else 4) + 2", "12"),
        ("if (false) 1 elif (false) 2 else 3", "3"),
        ("let x = 1 in if (false) let x = 2 in x else x", "1"),
    ] {
        let doc = c.run("compile", &format!("print({expr})"), "execute", "", 0)?;
        assert_eq!(doc["result"]["stdout"], format!("{expected}\n"), "{expr}");
    }
    Ok(())
}

#[test]
fn conditional_effects_replay_in_order() -> Result {
    let source = r#"if (debug(false) & readLine()! == "skip") "bad"
                     elif (!(readLine()! == "no") | debug(false)) {print(1);readLine()!}
                     elif (debug(true)) "later" else debug("end")"#;
    let doc = replay(source, "yes\r\nchosen\nunused\n", "execute", 0)?;
    let obs = &doc["result"];
    assert_eq!(obs["type"], json!({"Data":["String",[]]}));
    assert_eq!(obs["value"]["values"][0]["Text"], "chosen");
    assert_eq!(obs["stdin"], "yes\r\nchosen\n");
    assert_eq!(obs["stdout"], "1\n");
    assert_eq!(obs["stderr"], "false = false\n");

    let failure = replay(source, "yes\n", "execute", 1)?;
    assert_eq!(failure["result"]["stdout"], "1\n");
    assert_eq!(failure["result"]["stderr"], "false = false\n");
    let site = source.rfind('!').ok_or("extraction")?;
    assert_eq!(failure["diagnostics"][0]["span"], json!([site, site + 1]));
    Ok(())
}

#[test]
fn required_operands_and_option_branches() -> Result {
    let source = "if (debug(true) & debug(false) | debug(true)) readLine() else readLine()";
    let doc = replay(source, "a\nb\n", "execute", 0)?;
    let obs = &doc["result"];
    assert_eq!(obs["stdin"], "a\n");
    assert_eq!(obs["stderr"], "true = true\nfalse = false\ntrue = true\n");
    assert_eq!(
        obs["type"],
        json!({"Data":["Option",[{"Data":["String",[]]}]]})
    );
    Ok(())
}

#[test]
fn unchecked_paths_cannot_hide_errors() -> Result {
    for (source, phase, code) in [
        ("if (true) 1", "parser", "expected_token"),
        ("if (true) 1 elif (false) 2", "parser", "expected_token"),
        ("true | missing", "resolve", "unknown_name"),
        ("false & 1", "typecheck", "operand_type"),
        ("true | readLine()", "typecheck", "operand_type"),
        ("!readLine()!", "typecheck", "operand_type"),
        ("if (true) 1 elif (2) 3 else 4", "typecheck", "operand_type"),
        ("if (true) 1 else print(0)/2", "typecheck", "operand_type"),
        ("1 < 2 & 2 < 3 < 4", "parser", "chained_comparison"),
    ] {
        let doc = replay(source, "", phase, 1)?;
        assert_eq!(doc["diagnostics"][0]["code"], code, "{source}");
        assert!(doc["result"].is_null());
    }
    Ok(())
}

#[test]
fn malformed_boolean_sites_are_rejected() -> Result {
    let c = Case::new();
    for phase in ["parser", "resolve", "typecheck"] {
        for (src, site) in [
            ("!true", [1, 2]),
            ("true & false", [0, 1]),
            ("if (true) 1 else 2", [1, 2]),
        ] {
            let mut doc = c.run("compile", src, phase, "", 0)?;
            let nodes = doc["result"]["nodes"].as_array_mut().ok_or("nodes")?;
            nodes.last_mut().ok_or("root")?["site"] = json!(site);
            c.reject(&doc)?;
        }
    }
    Ok(())
}

#[test]
fn non_boolean_conditions_report_the_whole_expression() -> Result {
    for (source, span) in [
        ("if (12) 0 else 0", [4, 6]),
        (r#"if (true) 0 elif ("é") 1 else 2"#, [18, 22]),
        (
            "{print(1);readLine();if (true) 0 elif (123 + 45) 2 else 3}",
            [39, 47],
        ),
    ] {
        let doc = replay(source, "", "typecheck", 1)?;
        assert_eq!(doc["diagnostics"][0]["code"], "operand_type");
        assert_eq!(doc["diagnostics"][0]["span"], json!(span), "{source}");
    }
    Ok(())
}

#[test]
fn missing_else_reports_the_entire_unexpected_token() -> Result {
    for (source, span) in [
        (r#"if (true) 1 "é""#, [12, 16]),
        ("if (true) 1 elif (true) 2 345", [26, 29]),
        ("if (true) 1", [11, 11]),
    ] {
        let doc = replay(source, "", "parser", 1)?;
        assert_eq!(doc["diagnostics"][0]["code"], "expected_token");
        assert_eq!(doc["diagnostics"][0]["span"], json!(span), "{source}");
    }
    Ok(())
}

#[test]
fn each_elif_counts_toward_expression_height() -> Result {
    let case = Case::new();
    let chain = |n| format!("if (false) 1 {}else 3", "elif (false) 2 ".repeat(n));
    case.run("compile", &chain(94), "parser", "", 0)?;
    let doc = case.run("compile", &chain(95), "parser", "", 1)?;
    assert_eq!(doc["diagnostics"][0]["code"], "nesting_limit");
    Ok(())
}

#[test]
fn nested_unions_widen_once_and_replay_across_io() -> Result {
    let source = r#"let x = if (false) 1 else "é",
        y = if (readLine()! == "left") x elif (false) "unused" else true
        in {print(x @@ y); debug(y)}"#;
    for (input, concrete, value, stdout, stderr) in [
        (
            "left",
            "String",
            json!({"Text":"é"}),
            "é é\n",
            "y = \"é\"\n",
        ),
        (
            "right",
            "Boolean",
            json!({"Tag":{"name":"True","fields":[]}}),
            "é true\n",
            "y = true\n",
        ),
    ] {
        let doc = replay(source, &format!("{input}\r\nunused\n"), "execute", 0)?;
        let obs = &doc["result"];
        assert_eq!(obs["source_type"], "Number | String | Boolean");
        assert_eq!(obs["concrete_type"], concrete);
        assert_eq!(obs["value"]["values"], json!([value]));
        assert_eq!(obs["stdin"], format!("{input}\r\n"));
        assert_eq!(obs["stdout"], stdout);
        assert_eq!(obs["stderr"], stderr);
    }
    let failure = replay(source, "", "execute", 1)?;
    assert_eq!(
        failure["result"]["source_type"],
        "Number | String | Boolean"
    );
    assert_eq!(failure["result"]["concrete_type"], Value::Null);
    assert_eq!(failure["result"]["value"], Value::Null);
    assert_eq!(failure["diagnostics"][0]["code"], "empty_option");
    Ok(())
}

#[test]
fn optional_line_payload_is_preserved_in_a_union() -> Result {
    let source = "if (true) readLine() else print(0)";
    let doc = replay(source, "hi\nunused\n", "execute", 0)?;
    let obs = &doc["result"];
    assert_eq!(obs["source_type"], "Unit | Option[String]");
    assert_eq!(obs["concrete_type"], "Option[String]");
    assert_eq!(
        obs["value"]["values"],
        json!([{"Text":"hi"},{"Tag":{"name":"Some","fields":[0]}}])
    );
    assert_eq!(obs["stdout"], "");
    assert_eq!(obs["stdin"], "hi\n");
    Ok(())
}

#[test]
fn unions_require_compatible_operands_even_on_unselected_paths() -> Result {
    let case = Case::new();
    for body in [
        "x == x",
        "x != x",
        "x < x",
        "x / 2",
        "-x",
        "!x",
        "x!",
        "if (x) 1 else 2",
        "x & true",
    ] {
        let source = format!(r#"let x = if (true) 1 else "bad" in {body}"#);
        let doc = case.run("compile", &source, "execute", "", 1)?;
        assert_eq!(doc["phase"], "typecheck", "{body}");
        assert_eq!(doc["diagnostics"][0]["code"], "operand_type");
    }
    for body in ["print(x)", "debug(x)", "x @ 2", "2 @@ x"] {
        let source = format!("let x = if (true) 1 else readLine() in {body}");
        let doc = case.run("compile", &source, "execute", "", 1)?;
        assert_eq!(doc["diagnostics"][0]["code"], "not_printable");
    }
    let doc = replay(
        r#"let x: Number = if (true) 1 else "bad" in x"#,
        "",
        "typecheck",
        1,
    )?;
    assert_eq!(doc["diagnostics"][0]["span"], json!([4, 5]));
    Ok(())
}

#[test]
fn unions_are_rechecked_before_io() -> Result {
    let case = Case::new();
    let source = r#"let x = if (true) 42 else "bad" in {readLine();debug(x)}"#;
    let mut typed = case.run("compile", source, "typecheck", "", 0)?;
    for invalid in [
        "Number",
        "String | Number",
        "Number | Number",
        "Number | String | Unit",
    ] {
        typed["result"]["nodes"][3]["kind"]["ty"] = json!(invalid);
        case.reject_at(&typed, "lower")?;
    }
    let lower = case.run("compile", source, "lower", "", 0)?;
    let data = &lower["result"]["data"];
    assert_eq!(data.as_array().ok_or("data")?.len(), 1);
    let constructors = &data[0]["constructors"];
    assert_eq!(constructors[0][1], json!([{"Data":["Number",[]]}]));
    assert_eq!(constructors[1][1], json!([{"Data":["String",[]]}]));
    let mut invalid = lower.clone();
    invalid["result"]["data"][0]["constructors"][0][1] = json!([]);
    case.reject_at(&invalid, "corecheck")?;
    let mut wrong_tag = lower.clone();
    let terms = wrong_tag["result"]["terms"].as_array_mut().ok_or("terms")?;
    let injection = terms
        .iter_mut()
        .find(|t| t["form"]["Construct"][0] == constructors[0][0])
        .ok_or("injection")?;
    injection["form"]["Construct"][0] = constructors[1][0].clone();
    case.reject_at(&wrong_tag, "corecheck")?;
    let mut checked = case.run("compile", source, "corecheck", "", 0)?;
    checked["result"]["core"]["source_type"] = json!("String");
    case.reject(&checked)?;
    let mut pending = case.run("compile", source, "evaluate", "", 0)?;
    let captured = pending["result"]["action"]["values"]
        .as_array_mut()
        .ok_or("values")?
        .iter_mut()
        .find(|v| v["Tag"]["name"] == constructors[0][0])
        .ok_or("capture")?;
    captured["Tag"]["name"] = constructors[1][0].clone();
    case.reject(&pending)
}

#[test]
fn published_programs_replay_through_success_or_first_failure() -> Result {
    for (chapter, registry, expected) in [
        (
            include_str!("../../spec/chapters/01-expressions.md"),
            include_str!("../../spec/examples/01-expressions.json"),
            [9, 1, 1],
        ),
        (
            include_str!("../../spec/chapters/02-variables-and-conditionals.md"),
            include_str!("../../spec/examples/02-variables-and-conditionals.json"),
            [13, 2, 0],
        ),
        (
            include_str!("../../spec/chapters/03-loops.md"),
            include_str!("../../spec/examples/03-loops.json"),
            [12, 2, 1],
        ),
    ] {
        let cases: Value = serde_json::from_str(registry)?;
        let mut counts = [0; 3];
        for block in chapter.split("```hulk {id=").skip(1) {
            let (id, body) = block.split_once("}\n").ok_or("missing id")?;
            let (source, _) = body.split_once("\n```").ok_or("missing fence")?;
            for run in cases[id].as_array().ok_or("missing runs")? {
                let input = run["stdin"].as_str().ok_or("missing input")?;
                let want = &run["expect"];
                let (index, stop, status) = match want["status"].as_str() {
                    Some("ok") => (0, "execute", 0),
                    Some("rejected") => (1, "typecheck", 1),
                    Some("failed") => (2, "execute", 1),
                    _ => return Err("unknown status".into()),
                };
                counts[index] += 1;
                let doc = replay(source, input, stop, status)?;
                if status == 1 {
                    assert_eq!(doc["diagnostics"][0]["code"], want["error"]);
                    assert_eq!(doc["diagnostics"][0]["phase"], stop);
                }
                if stop == "execute" {
                    let result = &doc["result"];
                    assert_eq!(result["stdin"], input);
                    assert_eq!(result["stdout"], want["stdout"]);
                    assert_eq!(result["stderr"], want["stderr"]);
                    assert_eq!(result["source_type"], want["type"]);
                    assert_eq!(result["failure"].is_null(), status == 0);
                } else {
                    assert!(doc["result"].is_null());
                }
            }
        }
        assert_eq!(counts, expected);
    }
    Ok(())
}

#[test]
fn updates_follow_condition_order_and_lexical_scope() -> Result {
    let source = r#"let mut x = 0, mut y = 1, saved = (x := y + 1) in {
        if ((x := x + 1) == 0) y := 100
        elif ((y := x + 1) == 4) x := x + y else y := 200;
        false & ((x := 300) == 0);
        true | ((y := 400) == 0);
        let mut x = x + 1 in print(x := x + 1);
        print(saved); print(x); print(y);
        print((x := (x := 10) + 1) + x)
    }"#;
    let doc = replay(source, "", "execute", 0)?;
    assert_eq!(doc["result"]["stdout"], "9\n2\n7\n4\n22\n");
    let chain = r#"let mut x = false, mut y = false in {x := y := false | true & true; print(x); print(y)}"#;
    assert_eq!(
        replay(chain, "", "execute", 0)?["result"]["stdout"],
        "true\ntrue\n"
    );
    Ok(())
}

#[test]
fn assignment_widens_once_and_stops_on_failure() -> Result {
    let src = r#"let mut x = if (true) 0 elif (false) false else "" in {
        print(x := if (true) debug(readLine()!) else 1);
        readLine(); x
    }"#;
    let success = replay(src, "one\ntwo\nextra\n", "execute", 0)?;
    let obs = &success["result"];
    assert_eq!(obs["stdin"], "one\ntwo\n");
    assert_eq!(obs["stdout"], "one\n");
    assert_eq!(obs["stderr"], "readLine()! = \"one\"\n");
    assert_eq!(obs["source_type"], "Number | String | Boolean");
    assert_eq!(obs["concrete_type"], "String");
    assert_eq!(obs["value"]["values"][0]["Text"], "one");
    let bad = r#"let mut x = "old" in {x := {print(x); readLine()!}; print(x)}"#;
    let failed = replay(bad, "", "execute", 1)?;
    assert_eq!(failed["result"]["stdout"], "old\n");
    assert_eq!(failed["diagnostics"][0]["code"], "empty_option");
    Ok(())
}

#[test]
fn only_writable_locals_accept_compatible_values() -> Result {
    for (src, code, site) in [
        ("let mut x=1, y=2 in y := 3", "read_only", "y"),
        ("let mut x=1 in let x=2 in x := 3", "read_only", "x"),
        ("let mut x=1 in (x + 1) := 3", "invalid_target", "(x + 1)"),
        ("let mut x=1 in x := false", "operand_type", ":="),
        (
            "let mut x=if (true) 1 else false in x := \"bad\"",
            "operand_type",
            ":=",
        ),
        (
            "let mut x=if (true) 1 else false in (x := 2) + 1",
            "operand_type",
            "+",
        ),
    ] {
        let doc = replay(src, "", "typecheck", 1)?;
        let error = &doc["diagnostics"][0];
        assert_eq!(error["code"], code);
        let start = src.rfind(site).ok_or("site")?;
        assert_eq!(error["span"], json!([start, start + site.len()]));
    }
    Ok(())
}

#[test]
fn saved_assignments_check_mutability_target_and_state_shape() -> Result {
    let c = Case::new();
    let src = "let mut é=1 in é := 2";
    for (phase, path, value) in [
        (
            "parser",
            "/nodes/1/kind/Bind/declaration/mutable",
            json!(false),
        ),
        ("resolve", "/nodes/4/site", json!([18, 19])),
        ("typecheck", "/nodes/4/kind/operation/Assign", json!(1)),
        ("lower", "/data/0/constructors/0/1/1", json!({"Var":"T0"})),
    ] {
        let mut saved = c.run("compile", src, phase, "", 0)?;
        *saved["result"].pointer_mut(path).ok_or("field")? = value;
        c.reject(&saved)?;
    }
    Ok(())
}

#[test]
fn successive_branches_share_the_rest_of_the_block() -> Result {
    let c = Case::new();
    let size = |n| -> Result<usize> {
        let arm = "if (true) x := x + 1 else x := x - 1;";
        let src = format!("let mut x=0 in {{{}x}}", arm.repeat(n));
        let doc = c.run("compile", &src, "lower", "", 0)?;
        Ok(doc["result"]["terms"].as_array().ok_or("terms")?.len())
    };
    assert!(size(32)? <= 2 * size(16)?);
    Ok(())
}

#[test]
fn suspended_condition_passes_updates_to_either_arm() -> Result {
    let source = r#"let mut x = 1, mut y = 2 in {
        if ((x := 3) == 3 & readLine()! == "left") x := y + x else y := x + 4;
        print(x); print(y); x + y
    }"#;
    for (input, expected) in [("left\n", "5\n2\n"), ("right\n", "3\n7\n")] {
        let doc = replay(source, input, "execute", 0)?;
        assert_eq!(doc["result"]["stdin"], input);
        assert_eq!(doc["result"]["stdout"], expected);
    }
    Ok(())
}

#[test]
fn grouping_an_assignment_is_valid_but_grouping_its_target_is_not() -> Result {
    for target in ["(x)", "((x))"] {
        let source = format!(r#"let mut x = "" in {target} := debug(readLine()!)"#);
        let doc = replay(&source, "", "typecheck", 1)?;
        let error = &doc["diagnostics"][0];
        let start = source.find(target).ok_or("target")?;
        assert_eq!(error["code"], "invalid_target");
        assert_eq!(error["span"], json!([start, start + target.len()]));
        let mut input = &b"go\n"[..];
        let mut out = vec![];
        assert!(!hulk_frontend::inspect(
            "test", source, false, "execute", &mut input, &mut out
        )?);
        assert_eq!(input, b"go\n");
    }
    let doc = replay(
        r#"let mut x = "" in print((x := readLine()!))"#,
        "go\n",
        "execute",
        0,
    )?;
    assert_eq!(doc["result"]["stdout"], "go\n");
    Ok(())
}

#[test]
fn saved_assignments_require_a_bare_destination() -> Result {
    let c = Case::new();
    let mut doc = c.run("compile", "let mut x=1 in  x  := 2", "typecheck", "", 0)?;
    doc["source"]["text"] = json!("let mut x=1 in (x) := 2");
    let nodes = &mut doc["result"]["nodes"];
    nodes[2]["span"] = json!([15, 18]);
    nodes[4]["span"][0] = json!(15);
    c.reject(&doc)
}

#[test]
fn while_body_extends_to_the_end_of_an_expression() -> Result {
    let empty = replay("while (false) 8 / 2", "", "execute", 0)?;
    assert_eq!(empty["result"]["source_type"], "Number | Unit");
    assert_eq!(empty["result"]["concrete_type"], "Unit");
    let unit = replay("while (false) print(readLine()!)", "", "execute", 0)?;
    assert_eq!(unit["result"]["source_type"], "Unit");
    assert_eq!(unit["result"]["stdout"], "");
    for (source, site) in [
        ("(while (false) 8) / 2", "/"),
        ("while (false) print(0) / 2", "/"),
        ("while (true) 0 + false", "+"),
        ("while ((debug(\"é\"))) 1", "(debug(\"é\"))"),
        ("while (if (true) true else 1) ()", "if (true) true else 1"),
    ] {
        let start = source.find(site).ok_or("missing site")?;
        let doc = replay(source, "", "typecheck", 1)?;
        assert_eq!(doc["diagnostics"][0]["code"], "operand_type");
        assert_eq!(
            doc["diagnostics"][0]["span"],
            json!([start, start + site.len()])
        );
    }
    let unknown = replay("while (false) missing", "", "resolve", 1)?;
    assert_eq!(unknown["diagnostics"][0]["code"], "unknown_name");
    Ok(())
}

#[test]
fn while_retests_after_success_and_forwards_the_final_test() -> Result {
    let src = r#"let mut i=0, mut total=10, n=2 in {
        print(while ({i:=i+1; i<=n & debug(readLine()!)=="go"}) {
            total:=total+i; print(total); readLine()!
        });
        print(i); total
    }"#;
    let ok = replay(src, "go\na\ngo\r\nb\nextra\n", "execute", 0)?;
    assert_eq!(ok["result"]["stdin"], "go\na\ngo\r\nb\n");
    assert_eq!(ok["result"]["stdout"], "11\n13\nb\n3\n");
    assert_eq!(ok["result"]["stderr"], "readLine()! = \"go\"\n".repeat(2));
    assert_eq!(
        ok["result"]["value"]["values"][0]["Number"]["integer"],
        "13"
    );

    for (input, site, output, traces) in [
        ("go\na\n", src.find('!'), "11\n", 1),
        ("go\na\ngo\n", src.rfind('!'), "11\n13\n", 2),
    ] {
        let at = site.ok_or("missing extraction")?;
        let doc = replay(src, input, "execute", 1)?;
        assert_eq!(doc["diagnostics"][0]["span"], json!([at, at + 1]));
        assert_eq!(doc["result"]["stdin"], input);
        assert_eq!(doc["result"]["stdout"], output);
        assert_eq!(
            doc["result"]["stderr"],
            "readLine()! = \"go\"\n".repeat(traces)
        );
        assert!(doc["result"]["value"].is_null());
    }
    Ok(())
}

#[test]
fn nested_while_widens_once_and_restores_shadowed_locals() -> Result {
    let src = r#"let mut i=0 in while (i<2) {
        i:=i+1;
        let mut i=i in while (i>0)
            if ((i:=i-1)==0) readLine()! else i
    }"#;
    let doc = replay(src, "a\nb\n", "execute", 0)?;
    assert_eq!(doc["result"]["source_type"], "Number | String | Unit");
    assert_eq!(doc["result"]["concrete_type"], "String");
    assert_eq!(doc["result"]["value"]["values"][0]["Text"], "b");
    Ok(())
}

#[test]
fn while_import_requires_a_complete_body_before_io() -> Result {
    let c = Case::new();
    let src = r#"while (readLine()! == "go") ()"#;
    let start = src.len() - 2;
    for phase in ["parser", "resolve", "typecheck"] {
        let saved = c.run("compile", src, phase, "", 0)?;
        for end in [start, start + 1] {
            let mut doc = saved.clone();
            let nodes = doc["result"]["nodes"].as_array_mut().ok_or("nodes")?;
            let root = nodes.len() - 1;
            nodes[root - 1]["span"] = json!([start, end]);
            if end == start {
                nodes[root - 1]["site"] = json!([start, end]);
            }
            c.reject(&doc)?;
            doc["source"]["text"] = json!(&src[..end]);
            doc["result"]["nodes"][root]["span"][1] = json!(end);
            c.reject(&doc)?;
        }
        let source = "while (false) readLine()";
        let mut doc = c.run("compile", source, phase, "", 0)?;
        let end = source.find("Line").ok_or("missing call")?;
        let body = &mut doc["result"]["nodes"][1];
        body["site"][1] = json!(end);
        body["span"][1] = json!(end);
        c.reject(&doc)?;
    }
    for body in ["()", "{}", "(({}))"] {
        let source = format!(r#"while (readLine()! == "go") {body}"#);
        let doc = replay(&source, "go\nstop\n", "execute", 0)?;
        assert_eq!(doc["result"]["stdin"], "go\nstop\n");
    }
    Ok(())
}

#[test]
fn while_import_requires_matching_delimiters_before_io() -> Result {
    let c = Case::new();
    for (body, cut) in [
        ("{print(1)}", 1),
        ("readLine()", 2),
        ("(1)", 1),
        ("((readLine()))", 1),
        ("{{print(1)}}", 1),
    ] {
        let source = format!(r#"while (readLine()! == "go") {body}"#);
        let end = source.len() - cut;
        for phase in ["parser", "resolve", "typecheck"] {
            let mut doc = c.run("compile", &source, phase, "", 0)?;
            let nodes = doc["result"]["nodes"].as_array_mut().ok_or("nodes")?;
            let root = nodes.len() - 1;
            nodes[root - 1]["span"][1] = json!(end);
            c.reject(&doc)?;
            doc["source"]["text"] = json!(&source[..end]);
            doc["result"]["nodes"][root]["span"][1] = json!(end);
            c.reject(&doc)?;
        }
    }
    Ok(())
}

#[test]
fn imported_call_cannot_lose_its_argument_list() -> Result {
    let c = Case::new();
    for phase in ["parser", "resolve", "typecheck"] {
        let mut doc = c.run("compile", "while (false) readLine()", phase, "", 0)?;
        doc["source"]["text"] = json!("while (false) readLine");
        for i in [1, 2] {
            doc["result"]["nodes"][i]["span"][1] = json!("while (false) readLine".len());
        }
        c.reject(&doc)?;
    }
    for phase in ["parser", "resolve", "typecheck"] {
        let source = "while (false) {print(1);readLine()}";
        let saved = c.run("compile", source, phase, "", 0)?;
        for changed in [
            source.replace(';', ","),
            source.replace("readLine()", "readLine{}"),
            source.replace("print(1)", "print{1}"),
        ] {
            let mut doc = saved.clone();
            doc["source"]["text"] = json!(changed);
            c.reject(&doc)?;
        }
    }
    let source = r#"let x = 1 in {
        ((while (readLine()! == "go") (({print((x));}))));
        while (false) (x);
        while (false) ((readLine()));
        while (false) print(debug("}("))
    }"#;
    let obs = replay(source, "go\nstop\n", "execute", 0)?;
    assert_eq!(obs["result"]["stdout"], "1\n");
    assert_eq!(obs["result"]["stdin"], "go\nstop\n");
    Ok(())
}

#[test]
fn while_import_checks_literal_values_before_short_circuit_io() -> Result {
    let c = Case::new();
    for phase in ["parser", "resolve", "typecheck"] {
        for (src, key, value) in [
            (
                r#"while (false & readLine()! == "go") ()"#,
                "Boolean",
                json!(true),
            ),
            (
                r#"while (("x") == "y" & readLine()! == "go") ()"#,
                "Text",
                json!("y"),
            ),
        ] {
            let mut doc = c.run("compile", src, phase, "", 0)?;
            let node = &mut doc["result"]["nodes"][0];
            if phase == "typecheck" {
                node["kind"]["operation"][key] = value;
            } else {
                node["kind"]["Literal"] = value;
            }
            c.reject(&doc)?;
            doc["result"]["nodes"][0]["site"] = json!([7, 7]);
            c.reject(&doc)?;
        }
    }
    let obs = replay(
        r#"while ((false) & readLine()! == "go") ()"#,
        "stop\n",
        "execute",
        0,
    )?;
    assert_eq!(obs["result"]["stdin"], "");
    Ok(())
}

#[test]
fn while_documents_check_function_bodies_and_suspended_locals() -> Result {
    let c = Case::new();
    let src = r#"let mut i=0 in while (readLine()! =="go") i:=i+1"#;
    for phase in ["parser", "resolve", "typecheck"] {
        let saved = c.run("compile", src, phase, "", 0)?;
        let index = saved["result"]["nodes"]
            .as_array()
            .ok_or("nodes")?
            .iter()
            .position(|n| n["kind"] == "While" || n["kind"]["operation"] == "While")
            .ok_or("while")?;
        assert_eq!(saved["result"]["nodes"][index]["site"], json!([15, 20]));
        let mut changed = saved.clone();
        changed["result"]["nodes"][index]["site"] = json!([15, 19]);
        c.reject(&changed)?;
        let mut changed = saved;
        let node = &mut changed["result"]["nodes"][index];
        if phase == "typecheck" {
            node["kind"]["ty"] = json!("Number");
        } else {
            node["kind"] = json!("Block");
        }
        c.reject(&changed)?;
    }
    let checked = c.run("compile", src, "corecheck", "", 0)?;
    let core = &checked["result"]["core"];
    let terms = core["functions"][0]["terms"].as_array().ok_or("function")?;
    let entry = core["terms"].as_array().ok_or("entry")?;
    let types = checked["result"]["types"].as_array().ok_or("types")?;
    assert_eq!(types.len(), terms.len() + entry.len());
    assert_eq!(types[terms.len() - 1], core["functions"][0]["result"]);
    let mut broken = checked.clone();
    broken["result"]["types"][0] = json!({"Data":["Unit",[]]});
    c.reject(&broken)?;
    let mut lower = c.run("compile", src, "lower", "", 0)?;
    let call = lower["result"]["functions"][0]["terms"]
        .as_array_mut()
        .ok_or("terms")?
        .iter_mut()
        .find(|t| t["form"]["Ref"][0] == "$while0")
        .ok_or("recursive call")?;
    call["form"]["Ref"][0] = json!("$missing");
    c.reject_at(&lower, "corecheck")?;

    let mut pending = c.run("compile", src, "evaluate", "", 0)?;
    for (input, ty) in [("stop\n", "Unit"), ("go\nstop\n", "Number")] {
        let doc = c.run("resume", &pending.to_string(), "execute", input, 0)?;
        assert_eq!(doc["result"]["concrete_type"], ty);
        assert_eq!(doc["result"]["stdin"], input);
    }
    let env = pending["result"]["action"]["environments"]
        .as_array_mut()
        .ok_or("envs")?
        .iter_mut()
        .find(|e| e.get("$local0").is_some())
        .ok_or("capture")?;
    env["$local0"] = env["$last"].clone();
    c.reject(&pending)
}

#[test]
fn long_while_suspends_without_retaining_earlier_iterations() -> Result {
    let case = Case::new();
    let source = |n| format!(r#"let mut i=0 in while (i<{n} | readLine()! =="go") i:=i+1"#);
    let mut size = None;
    for n in [1, 100_000] {
        let doc = case.run("compile", &source(n), "evaluate", "", 0)?;
        let action = &doc["result"]["action"];
        let counts = (
            action["values"].as_array().ok_or("values")?.len(),
            action["environments"].as_array().ok_or("envs")?.len(),
        );
        assert_eq!(*size.get_or_insert(counts), counts);
        let resumed = case.run("resume", &doc.to_string(), "execute", "go\nstop\n", 0)?;
        assert_eq!(
            resumed["result"]["value"]["values"][0]["Number"]["integer"],
            (n + 1).to_string()
        );
    }
    Ok(())
}

#[test]
fn for_threads_source_and_body_updates_and_restores_shadowed_locals() -> Result {
    let source = r#"let mut i=2, mut n=0 in {
        for (i in range(debug(i:=i+1), n:=i+2)) {
            n:=n+i;
            for (i in range(i,i+1)) print(i)
        };
        print(i@@n);
        for (i in range(n:=7,0)) print(999);
        n
    }"#;
    let doc = replay(source, "", "execute", 0)?;
    assert_eq!(doc["result"]["stdout"], "3\n4\n3 12\n");
    assert_eq!(doc["result"]["stderr"], "i:=i+1 = 3\n");
    assert_eq!(
        doc["result"]["value"]["values"][0]["Number"]["integer"],
        "7"
    );
    let case = Case::new();
    for (end, ty, expected) in [
        (0, "Unit", "()"),
        (1, "Number", "0"),
        (2, "Range", "Range(0, 1, 1)"),
    ] {
        let src = format!(
            "let r: Range=range(0,{end}) in debug(for (i in r) if(i==0) i else range(0,i))"
        );
        let d = case.run("compile", &src, "execute", "", 0)?;
        assert_eq!(d["result"]["source_type"], "Number | Unit | Range");
        assert_eq!(d["result"]["concrete_type"], ty);
        assert!(
            d["result"]["stderr"]
                .as_str()
                .ok_or("debug")?
                .ends_with(&format!(" = {expected}\n"))
        );
    }
    Ok(())
}

#[test]
fn indexed_candidates_round_once_and_keep_the_first_zero_sign() -> Result {
    let src = "let mut n=0 in {
        for (x in range(-0.3,4e-17,0.1)) {n:=n+1;print(x)};
        print(n);
        n:=0;
        for (i in range(0,4)) if(-0.3 + i*0.1 < 4e-17) n:=n+1 else ();
        print(n);
        for (x in range(-0,1)) print(1/x);
        for (x in range(1,0,-0.25)) print(x)
    }";
    let d = replay(src, "", "execute", 0)?;
    assert_eq!(
        d["result"]["stdout"],
        "-0.3\n-0.19999999999999998\n-0.09999999999999998\n2.7755575615628914e-17\n4\n3\n-Infinity\n1\n0.75\n0.5\n0.25\n"
    );
    Ok(())
}

#[test]
fn range_checks_follow_all_argument_effects_but_stop_on_evaluation_failure() -> Result {
    for (args, site, code, trace) in [
        (
            "debug(0/0),debug(1/0),debug(0)",
            "debug(0/0)",
            "nonfinite_range",
            "0/0 = NaN\n1/0 = Infinity\n0 = 0\n",
        ),
        ("0, (1/0), -0", "(1/0)", "nonfinite_range", ""),
        ("0, ({1/0}), 0", "({1/0})", "nonfinite_range", ""),
        ("0,0, -1/0", "-1/0", "nonfinite_range", ""),
        ("0,0, -0", "-0", "zero_step", ""),
        (
            "1/0,{print(readLine()!);1},debug(0)",
            "!",
            "empty_option",
            "",
        ),
    ] {
        let source = format!(r#"{{print("é"); for (i in range({args})) print(2);print(3)}}"#);
        let doc = replay(&source, "", "execute", 1)?;
        let at = source.find(site).ok_or("site")?;
        assert_eq!(doc["diagnostics"][0]["span"], json!([at, at + site.len()]));
        assert_eq!(doc["diagnostics"][0]["code"], code);
        assert_eq!(doc["result"]["stdout"], "é\n");
        assert_eq!(doc["result"]["stderr"], trace);
    }
    Ok(())
}

#[test]
fn for_checks_binding_source_and_imports_before_io() -> Result {
    let c = Case::new();
    for (src, phase, code) in [
        ("for(i in range(i,3)) i", "resolve", "unknown_name"),
        ("for(i in 1) i", "typecheck", "operand_type"),
        ("for(i in range(0,0)) i:=1", "typecheck", "read_only"),
        ("range(0,true)", "typecheck", "operand_type"),
        ("range(0)", "typecheck", "arity"),
        ("range(0,1)==range(0,1)", "typecheck", "operand_type"),
        ("{for(i in range(0,0)) (); i}", "resolve", "unknown_name"),
    ] {
        let d = c.run("compile", src, phase, "", 1)?;
        assert_eq!(d["diagnostics"][0]["code"], code);
    }
    let src = "let mut i=1 in for(i in range(i,3)) {readLine();i}";
    for (phase, path, bad) in [
        ("parser", "/result/nodes/5/kind/Iter/mutable", json!(true)),
        ("resolve", "/result/nodes/2/kind/Name/Local", json!(1)),
        ("resolve", "/result/nodes/5/kind/Iter/id", json!(0)),
        (
            "typecheck",
            "/result/nodes/7/kind/operation/Local",
            json!(0),
        ),
        ("typecheck", "/result/nodes/5/kind/ty", json!("Number")),
        (
            "lower",
            "/result/functions/0/inputs/1/1/Data/0",
            json!("Number"),
        ),
    ] {
        let mut d = c.run("compile", src, phase, "", 0)?;
        *d.pointer_mut(path).ok_or(path)? = bad;
        c.reject(&d)?;
    }
    Ok(())
}

#[test]
fn resolved_prelude_names_must_not_bypass_visible_locals() -> Result {
    let c = Case::new();
    for name in ["range", "print", "debug", "readLine"] {
        for source in [
            format!("for({name} in range(0,1)) print({name})"),
            format!("let {name} = 0 in print({name})"),
        ] {
            let parsed = c.run("compile", &source, "parser", "", 0)?;
            let mut saved = c.run("resume", &parsed.to_string(), "resolve", "", 0)?;
            let result = c.run("resume", &saved.to_string(), "execute", "", 0)?;
            assert_eq!(result["result"]["stdout"], "0\n");

            let reference = saved["result"]["nodes"]
                .as_array_mut()
                .ok_or("nodes")?
                .iter_mut()
                .find_map(|node| node.pointer_mut("/kind/Name"))
                .ok_or("name")?;
            assert_eq!(*reference, json!({"Local": 0}));
            *reference = json!(format!("Prelude.{name}"));
            c.reject(&saved)?;
        }
        // Outside the loop the bare Prelude name resolves, then needs a call.
        let source = format!("{{for({name} in range(0,1)) {name}; {name}}}");
        let saved = c.run("compile", &source, "resolve", "", 0)?;
        let error = c.run("resume", &saved.to_string(), "typecheck", "", 1)?;
        assert_eq!(error["diagnostics"][0]["code"], "expected_call");
    }
    Ok(())
}

#[test]
fn for_resumes_inside_body_with_private_index_last_and_updated_state() -> Result {
    let c = Case::new();
    let src =
        "let mut n=0 in for (i in range(0,4)) {n:=n+1; if(i>0) print(readLine()! @@ n) else (); n}";
    let pending = c.run("compile", src, "evaluate", "", 0)?;
    for (input, status, consumed, output) in [
        ("a\nb\n", 1, "a\nb\n", "a 2\nb 3\n"),
        ("x\r\ny\nz\nextra\n", 0, "x\r\ny\nz\n", "x 2\ny 3\nz 4\n"),
    ] {
        let d = c.run("resume", &pending.to_string(), "execute", input, status)?;
        assert_eq!(d, c.run("compile", src, "execute", input, status)?);
        assert_eq!(d["result"]["stdout"], output);
        assert_eq!(d["result"]["stdin"], consumed);
        if status == 1 {
            let at = src.find('!').ok_or("extract")?;
            assert_eq!(d["diagnostics"][0]["code"], "empty_option");
            assert_eq!(d["diagnostics"][0]["span"], json!([at, at + 1]));
        } else {
            assert_eq!(d["result"]["value"]["values"][0]["Number"]["integer"], "4");
        }
    }
    for (key, bad) in [
        ("Index", json!({"Index":{"integer":"-1"}})),
        ("Index", json!({"Index":{"integer":"01"}})),
        ("Index", json!({"Number":{"integer":"1"}})),
        (
            "Range",
            json!({"Range":[{"integer":"0"},{"integer":"4"},{"integer":"0"}]}),
        ),
        (
            "Range",
            json!({"Range":[{"binary64":"7ff0000000000000"},{"integer":"4"},{"integer":"1"}]}),
        ),
        ("Range", json!({"Range":[{"integer":"0"},{"integer":"4"}]})),
    ] {
        let mut doc = pending.clone();
        let slot = doc["result"]["action"]["values"]
            .as_array_mut()
            .ok_or("values")?
            .iter_mut()
            .find(|v| v.get(key).is_some())
            .ok_or("capture")?;
        if key == "Index" {
            assert_eq!(slot[key], json!({"integer":"1"}));
        }
        *slot = bad;
        c.reject(&doc)?;
    }
    Ok(())
}
