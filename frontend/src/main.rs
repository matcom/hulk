use hulk_core::ExecutionError;
use std::{
    env, fs,
    io::{self, Write},
    process::ExitCode,
};

fn run(path: &str, execute: bool) -> Result<(), String> {
    let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let program = hulk_frontend::compile(&source).map_err(|e| {
        let (line, column) = hulk_frontend::location(&source, e.offset);
        format!("{line}:{column}: {} {}", e.phase, e.code)
    })?;
    if execute {
        program
            .execute(
                &mut io::stdin().lock(),
                &mut io::stdout(),
                &mut io::stderr(),
            )
            .map_err(|e| match e {
                ExecutionError::Numeric(e) => format!("tool resource_limit: {e}"),
                ExecutionError::Static(reason) => format!("core: {reason}"),
                ExecutionError::Failure(message) => message,
                ExecutionError::Device(error) => format!("runtime: {error}"),
            })?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().collect();
    match args.as_slice() {
        [_, command, path, flag, until]
            if matches!(command.as_str(), "compile" | "resume") && flag == "--until" =>
        {
            let result = fs::read_to_string(path)
                .map_err(|e| e.to_string())
                .and_then(|data| {
                    hulk_frontend::inspect(
                        path,
                        data,
                        command == "resume",
                        until,
                        &mut io::stdin().lock(),
                        io::stdout().lock(),
                    )
                });
            match result {
                Ok(true) => ExitCode::SUCCESS,
                Ok(false) => ExitCode::FAILURE,
                Err(e) => {
                    let _ = writeln!(io::stderr(), "{path}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        [_, command, path] if matches!(command.as_str(), "run" | "check") => {
            match run(path, command == "run") {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    let _ = writeln!(io::stderr(), "{path}:{e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            let _ = writeln!(
                io::stderr(),
                "usage: hulk (check|run) FILE.hulk | hulk (compile|resume) FILE --until PHASE"
            );
            ExitCode::from(2)
        }
    }
}
