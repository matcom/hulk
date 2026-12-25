//! Appendix C. Only the requested boundary is serialized in an ordinary run.
use crate::{
    Error, Span,
    check::{self, Declaration, Operation, Resolved, Symbol, Typed},
    ir::{Checked, Lowered},
    lex::{self, Tokens},
    parse::{self, Annotation, Syntax, Tree},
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
    source_type: check::Ty,
    concrete_type: Option<check::Ty>,
    value: Option<Snapshot>,
    stdin: String,
    stdout: String,
    stderr: String,
    failure: Option<String>,
    #[serde(skip)]
    site: Span,
}

const VERSION: u32 = 7;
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
enum Role<'a> {
    Let,
    Bind(
        &'a str,
        bool,
        Option<&'a Declaration>,
        &'a Option<Annotation>,
    ),
    Name(&'a str),
    Literal(&'a lex::Literal),
    Boolean(bool),
    Text(&'a str),
    Number(&'a hulk_number::Number),
    Local(usize),
    Invalid,
    Conditional,
    While,
    Prefix(&'a str),
    Infix(&'a str),
    Extract,
    Other,
}

fn valid_tree<T>(tree: &Tree<T>, text: &str, role: impl Fn(&T) -> Role<'_>) -> bool {
    use Role::*;
    // Literal leaves occur in source order even in the postorder tree.
    // Grouping may widen the expression span, but never the token site.
    let Ok(tokens) = lex::tokens(text) else {
        return false;
    };
    let mut literals = tokens
        .tokens
        .iter()
        .filter_map(|t| t.value.as_ref().map(|value| (t.span, value)));
    // Operators occur out of source order in postorder. Consume each site
    // once. The declaration separator '=' has no expression node.
    let mut operators: std::collections::HashSet<_> = tokens
        .tokens
        .iter()
        .filter(|t| t.kind == lex::Kind::Operator && t.lexeme != "=")
        .map(|t| t.span)
        .collect();
    let mut loops: std::collections::HashMap<_, _> = tokens
        .tokens
        .iter()
        .enumerate()
        .filter(|(_, t)| t.lexeme == "while")
        .map(|(i, t)| (t.span, i))
        .collect();
    let mut locals = vec![];
    let mut next_id = 0;
    let mut heights: Vec<usize> = vec![];
    let mut stack = vec![];
    for (id, node) in tree.nodes.iter().enumerate() {
        let Some(start) = stack.len().checked_sub(node.children.len()) else {
            return false;
        };
        if stack[start..] != node.children
            || !valid_span(text, node.span)
            || !valid_span(text, node.site)
            || node.site[0] == node.site[1]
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
        let site = &text[node.site[0]..node.site[1]];
        let mut layers = 1;
        let is_bind = |i: usize| matches!(role(&tree.nodes[i].kind), Bind(..));
        let current = role(&node.kind);
        if !matches!(current, Let) && node.children.iter().any(|&i| is_bind(i)) {
            return false;
        }
        if matches!(current, Prefix(_) | Infix(_) | Extract) && !operators.remove(&node.site) {
            return false;
        }
        match current {
            Let => {
                let Some((&body, bindings)) = node.children.split_last() else {
                    return false;
                };
                if site != "let"
                    || bindings.is_empty()
                    || is_bind(body)
                    || !bindings.iter().all(|&i| is_bind(i))
                    || bindings.len() > locals.len()
                {
                    return false;
                }
                layers = bindings.len();
                locals.truncate(locals.len() - layers);
            }
            Bind(name, mutable, declaration, annotation) => {
                let [init] = node.children.as_slice() else {
                    return false;
                };
                let init_start = tree.nodes[*init].span[0];
                if name.is_empty()
                    || name != site
                    || node.site[1] > init_start
                    || declaration.is_some_and(|d| d.id != next_id)
                    || if mutable {
                        !text[node.span[0]..node.site[0]].starts_with("mut")
                    } else {
                        node.span[0] != node.site[0]
                    }
                    || annotation.as_ref().is_some_and(|a| {
                        a.span[0] < node.site[1]
                            || a.span[1] > init_start
                            || a.name.is_empty()
                            || text.get(a.span[0]..a.span[1]) != Some(&a.name)
                    })
                {
                    return false;
                }
                locals.push((name, next_id));
                next_id += 1;
            }
            Literal(_) | Boolean(_) | Text(_) | Number(_) => {
                let Some((span, expected)) = literals.next() else {
                    return false;
                };
                if !node.children.is_empty() || node.site != span {
                    return false;
                }
                match (current, expected) {
                    (Literal(value), token) if value == token => (),
                    (Boolean(value), lex::Literal::Boolean(b)) if value == *b => (),
                    (Text(value), lex::Literal::Text(t)) if value == t => (),
                    (Number(value), lex::Literal::Number { digits }) => {
                        // A numeral is unsigned even inside a negation.
                        if digits.parse::<hulk_number::Number>().as_ref() != Ok(value)
                            || (value.is_zero() && value.to_string() != "0")
                        {
                            return false;
                        }
                    }
                    _ => return false,
                }
            }
            Invalid => return false,
            Name(name) if site != name => return false,
            Local(id) => {
                if !node.children.is_empty()
                    || locals.iter().rev().find(|(n, _)| *n == site) != Some(&(site, id))
                {
                    return false;
                }
            }
            Extract if node.children.len() != 1 || site != "!" || end > node.site[0] => {
                return false;
            }
            While => {
                let [condition, body] = node.children.as_slice() else {
                    return false;
                };
                let Some(i) = loops.remove(&node.site) else {
                    return false;
                };
                let [a, b] = tree.nodes[*condition].span;
                let tokens = &tokens.tokens;
                let close = tokens.partition_point(|t| t.span[0] < b);
                let [start, end] = tree.nodes[*body].span;
                let after = tokens.partition_point(|t| t.span[0] < end);
                if tokens.get(i + 1).is_none_or(|t| t.lexeme != "(")
                    || tokens.get(i + 2).is_none_or(|t| t.span[0] != a)
                    || tokens[..close].last().is_none_or(|t| t.span[1] != b)
                    || tokens.get(close).is_none_or(|t| t.lexeme != ")")
                    || tokens
                        .get(close + 1)
                        .is_none_or(|t| t.kind == lex::Kind::Eof || t.span[0] != start)
                    || tokens[..after].last().is_none_or(|t| {
                        t.span[1] != end
                            || !(t.value.is_some()
                                || t.kind == lex::Kind::Identifier
                                || matches!(t.lexeme.as_str(), ")" | "}" | "!"))
                    })
                {
                    return false;
                }
            }
            Conditional | Prefix(_) => {
                let expected = match current {
                    Conditional if matches!(site, "if" | "elif") => 3,
                    Prefix(op) if site == op => 1,
                    _ => return false,
                };
                if node.children.len() != expected
                    || node.site[1] > tree.nodes[node.children[0]].span[0]
                {
                    return false;
                }
            }
            Infix(op) => {
                let [left, right] = node.children.as_slice() else {
                    return false;
                };
                if site != op
                    || site == "!"
                    || tree.nodes[*left].span[1] > node.site[0]
                    || node.site[1] > tree.nodes[*right].span[0]
                {
                    return false;
                }
            }
            Name(_) | Extract | Other => (),
        }
        let height = layers
            + node
                .children
                .iter()
                .map(|&i| heights[i])
                .max()
                .unwrap_or_default();
        if height > parse::LIMIT {
            return false;
        }
        heights.push(height);
        stack.truncate(start);
        stack.push(id);
    }
    stack.len() == 1
        && locals.is_empty()
        && literals.next().is_none()
        && operators.is_empty()
        && loops.is_empty()
}
impl Document {
    fn valid(&self) -> bool {
        if self.version != VERSION || !self.diagnostics.is_empty() {
            return false;
        }
        let text = &self.source.text;
        let core = |c: &Lowered| {
            !c.terms.is_empty()
                && c.valid_sites(text)
                && c.all_terms().all(|t| valid_span(text, t.origin))
        };
        match &self.stage {
            Stage::Lexer(t) => lex::tokens(text).is_ok_and(|expected| expected == *t),
            Stage::Parser(t) => valid_tree(t, text, |n| match n {
                Syntax::Name(name) | Syntax::Call { name, .. } => Role::Name(name),
                Syntax::Literal(value) => Role::Literal(value),
                Syntax::Let => Role::Let,
                Syntax::Bind {
                    declaration,
                    annotation,
                } => Role::Bind(&declaration.name, declaration.mutable, None, annotation),
                Syntax::Conditional => Role::Conditional,
                Syntax::While => Role::While,
                Syntax::Not => Role::Prefix("!"),
                Syntax::Neg => Role::Prefix("-"),
                Syntax::Binary(op) => Role::Infix(op),
                Syntax::Extract(_) => Role::Extract,
                _ => Role::Other,
            }),
            Stage::Resolve(t) => valid_tree(t, text, |n| match n {
                Syntax::Literal(value) => Role::Literal(value),
                Syntax::Let => Role::Let,
                Syntax::Bind {
                    declaration,
                    annotation,
                } => Role::Bind(
                    &declaration.name,
                    declaration.mutable,
                    Some(declaration),
                    annotation,
                ),
                Syntax::Name(Symbol::Local(id)) => Role::Local(*id),
                Syntax::Call {
                    name: Symbol::Local(_),
                    ..
                } => Role::Invalid,
                Syntax::Conditional => Role::Conditional,
                Syntax::While => Role::While,
                Syntax::Not => Role::Prefix("!"),
                Syntax::Neg => Role::Prefix("-"),
                Syntax::Binary(op) => Role::Infix(op),
                Syntax::Extract(_) => Role::Extract,
                _ => Role::Other,
            }),
            Stage::Typecheck(t) => {
                valid_tree(t, text, |n| match &n.operation {
                    Operation::Number(n) => Role::Number(n),
                    Operation::Text(t) => Role::Text(t),
                    Operation::Boolean(b) => Role::Boolean(*b),
                    Operation::Let => Role::Let,
                    Operation::Bind {
                        declaration,
                        annotation,
                    } => Role::Bind(
                        &declaration.name,
                        declaration.mutable,
                        Some(declaration),
                        annotation,
                    ),
                    Operation::Local(id) => Role::Local(*id),
                    Operation::Conditional => Role::Conditional,
                    Operation::While => Role::While,
                    Operation::Not => Role::Prefix("!"),
                    Operation::Neg => Role::Prefix("-"),
                    Operation::Arithmetic(op) => Role::Infix(op.symbol()),
                    Operation::Compare { operator, .. } => Role::Infix(operator.symbol()),
                    Operation::Concat { space } => Role::Infix(if *space { "@@" } else { "@" }),
                    Operation::Assign(_) => Role::Infix(":="),
                    Operation::And => Role::Infix("&"),
                    Operation::Or => Role::Infix("|"),
                    Operation::Extract(_) => Role::Extract,
                    _ => Role::Other,
                }) && check::valid_types(t)
            }
            Stage::Lower(c) => core(c),
            Stage::Corecheck(c) => core(&c.core),
            Stage::Evaluate(p) => core(&p.checked.core),
            Stage::Execute(_) => false,
        }
    }
}

fn action_error(error: ExecutionError) -> Error {
    match error {
        ExecutionError::Numeric(_) => Error::resource_limit(0),
        _ => Error::core(0, "invalid_action"),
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
            let action = checked.program.pending().map_err(action_error)?;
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
    let source_type = p.checked.core.source_type;
    let mut concrete_type = None;
    let (value, failure) = match program.resume(&p.action, &mut input, &mut out, &mut err) {
        Ok(v) => {
            let (member, value) = source_type.concrete(&v).ok_or(bad)?;
            concrete_type = Some(member);
            (Some(program.snapshot(value).map_err(|_| bad)?), None)
        }
        Err(ExecutionError::Failure(s)) if p.checked.core.failure_sites.contains_key(&s) => {
            (None, Some(s))
        }
        Err(ExecutionError::Failure(_)) => return Err(bad),
        Err(ExecutionError::Device(e)) => (None, Some(format!("input: {e}"))),
        Err(e) => return Err(action_error(e)),
    };
    let site = failure
        .as_ref()
        .and_then(|s| p.checked.core.failure_sites.get(s))
        .copied()
        .unwrap_or_default();
    Ok(Observation {
        site,
        source_type,
        concrete_type,
        ty,
        value,
        failure,
        stdin: input.consumed,
        stdout: String::from_utf8(out).map_err(|_| bad)?,
        stderr: String::from_utf8(err).map_err(|_| bad)?,
    })
}

fn token_len(rest: &str) -> usize {
    if rest.starts_with(lex::letter) {
        rest.chars()
            .take_while(|c| lex::name_continuation(*c))
            .map(char::len_utf8)
            .sum()
    } else if [":=", "==", "!=", "<=", ">=", "@@"]
        .iter()
        .any(|op| rest.starts_with(op))
    {
        2
    } else {
        rest.chars().next().map_or(0, char::len_utf8)
    }
}

fn diagnostic(text: &str, e: Error, phase: &str) -> Diagnostic {
    let start = e.offset;
    let end = e.end.unwrap_or_else(|| start + token_len(&text[start..]));
    Diagnostic {
        phase: phase.into(),
        code: e.code.into(),
        message: match e.code {
            "invalid_target" => "Expected a variable as the assignment destination.",
            "read_only" => "Cannot assign to a read-only variable.",
            "operand_type" => "The operator does not accept these operand types.",
            "not_printable" => "This value has no printable representation.",
            "unknown_name" => "This name is not in scope.",
            "expected_token" if phase == "typecheck" => {
                "The number of arguments does not match the builtin."
            }
            "expected_name" => "Expected an identifier.",
            "unknown_type" => "Unknown annotation type.",
            "expected_call" => "This builtin requires a call.",
            "expected_token" => "Expected a different token.",
            "expected_expression" => "Expected an expression.",
            "invalid_escape" => "Invalid string escape.",
            "chained_comparison" => "Comparisons cannot be chained.",
            "nesting_limit" => "Expression nesting exceeds the limit.",
            "invalid_number" => "Malformed numeric literal.",
            "unexpected_character" => "Unexpected character.",
            "unterminated_string" => "Missing closing quote.",
            "invalid_action" => "Invalid pending action or closure reference.",
            _ => "The generated program is inconsistent with its declared type.",
        }
        .into(),
        span: [start, end],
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
        Err(e) if e.phase == "tool" => {
            return Err(format!(
                "tool {}: {}",
                e.code,
                hulk_number::Error::ResourceLimit
            ));
        }
        Err(e) if resume && e.phase == "core" => {
            return Err(format!("invalid phase document: {}", e.code));
        }
        Err(e) => {
            let phase = PHASES[i];
            let diag = diagnostic(&source.text, e, phase);
            let failure = serde_json::json!({"version":VERSION,"phase":phase,"source":source,"diagnostics":[diag],"result":null});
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
                    version: VERSION,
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
