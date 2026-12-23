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
        if out.stdout.is_empty() {
            assert!(String::from_utf8_lossy(&out.stderr).contains("document"));
            return Ok(Value::Null);
        }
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
fn binary64_round_trips() -> Result {
    let case = Case::new();
    for source in ["-0", "1e999", "1/-0", "0/0", "1e-310"] {
        let direct = case.run("compile", source, "execute", "", 0)?;
        let bits = direct["result"]["value"]["values"][0]["Number"]
            .as_str()
            .ok_or("missing bits")?;
        assert_eq!(bits.len(), 16);
        if source == "-0" {
            assert_eq!(bits, "8000000000000000");
        }
        for phase in ["typecheck", "lower", "evaluate"] {
            let saved = case.run("compile", source, phase, "", 0)?;
            assert_eq!(
                direct,
                case.run("resume", &saved.to_string(), "execute", "", 0)?
            );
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
        case.run("resume", &saved.to_string(), "execute", "", 1)?;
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
