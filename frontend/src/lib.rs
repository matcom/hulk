//! Translate chapter 1 source into explicit, independently checked HULK Core.
mod lex;
mod parse;
mod translate;

use hulk_core::Program;

#[derive(Debug, Clone, Copy)]
pub struct Error {
    pub offset: usize,
    pub phase: &'static str,
    pub code: &'static str,
}

impl Error {
    fn lex(offset: usize, code: &'static str) -> Self {
        Self {
            offset,
            phase: "lex",
            code,
        }
    }
    fn parse(offset: usize, code: &'static str) -> Self {
        Self {
            offset,
            phase: "parse",
            code,
        }
    }
    fn check(offset: usize, code: &'static str) -> Self {
        Self {
            offset,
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
    let root = parse::parse(source)?;
    translate::program(source, root)
}
