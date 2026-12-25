//! Appendix B: display a prompt, then echo one line or report explicit failure.
use Expr::{Construct, Lambda, Match};
use hulk_core::{Arm, Constant, ExecutionError, Expr, Program, Type};
use std::io;

fn echo() -> Program {
    let unit = Type::named("Unit");
    let action = Type::Data("IO".into(), vec![unit.clone()]);
    let line = Type::Data("Option".into(), vec![Type::named("String")]);
    let write = |text: &str, next| {
        Construct(
            "Write".into(),
            vec![unit.clone()],
            vec![
                Expr::tag("Stdout", vec![]),
                Expr::name(text),
                Lambda(vec![], action.clone(), Box::new(next)),
            ],
        )
    };
    let done = Construct(
        "Done".into(),
        vec![unit.clone()],
        vec![Expr::tag("MkUnit", vec![])],
    );
    let select = Match(
        Box::new(Expr::name("line")),
        vec![
            Arm(
                "None".into(),
                vec![],
                Construct("Fail".into(), vec![unit.clone()], vec![Expr::name("eof")]),
            ),
            Arm("Some".into(), vec!["s".into()], write("s", done)),
        ],
    );
    let read = Construct(
        "Read".into(),
        vec![unit.clone()],
        vec![Lambda(
            vec![("line".into(), line)],
            action.clone(),
            Box::new(select),
        )],
    );
    Program::with_prelude(
        write("prompt", read),
        vec![
            ("prompt".into(), Constant::Text("Name?".into())),
            (
                "eof".into(),
                Constant::Text("Unexpected end of input".into()),
            ),
        ],
    )
}

fn main() -> std::process::ExitCode {
    match echo().execute(
        &mut io::stdin().lock(),
        &mut io::stdout(),
        &mut io::stderr(),
    ) {
        Ok(_) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            match e {
                ExecutionError::Static(s) | ExecutionError::Failure(s) => eprintln!("{s}"),
                ExecutionError::Numeric(e) => eprintln!("{e}"),
                ExecutionError::Device(e) => eprintln!("{e}"),
            }
            std::process::ExitCode::FAILURE
        }
    }
}

#[test]
fn lines_and_eof() {
    for (input, expected) in [
        ("Ada\r\n", "Ada"),
        ("\n", ""),
        (" x ", " x "),
        ("a\r", "a\r"),
    ] {
        let mut output = vec![];
        assert!(matches!(
            echo().execute(&mut input.as_bytes(), &mut output, &mut vec![]),
            Ok(hulk_core::Value::Tag("MkUnit", _))
        ));
        assert_eq!(output, format!("Name?\n{expected}\n").as_bytes());
    }
    let mut output = vec![];
    assert!(
        matches!(echo().execute(&mut io::empty(),&mut output,&mut vec![]),Err(ExecutionError::Failure(s)) if s=="Unexpected end of input")
    );
    assert_eq!(output, b"Name?\n");
}
