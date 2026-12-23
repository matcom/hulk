//! HULK reference frontend and tree interpreter.
mod check;
mod context;
mod eval;
mod lexer;
mod parser;
mod pattern;
mod solve;

pub use check::{Expected, Operand, OperandError, Program, Type};
pub use eval::{Failure, Interval, Value, run};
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
    #[serde(flatten)]
    pub operands: Option<Box<OperandError>>,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}:{}: {}[{}]: {}",
            self.span.start.line, self.span.start.column, self.phase, self.code, self.message
        )
    }
}

impl std::error::Error for Diagnostic {}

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
            operands: None,
        }
    }
}

pub fn compile(source: &str) -> Result<Program, Diagnostic> {
    let tokens = lexer::lex(source)?;
    if let Some(t) = tokens.get(65536) {
        return Err(t.span.error(
            "check",
            "inference_limit",
            "program exceeds inference input budget",
        ));
    }
    // The parser bounds expression height, but nested arms also keep
    // pattern and guard state live on each recursive compiler frame.
    stacker::maybe_grow(4 * 1024 * 1024, 8 * 1024 * 1024, || {
        let syntax = parser::parse(&tokens)?;
        check::verify(source, &tokens, syntax)
    })
}
