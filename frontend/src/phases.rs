//! Appendix C. Only the requested boundary is serialized in an ordinary run.
use crate::{
    Error, Span,
    check::{self, Resolved, Typed},
    ir::{Checked, Lowered},
    lex::{self, Tokens},
    parse::{self, Syntax, Tree},
    translate,
};
use hulk_core::{ExecutionError, Snapshot, Type};
use serde::{Deserialize, Serialize};
use std::io::{self, BufRead, Read, Write};

#[derive(Serialize, Deserialize)]
struct Source {
    file: String,
    text: String,
}

#[derive(Serialize, Deserialize)]
struct Diagnostic {
    phase: String,
    code: String,
    message: String,
    span: Span,
}

#[derive(Serialize, Deserialize)]
struct Document {
    version: u32,
    source: Source,
    diagnostics: Vec<Diagnostic>,
    #[serde(flatten)]
    stage: Stage,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "phase", content = "result", rename_all = "lowercase")]
enum Stage {
    Lexer(Tokens),
    Parser(Tree<Syntax>),
    Resolve(Resolved),
    Typecheck(Tree<Typed>),
    Lower(Lowered),
    Corecheck(Checked),
    Evaluate(Pending),
    Execute(Observation),
}

#[derive(Serialize, Deserialize)]
struct Pending {
    checked: Checked,
    action: Snapshot,
}

