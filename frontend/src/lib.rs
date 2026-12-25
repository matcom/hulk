//! Translate source expressions into explicit, independently checked HULK Core.
mod check;
mod phases;
pub use phases::inspect;
mod ir;
mod lex;
type Span = [usize; 2];
mod parse;
mod translate;

use hulk_core::Program;

#[derive(Debug, Clone, Copy)]
pub struct Error {
    pub offset: usize,
    /// Exclusive UTF-8 byte offset when the diagnostic has a known range.
    pub end: Option<usize>,
    pub phase: &'static str,
    pub code: &'static str,
}

impl Error {
    fn resource_limit(offset: usize) -> Self {
        Self {
            offset,
            end: None,
            phase: "tool",
            code: "resource_limit",
        }
    }

    fn core(offset: usize, code: &'static str) -> Self {
        Self {
            offset,
            end: None,
            phase: "core",
            code,
        }
    }
    fn lex(offset: usize, code: &'static str) -> Self {
        Self {
            offset,
            end: None,
            phase: "lex",
            code,
        }
    }
    fn parse([offset, end]: Span, code: &'static str) -> Self {
        Self {
            offset,
            end: Some(end),
            phase: "parse",
            code,
        }
    }
    fn check(offset: usize, code: &'static str) -> Self {
        Self {
            offset,
            end: None,
            phase: "check",
            code,
        }
    }
}

type Result<T> = std::result::Result<T, Error>;

pub fn location(source: &str, offset: usize) -> (usize, usize) {
    let prefix = &source[..offset];
    let line = prefix.matches('\n').count() + 1;
    let column = prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1;
    (line, column)
}

pub fn compile(source: &str) -> Result<Program> {
    let root = parse::parse(lex::tokens(source)?)?;
    let typed = check::typecheck(check::resolve(root)?)?;
    Ok(translate::lower(source, typed)?
        .verify()?
        .program
        .into_program())
}
