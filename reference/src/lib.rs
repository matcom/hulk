//! HULK reference frontend and tree interpreter.
mod check;
mod eval;
mod lexer;
mod parser;

pub use check::{Program, Type};
pub use eval::{Value, run};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Position {
    pub offset: usize,
    pub line: usize,
    pub column: usize,
}

impl Position {
    pub const START: Self = Self {
        offset: 0,
        line: 1,
        column: 1,
    };
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

#[derive(Debug, Serialize)]
pub struct Diagnostic {
    pub phase: &'static str,
    pub code: &'static str,
    pub message: String,
    pub span: Span,
}

impl Span {
    fn error(
        self,
        phase: &'static str,
        code: &'static str,
        message: impl Into<String>,
    ) -> Diagnostic {
        Diagnostic {
            phase,
            code,
            message: message.into(),
            span: self,
        }
    }
}

pub fn compile(source: &str) -> Result<Program, Diagnostic> {
    let tokens = lexer::lex(source)?;
    let syntax = parser::parse(&tokens)?;
    check::verify(source, &tokens, syntax)
}
