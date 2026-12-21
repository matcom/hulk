use hulk_reference::{Diagnostic, Position, Program, Span, compile, run};
use serde::Serialize;
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

#[derive(Serialize)]
#[serde(untagged)]
enum Report {
    Verified {
        ok: bool,
        file: String,
        program: Program,
    },
    Rejected {
        ok: bool,
        file: String,
        diagnostics: Vec<Diagnostic>,
    },
}

fn read(path: &Path) -> Result<Program, Diagnostic> {
    let source = fs::read_to_string(path).map_err(|error| Diagnostic {
        phase: "file",
        code: "read_file",
        message: error.to_string(),
        span: Span {
            start: Position::START,
            end: Position::START,
        },
    })?;
    compile(&source)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() != 2 || (args[0] != "run" && args[0] != "compile") {
        let _ = writeln!(io::stderr().lock(), "Usage: hulk (run|compile) FILE.hulk");
        return ExitCode::from(2);
    }
    let path = Path::new(&args[1]);
    let file = path.display().to_string();
    let result = read(path);
    if args[0] == "compile" {
        let success = result.is_ok();
        let report = match result {
            Ok(program) => Report::Verified {
                ok: true,
                file,
                program,
            },
            Err(error) => Report::Rejected {
                ok: false,
                file,
                diagnostics: vec![error],
            },
        };
        let mut stdout = io::stdout().lock();
        if serde_json::to_writer(&mut stdout, &report).is_err() || stdout.flush().is_err() {
            return ExitCode::FAILURE;
        }
        return if success {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    match result.and_then(|program| {
        run(
            &program,
            &mut io::stdin().lock(),
            &mut io::stdout().lock(),
            &mut io::stderr().lock(),
        )
    }) {
        Ok(_) => ExitCode::SUCCESS,
        Err(d) => {
            let _ = writeln!(
                io::stderr().lock(),
                "{file}:{}:{}: {}[{}]: {}",
                d.span.start.line,
                d.span.start.column,
                d.phase,
                d.code,
                d.message
            );
            ExitCode::FAILURE
        }
    }
}
