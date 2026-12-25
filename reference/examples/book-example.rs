//! Test transport for Scriptorium. Program diagnostics are separate from program stderr.
use hulk_reference::{compile, run};
use serde::Deserialize;
use serde_json::json;
use std::io::{self, Write};

#[derive(Deserialize)]
struct Request {
    source: String,
    stdin: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let request: Request = serde_json::from_reader(io::stdin().lock())?;
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut response = match compile(&request.source) {
        Err(d) if d.phase == "tool" => return Err(d.into()),
        Err(d) => json!({"status":"rejected","phase":d.phase,"error":d.code}),
        Ok(p) => match run(&p, &mut request.stdin.as_bytes(), &mut out, &mut err) {
            Ok(value) => json!({"status":"ok","type":p.result_type(),"value":value.to_string()}),
            Err(d) if d.phase == "tool" => return Err(d.into()),
            Err(d) => json!({"status":"failed","type":p.result_type(),"error":d.code}),
        },
    };
    response["stdout"] = String::from_utf8(out)?.into();
    response["stderr"] = String::from_utf8(err)?.into();
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{response}")?;
    stdout.flush()?;
    Ok(())
}