#[derive(Serialize, Deserialize)]
struct Observation {
    #[serde(rename = "type")]
    ty: Type,
    value: Option<Snapshot>,
    stdin: String,
    stdout: String,
    stderr: String,
    failure: Option<String>,
    #[serde(skip)]
    site: Span,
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
impl Stage {
    fn index(&self) -> usize {
        match self {
            Self::Lexer(_) => 0,
            Self::Parser(_) => 1,
            Self::Resolve(_) => 2,
            Self::Typecheck(_) => 3,
            Self::Lower(_) => 4,
            Self::Corecheck(_) => 5,
            Self::Evaluate(_) => 6,
            Self::Execute(_) => 7,
        }
    }
}

fn valid_span(text: &str, [a, b]: Span) -> bool {
    a <= b && text.get(a..b).is_some()
}
fn valid_tree<T>(tree: &Tree<T>, text: &str, extraction: impl Fn(&T) -> bool) -> bool {
    let mut stack = vec![];
    for (id, node) in tree.nodes.iter().enumerate() {
        let Some(start) = stack.len().checked_sub(node.children.len()) else {
            return false;
        };
        if stack[start..] != node.children
            || !valid_span(text, node.span)
            || !valid_span(text, node.site)
            || node.span[0] > node.site[0]
            || node.span[1] < node.site[1]
        {
            return false;
        }
        let mut end = node.span[0];
        for &child in &node.children {
            let [a, b] = tree.nodes[child].span;
            if a < end || b > node.span[1] {
                return false;
            }
            end = b;
        }
        if extraction(&node.kind)
            && (node.children.len() != 1
                || text.get(node.site[0]..node.site[1]) != Some("!")
                || end > node.site[0])
        {
            return false;
        }
        stack.truncate(start);
        stack.push(id);
    }
    stack.len() == 1
}
impl Document {
    fn valid(&self) -> bool {
        if self.version != 1 || !self.diagnostics.is_empty() {
            return false;
        }
        let text = &self.source.text;
        let core = |c: &Lowered| {
            !c.terms.is_empty()
                && c.valid_sites(text)
                && c.terms.iter().all(|t| valid_span(text, t.origin))
        };
        match &self.stage {
            Stage::Lexer(t) => {
                let Some((eof, rest)) = t.tokens.split_last() else {
                    return false;
                };
                eof.kind == lex::Kind::Eof
                    && eof.lexeme.is_empty()
                    && eof.span == [text.len(); 2]
                    && eof.value.is_none()
                    && rest
                        .windows(2)
                        .all(|pair| pair[0].span[1] <= pair[1].span[0])
                    && rest.iter().all(|t| {
                        !t.lexeme.is_empty()
                            && t.kind != lex::Kind::Eof
                            && text.get(t.span[0]..t.span[1]) == Some(t.lexeme.as_str())
                            && matches!(
                                (&t.kind, &t.value),
                                (lex::Kind::Number, Some(lex::Literal::Number { .. }))
                                    | (lex::Kind::Boolean, Some(lex::Literal::Boolean(_)))
                                    | (lex::Kind::String, Some(lex::Literal::Text(_)))
                                    | (
                                        lex::Kind::Operator
                                            | lex::Kind::Punctuation
                                            | lex::Kind::Identifier,
                                        None
                                    )
                            )
                    })
            }
            Stage::Parser(t) => valid_tree(t, text, |n| matches!(n, Syntax::Extract(_))),
            Stage::Resolve(t) => valid_tree(t, text, |n| matches!(n, Syntax::Extract(_))),
            Stage::Typecheck(t) => {
                valid_tree(t, text, |n| {
                    matches!(n.operation, check::Operation::Extract(_))
                }) && check::valid_types(t)
            }
            Stage::Lower(c) => core(c),
            Stage::Corecheck(c) => core(&c.core),
            Stage::Evaluate(p) => core(&p.checked.core),
            Stage::Execute(_) => false,
        }
    }
}

fn next(stage: Stage, text: &str, input: &mut dyn BufRead) -> crate::Result<Stage> {
    use Stage::*;
    Ok(match stage {
        Lexer(t) => Parser(parse::parse(t)?),
        Parser(t) => Resolve(check::resolve(t)?),
        Resolve(t) => Typecheck(check::typecheck(t)?),
        Typecheck(t) => Lower(translate::lower(text, t)?),
        Lower(core) => Corecheck(core.verify()?),
        Corecheck(checked) => {
            let action = checked
                .program
                .pending()
                .map_err(|_| Error::core(0, "invalid_action"))?;
            Evaluate(Pending { checked, action })
        }
        Evaluate(p) => Execute(execute(p, input)?),
        Execute(_) => return Err(Error::core(0, "invalid_phase")),
    })
}

// Record only reads requested by the program, including original line endings.
struct Recording<'a> {
    input: &'a mut dyn BufRead,
    consumed: String,
}
impl Read for Recording<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.input.read(buf)
    }
}
impl BufRead for Recording<'_> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        self.input.fill_buf()
    }
    fn consume(&mut self, n: usize) {
        self.input.consume(n)
    }
    fn read_line(&mut self, s: &mut String) -> io::Result<usize> {
        let start = s.len();
        let n = self.input.read_line(s)?;
        self.consumed.push_str(&s[start..]);
        Ok(n)
    }
}

fn execute(p: Pending, input: &mut dyn BufRead) -> crate::Result<Observation> {
    let program = p.checked.program;
    let bad = Error::core(0, "invalid_action");
    let Type::Data(_, args) = p.checked.core.entry else {
        return Err(bad);
    };
    let ty = args.into_iter().next().ok_or(bad)?;
    let mut input = Recording {
        input,
        consumed: String::new(),
    };
    let (mut out, mut err) = (vec![], vec![]);
    let (value, failure) = match program.resume(&p.action, &mut input, &mut out, &mut err) {
        Ok(v) => (Some(program.snapshot(&v).map_err(|_| bad)?), None),
        Err(ExecutionError::Failure(s)) if p.checked.core.failure_sites.contains_key(&s) => {
            (None, Some(s))
        }
        Err(ExecutionError::Failure(_)) => return Err(bad),
        Err(ExecutionError::Device(e)) => (None, Some(format!("input: {e}"))),
        Err(ExecutionError::Static(_)) => return Err(bad),
    };
    let site = failure
        .as_ref()
        .and_then(|s| p.checked.core.failure_sites.get(s))
        .copied()
        .unwrap_or_default();
    Ok(Observation {
        site,
        ty,
        value,
        failure,
        stdin: input.consumed,
        stdout: String::from_utf8(out).map_err(|_| bad)?,
        stderr: String::from_utf8(err).map_err(|_| bad)?,
    })
}

fn diagnostic(text: &str, e: Error, phase: &str) -> Diagnostic {
    let start = e.offset;
    let rest = &text[start..];
    let len = if rest.starts_with(char::is_alphabetic) {
        rest.chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .map(char::len_utf8)
            .sum()
    } else if ["==", "!=", "<=", ">=", "@@"]
        .iter()
        .any(|op| rest.starts_with(op))
    {
        2
    } else {
        rest.chars().next().map_or(0, char::len_utf8)
    };
    Diagnostic {
        phase: phase.into(),
        code: e.code.into(),
        message: match e.code {
            "operand_type" => "The operator does not accept these operand types.",
            "not_printable" => "This value has no printable representation.",
            "unknown_name" => "This name is not in scope.",
            "expected_token" if phase == "typecheck" => {
                "The number of arguments does not match the builtin."
            }
            "expected_call" => "This builtin requires a call.",
            "expected_token" => "Expected a different token.",
            "expected_expression" => "Expected an expression.",
            "invalid_escape" => "Invalid string escape.",
            "chained_comparison" => "Comparisons cannot be chained.",
            "nesting_limit" => "Expression nesting exceeds the chapter 1 limit.",
            "invalid_number" => "Malformed numeric literal.",
            "unexpected_character" => "Unexpected character.",
            "unterminated_string" => "Missing closing quote.",
            "invalid_action" => "Invalid pending action or closure reference.",
            _ => "The generated program is inconsistent with its declared type.",
        }
        .into(),
        span: [start, start + len],
    }
}

/// Return false for a reported language failure. Transport errors are separate.
pub fn inspect(
    file: &str,
    data: String,
    resume: bool,
    until: &str,
    input: &mut dyn BufRead,
    mut out: impl Write,
) -> Result<bool, String> {
    let target = PHASES
        .iter()
        .position(|&s| s == until)
        .ok_or("unknown phase")?;
    let (source, mut stage, mut i) = if resume {
        let d: Document =
            serde_json::from_str(&data).map_err(|e| format!("invalid document: {e}"))?;
        if !d.valid() || d.stage.index() >= target {
            return Err("invalid or incompatible phase document".into());
        }
        let i = d.stage.index();
        (d.source, Ok(d.stage), i)
    } else {
        let tokens = lex::tokens(&data);
        (
            Source {
                file: file.into(),
                text: data,
            },
            tokens.map(Stage::Lexer),
            0,
        )
    };
    while i < target {
        let Ok(current) = stage else {
            break;
        };
        stage = next(current, &source.text, input);
        i += 1;
    }
    let success = match stage {
        Err(e) if resume && e.phase == "core" => {
            return Err(format!("invalid phase document: {}", e.code));
        }
        Err(e) => {
            let phase = PHASES[i];
            let diag = diagnostic(&source.text, e, phase);
            let failure = serde_json::json!({"version":1,"phase":phase,"source":source,"diagnostics":[diag],"result":null});
            serde_json::to_writer(&mut out, &failure).map_err(|e| e.to_string())?;
            false
        }
        Ok(stage) => {
            let mut diagnostics = vec![];
            if let Stage::Execute(obs) = &stage
                && let Some(message) = &obs.failure
            {
                let code = if message.starts_with("input:") {
                    "input_error"
                } else {
                    "empty_option"
                };
                diagnostics.push(Diagnostic {
                    phase: "execute".into(),
                    code: code.into(),
                    message: message.clone(),
                    span: obs.site,
                });
            }
            let success = diagnostics.is_empty();
            serde_json::to_writer(
                &mut out,
                &Document {
                    version: 1,
                    source,
                    diagnostics,
                    stage,
                },
            )
            .map_err(|e| e.to_string())?;
            success
        }
    };
    writeln!(out)
        .and_then(|_| out.flush())
        .map_err(|e| e.to_string())?;
    Ok(success)
}
