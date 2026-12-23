use crate::{
    Diagnostic, Span,
    context::Signatures,
    lexer::{Kind, Token},
    parser::{Annotation, Form, Module, Syntax},
};
use num_bigint::BigInt;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Program {
    source: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) functions: Vec<Function>,
    pub(crate) root: Box<Expr>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Function {
    name: String,
    span: Span,
    site: Span,
    pub parameters: Vec<Parameter>,
    result: Type,
    pub body: Expr,
}

#[derive(Debug, Serialize)]
pub(crate) struct Parameter {
    name: String,
    site: Span,
    slot: usize,
    #[serde(rename = "type")]
    ty: Type,
}

impl Program {
    pub fn result_type(&self) -> Type {
        self.root.ty.clone()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Type {
    Number,
    Int,
    String,
    Boolean,
    Unit,
    Line,
    Range,
    Conversion,
    Division,
    SteppedRange,
    ConversionError,
    DivisionByZero,
    ZeroStep,
    Union(Vec<Type>),
}

impl Serialize for Type {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Conversion => f.write_str("Result<Int, ConversionError>"),
            Self::Division => f.write_str("Result<Int, DivisionByZero>"),
            Self::SteppedRange => f.write_str("Result<Range, ZeroStep>"),
            Self::Line => f.write_str("Option<String>"),
            Self::Union(types) => {
                for (i, ty) in types.iter().enumerate() {
                    if i != 0 {
                        f.write_str(" | ")?;
                    }
                    ty.fmt(f)?;
                }
                Ok(())
            }
            _ => write!(f, "{self:?}"),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Capability {
    Equality,
    Ordering,
    Printing,
}

impl Type {
    pub(crate) const CONCRETE: [Type; 13] = {
        use Type::*;
        [
            Number,
            Int,
            String,
            Boolean,
            Unit,
            Line,
            Range,
            Conversion,
            Division,
            SteppedRange,
            ConversionError,
            DivisionByZero,
            ZeroStep,
        ]
    };

    pub(crate) fn accepts(&self, source: &Type) -> bool {
        match (self, source) {
            (_, Self::Union(types)) => types.iter().all(|t| self.accepts(t)),
            (Self::Union(types), _) => types.contains(source),
            _ => self == source,
        }
    }

    pub(crate) fn join(&self, other: &Type) -> Type {
        if self.accepts(other) {
            return self.clone();
        }
        if other.accepts(self) {
            return other.clone();
        }
        let mut members = Vec::new();
        for ty in [self, other] {
            match ty {
                Self::Union(types) => members.extend_from_slice(types),
                _ => members.push(ty.clone()),
            }
        }
        members.sort();
        members.dedup();
        Self::Union(members)
    }

    fn supports(&self, capability: Capability) -> bool {
        use Capability::*;
        match self {
            Self::Number | Self::Int | Self::String => {
                matches!(capability, Equality | Ordering | Printing)
            }
            Self::Boolean | Self::Unit => matches!(capability, Equality | Printing),
            Self::Line => capability == Equality,
            Self::ConversionError
            | Self::DivisionByZero
            | Self::ZeroStep
            | Self::Range
            | Self::Conversion
            | Self::Division
            | Self::SteppedRange => capability == Printing,
            // A mixed pair cannot satisfy the same-type comparison rule.
            Self::Union(types) => {
                capability == Printing && types.iter().all(|t| t.supports(Printing))
            }
        }
    }
}

#[derive(Debug, Serialize)]
pub struct OperandError {
    pub expected: Expected,
    pub actual: Vec<Operand>,
}

#[derive(Debug, Serialize)]
pub struct Expected {
    pub types: Vec<Type>,
    pub same_type: bool,
}

#[derive(Debug, Serialize)]
pub struct Operand {
    #[serde(rename = "type")]
    pub ty: Type,
    pub span: Span,
}

impl Expected {
    fn exact(ty: Type, count: usize) -> Self {
        Self {
            types: vec![ty],
            same_type: count > 1,
        }
    }

    pub(crate) fn for_capability(capability: Capability) -> Self {
        Self {
            types: Type::CONCRETE
                .into_iter()
                .filter(|ty| ty.supports(capability))
                .collect(),
            same_type: capability != Capability::Printing,
        }
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct Expr {
    pub span: Span,
    pub site: Span,
    #[serde(rename = "type")]
    pub ty: Type,
    #[serde(flatten)]
    pub op: Op,
    pub children: Vec<Expr>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Op {
    Number {
        #[serde(serialize_with = "serialize_number")]
        value: f64,
    },
    Int {
        #[serde(serialize_with = "serialize_int")]
        value: BigInt,
    },
    Text {
        value: String,
    },
    Boolean {
        value: bool,
    },
    Unit,
    Group,
    Block,
    Let,
    Bind {
        name: String,
        slot: usize,
        mutable: bool,
        annotation: Option<Type>,
        #[serde(skip_serializing_if = "Option::is_none")]
        replaces: Option<usize>,
    },
    Variable {
        name: String,
        slot: usize,
        mutable: bool,
    },
    Assign,
    Conditional,
    Match {
        arms: Vec<Arm>,
    },
    While,
    For {
        name: String,
        slot: usize,
        binding: Span,
    },
    Not,
    And,
    Or,
    Negate,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Power,
    Concat,
    ConcatSpace,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Call {
        builtin: Builtin,
    },
    Invoke {
        name: String,
        function: usize,
    },
    Extract {
        expression: String,
    },
}

#[derive(Debug, Serialize)]
pub(crate) struct Arm {
    pub pattern: crate::pattern::CheckedPattern,
    arrow: Span,
    pub guard: Option<Expr>,
    pub body: Expr,
}

pub(crate) fn serialize_int<S: serde::Serializer>(n: &BigInt, s: S) -> Result<S::Ok, S::Error> {
    s.collect_str(n)
}

pub(crate) fn serialize_number<S: serde::Serializer>(n: &f64, s: S) -> Result<S::Ok, S::Error> {
    if n.is_infinite() {
        s.serialize_str(if n.is_sign_negative() {
            "-Infinity"
        } else {
            "Infinity"
        })
    } else {
        s.serialize_f64(*n)
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "name", rename_all = "camelCase")]
pub(crate) enum Builtin {
    Print,
    Debug {
        expression: String,
    },
    ReadLine,
    Range,
    Div,
    #[serde(rename = "Number")]
    Number,
    #[serde(rename = "Int")]
    Int,
}

pub(crate) fn annotation(t: &Annotation) -> Result<Type, Diagnostic> {
    Ok(match (t.name, t.arguments.as_slice()) {
        ("Option", ["String"]) => Type::Line,
        ("Result", ["Int", "ConversionError"]) => Type::Conversion,
        ("Result", ["Int", "DivisionByZero"]) => Type::Division,
        ("Result", ["Range", "ZeroStep"]) => Type::SteppedRange,
        ("ConversionError", []) => Type::ConversionError,
        ("DivisionByZero", []) => Type::DivisionByZero,
        ("ZeroStep", []) => Type::ZeroStep,
        ("Number", []) => Type::Number,
        ("Int", []) => Type::Int,
        ("Range", []) => Type::Range,
        ("String", []) => Type::String,
        ("Boolean", []) => Type::Boolean,
        ("Unit", []) => Type::Unit,
        _ => {
            return Err(t
                .span
                .error("check", "unknown_type", format!("unknown type {}", t.name)));
        }
    })
}

pub fn verify(source: &str, tokens: &[Token], module: Module) -> Result<Program, Diagnostic> {
    let signatures = crate::context::infer(&module)?;
    let mut functions = Vec::new();
    for (decl, signature) in module.functions.into_iter().zip(&signatures.entries) {
        let mut locals = Vec::new();
        let mut parameters = Vec::new();
        for (slot, (param, ty)) in decl.params.iter().zip(&signature.params).enumerate() {
            let ty = ty.clone().ok_or_else(|| {
                param.name.span.error(
                    "check",
                    "ambiguous_parameter",
                    format!("parameter {} needs a type annotation", param.name.text),
                )
            })?;
            locals.push(Local {
                name: param.name.text,
                ty: ty.clone(),
                mutable: false,
            });
            parameters.push(Parameter {
                name: param.name.text.into(),
                site: param.name.span,
                slot,
                ty,
            });
        }
        let body = check(tokens, decl.body, &mut locals, &signatures)?;
        let result = signature.result.clone().unwrap_or_else(|| body.ty.clone());
        if !result.accepts(&body.ty) {
            return Err(require_type(&body, result, "incompatible function result"));
        }
        functions.push(Function {
            name: decl.name.text.into(),
            span: decl.span,
            site: decl.name.span,
            parameters,
            result,
            body,
        });
    }
    let root = Box::new(check(tokens, module.root, &mut Vec::new(), &signatures)?);
    if let Some(d) = signatures.conflict {
        return Err(d);
    }
    Ok(Program {
        source: source.into(),
        functions,
        root,
    })
}

// Gaps between tokens contain only comments and whitespace.
fn spelling(tokens: &[Token], span: Span) -> String {
    let mut result = String::new();
    let mut end = span.start.offset;
    let first = tokens.partition_point(|t| t.span.start.offset < end);
    for token in &tokens[first..] {
        if token.span.start.offset >= span.end.offset {
            break;
        }
        if token.span.start.offset > end {
            result.push(' ');
        }
        result.push_str(token.text);
        end = token.span.end.offset;
    }
    result
}

struct Local<'a> {
    name: &'a str,
    ty: Type,
    mutable: bool,
}

fn check<'a>(
    tokens: &[Token],
    node: Syntax<'a>,
    locals: &mut Vec<Local<'a>>,
    signatures: &Signatures,
) -> Result<Expr, Diagnostic> {
    // Visit initializers in order. A binding enters scope after its child.
    let base = locals.len();
    let mut children = node
        .children
        .into_iter()
        .enumerate()
        .map(|(index, child)| {
            if index == 1
                && let Form::For(name) = node.form
            {
                locals.push(Local {
                    name: name.text,
                    ty: Type::Int,
                    mutable: false,
                });
            }
            check(tokens, child, locals, signatures)
        })
        .collect::<Result<Vec<_>, _>>()?;
    if matches!(node.form, Form::For(_)) || node.token.text == "let" {
        locals.truncate(base);
    }
    if node.token.text == "let" {
        // Only a later binding in this list can permanently hide a slot.
        // An outer binding must survive the end of a nested let.
        let mut visible = std::collections::HashMap::new();
        for child in &mut children {
            if let Op::Bind {
                name,
                slot,
                replaces,
                ..
            } = &mut child.op
            {
                *replaces = visible.insert(name.as_str(), *slot);
            }
        }
    }
    let (ty, op) = if signatures.exact.contains(&node.token.span.start.offset) {
        let value = node.token.text.parse::<BigInt>().map_err(|_| {
            node.span
                .error("check", "invalid_number", "invalid integer")
        })?;
        (Type::Int, Op::Int { value })
    } else {
        resolve(
            tokens, node.token, node.form, node.span, &children, locals, signatures,
        )?
    };
    Ok(Expr {
        span: node.span,
        site: node.token.span,
        ty,
        op,
        children,
    })
}

fn check_condition(condition: &Expr) -> Result<(), Diagnostic> {
    if condition.ty == Type::Boolean {
        return Ok(());
    }
    Err(require_type(
        condition,
        Type::Boolean,
        "expected a Boolean condition",
    ))
}

fn require_type(child: &Expr, ty: Type, message: &str) -> Diagnostic {
    mismatch(child.span, child.span, child.ty.clone(), ty, message)
}

pub(crate) fn mismatch(
    site: Span,
    span: Span,
    actual: Type,
    expected: Type,
    message: &str,
) -> Diagnostic {
    let mut d = site.error("check", "operand_type", message);
    d.operands = Some(Box::new(OperandError {
        expected: Expected::exact(expected, 1),
        actual: vec![Operand { ty: actual, span }],
    }));
    d
}

fn resolve<'a>(
    tokens: &[Token],
    token: &'a Token<'a>,
    form: Form<'a>,
    span: Span,
    children: &[Expr],
    locals: &mut Vec<Local<'a>>,
    signatures: &Signatures,
) -> Result<(Type, Op), Diagnostic> {
    use Type::*;
    let text = token.text;
    let site = token.span;
    let invalid = |description: &str, expected: Expected| {
        let found = children
            .iter()
            .map(|e| e.ty.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let mut diagnostic = site.error(
            "check",
            "operand_type",
            format!("{text} requires {description}, found {found}"),
        );
        diagnostic.operands = Some(Box::new(OperandError {
            expected,
            actual: children
                .iter()
                .map(|e| Operand {
                    ty: e.ty.clone(),
                    span: e.span,
                })
                .collect(),
        }));
        diagnostic
    };
    let args = children;
    let arity = |count: usize| {
        site.error(
            "check",
            "arity",
            format!("{text} expects {count} argument(s)"),
        )
    };
    let unary = || match args {
        [child] => Ok(child),
        _ => Err(arity(1)),
    };
    let printable = || {
        let child = unary()?;
        if !child.ty.supports(Capability::Printing) {
            return Err(invalid(
                "a printable value",
                Expected::for_capability(Capability::Printing),
            ));
        }
        Ok(child)
    };
    let (ty, op) = match form {
        Form::Match(arms) => {
            let subject = unary()?;
            let mut coverage = crate::pattern::Coverage::default();
            let mut verified = Vec::new();
            let mut result: Option<Type> = None;
            for arm in arms {
                let base = locals.len();
                let pattern = arm.pattern.check(&subject.ty, base)?;
                if !coverage.add(&pattern, arm.guard.is_some()) {
                    return Err(arm.pattern.span.error(
                        "check",
                        "unreachable_arm",
                        "earlier patterns cover this arm",
                    ));
                }
                if let Some((name, Some(ty))) = arm.pattern.bound(Some(subject.ty.clone())) {
                    locals.push(Local {
                        name,
                        ty,
                        mutable: false,
                    });
                }
                let guard = arm
                    .guard
                    .map(|g| check(tokens, g, locals, signatures))
                    .transpose()?;
                if let Some(g) = &guard {
                    check_condition(g)?;
                }
                let body = check(tokens, arm.body, locals, signatures)?;
                locals.truncate(base);
                result = Some(result.map_or_else(|| body.ty.clone(), |ty| ty.join(&body.ty)));
                verified.push(Arm {
                    pattern,
                    arrow: arm.arrow,
                    guard,
                    body,
                });
            }
            let missing = || {
                site.error(
                    "check",
                    "non_exhaustive_match",
                    format!("patterns do not cover {}", subject.ty),
                )
            };
            if !coverage.complete(&subject.ty) {
                return Err(missing());
            }
            (result.ok_or_else(missing)?, Op::Match { arms: verified })
        }
        Form::Binding {
            mutable,
            annotation,
        } => {
            let init = unary()?;
            let annotation = annotation.as_ref().map(self::annotation).transpose()?;
            let ty = annotation.as_ref().unwrap_or(&init.ty);
            if !ty.accepts(&init.ty) {
                return Err(invalid(
                    "a compatible initializer",
                    Expected::exact(ty.clone(), 1),
                ));
            }
            let slot = locals.len();
            locals.push(Local {
                name: text,
                mutable,
                ty: ty.clone(),
            });
            (
                ty.clone(),
                Op::Bind {
                    name: text.into(),
                    slot,
                    mutable,
                    annotation,
                    replaces: None,
                },
            )
        }
        Form::For(name) => {
            let [source, body] = args else {
                return Err(arity(2));
            };
            if source.ty != Range {
                return Err(require_type(
                    source,
                    Range,
                    "expected a Range as the loop source",
                ));
            }
            (
                body.ty.join(&Unit),
                Op::For {
                    name: name.text.into(),
                    slot: locals.len(),
                    binding: name.span,
                },
            )
        }
        Form::Variable => {
            let Some((slot, local)) = locals
                .iter()
                .enumerate()
                .rev()
                .find(|(_, l)| l.name == text)
            else {
                return Err(site.error(
                    "check",
                    "unknown_variable",
                    format!("unknown variable {text}"),
                ));
            };
            (
                local.ty.clone(),
                Op::Variable {
                    name: text.into(),
                    slot,
                    mutable: local.mutable,
                },
            )
        }
        Form::Not => {
            if unary()?.ty != Boolean {
                return Err(invalid("a Boolean", Expected::exact(Boolean, 1)));
            }
            (Boolean, Op::Not)
        }
        Form::Plain => match text {
            "let" => (children.last().map_or(Unit, |e| e.ty.clone()), Op::Let),
            ":=" => {
                let [target, value] = args else {
                    return Err(arity(2));
                };
                match target.op {
                    Op::Variable { mutable: true, .. } => {}
                    Op::Variable { .. } => {
                        return Err(target.span.error(
                            "check",
                            "read_only",
                            "cannot assign to a read-only variable",
                        ));
                    }
                    _ => {
                        return Err(target.span.error(
                            "check",
                            "invalid_target",
                            "expected a variable",
                        ));
                    }
                }
                if !target.ty.accepts(&value.ty) {
                    return Err(invalid(
                        "a value compatible with the variable",
                        Expected::exact(target.ty.clone(), 1),
                    ));
                }
                (target.ty.clone(), Op::Assign)
            }
            "&" | "|" => {
                if children.iter().any(|e| e.ty != Boolean) {
                    return Err(invalid("Boolean operands", Expected::exact(Boolean, 2)));
                }
                (Boolean, if text == "&" { Op::And } else { Op::Or })
            }
            "while" => {
                let [condition, body] = args else {
                    return Err(arity(2));
                };
                check_condition(condition)?;
                (body.ty.join(&Unit), Op::While)
            }
            "if" => {
                let Some((fallback, branches)) = args.split_last() else {
                    return Err(arity(3));
                };
                let (pairs, remainder) = branches.as_chunks::<2>();
                if pairs.is_empty() || !remainder.is_empty() {
                    return Err(site.error(
                        "check",
                        "arity",
                        "expected condition and branch pairs before else",
                    ));
                }
                let mut ty = fallback.ty.clone();
                for [condition, body] in pairs {
                    check_condition(condition)?;
                    ty = ty.join(&body.ty);
                }
                (ty, Op::Conditional)
            }
            "(" if children.is_empty() => (Unit, Op::Unit),
            "(" => (unary()?.ty.clone(), Op::Group),
            "{" => (children.last().map_or(Unit, |e| e.ty.clone()), Op::Block),
            "true" | "false" => (
                Boolean,
                Op::Boolean {
                    value: text == "true",
                },
            ),
            "!" => {
                let ty = match unary()?.ty {
                    Line => String,
                    Division | Conversion => Int,
                    SteppedRange => Range,
                    _ => {
                        return Err(invalid(
                            "an Option or Result",
                            Expected {
                                types: vec![Line, Conversion, Division, SteppedRange],
                                same_type: false,
                            },
                        ));
                    }
                };
                (
                    ty,
                    Op::Extract {
                        expression: spelling(tokens, span),
                    },
                )
            }
            "+" | "-" | "*" | "/" | "%" | "^" => {
                let number_only = matches!(text, "/" | "^");
                let ty = if args.iter().all(|e| e.ty == Number) {
                    Number
                } else if number_only {
                    return Err(invalid("Number operands", Expected::exact(Number, 2)));
                } else if args.iter().all(|e| e.ty == Int) {
                    if text == "%" { Division } else { Int }
                } else {
                    return Err(invalid(
                        "matching numeric operands",
                        Expected {
                            types: vec![Number, Int],
                            same_type: args.len() > 1,
                        },
                    ));
                };
                let op = match text {
                    "+" => Op::Add,
                    "-" if children.len() == 1 => Op::Negate,
                    "-" => Op::Subtract,
                    "*" => Op::Multiply,
                    "/" => Op::Divide,
                    "%" => Op::Remainder,
                    _ => Op::Power,
                };
                (ty, op)
            }
            "@" | "@@" => {
                if children
                    .iter()
                    .any(|e| !e.ty.supports(Capability::Printing))
                {
                    return Err(invalid(
                        "printable operands",
                        Expected::for_capability(Capability::Printing),
                    ));
                }
                (
                    String,
                    if text == "@" {
                        Op::Concat
                    } else {
                        Op::ConcatSpace
                    },
                )
            }
            "==" | "!=" | "<" | "<=" | ">" | ">=" => {
                let [left, right] = args else {
                    return Err(arity(2));
                };
                let (capability, description) = if matches!(text, "==" | "!=") {
                    (Capability::Equality, "equatable operands of the same type")
                } else {
                    (Capability::Ordering, "two Numbers, two Ints or two Strings")
                };
                if left.ty != right.ty || !left.ty.supports(capability) {
                    return Err(invalid(description, Expected::for_capability(capability)));
                }
                (
                    Boolean,
                    match text {
                        "==" => Op::Equal,
                        "!=" => Op::NotEqual,
                        "<" => Op::Less,
                        "<=" => Op::LessEqual,
                        ">" => Op::Greater,
                        _ => Op::GreaterEqual,
                    },
                )
            }
            _ => match &token.kind {
                Kind::Number(n) => (Number, Op::Number { value: *n }),
                Kind::Text(s) => (String, Op::Text { value: s.clone() }),
                Kind::Name(name) => {
                    if let Some(&function) = signatures.names.get(name) {
                        let signature = &signatures.entries[function];
                        if args.len() != signature.params.len() {
                            return Err(arity(signature.params.len()));
                        }
                        for (arg, param) in args.iter().zip(&signature.params) {
                            if let Some(ty) = param
                                && !ty.accepts(&arg.ty)
                            {
                                return Err(mismatch(
                                    site,
                                    arg.span,
                                    arg.ty.clone(),
                                    ty.clone(),
                                    "incompatible argument",
                                ));
                            }
                        }
                        let result = signature.result.clone().ok_or_else(|| {
                            site.error(
                                "check",
                                "unknown_result",
                                format!("{name} needs a result annotation"),
                            )
                        })?;
                        return Ok((
                            result,
                            Op::Invoke {
                                name: text.into(),
                                function,
                            },
                        ));
                    }
                    let (ty, builtin) = match *name {
                        "range" | "div" | "Int" | "Number" => {
                            let (count, input, result, builtin) = match *name {
                                "range" => match args.len() {
                                    2 => (2, Int, Range, Builtin::Range),
                                    3 => (3, Int, SteppedRange, Builtin::Range),
                                    _ => {
                                        return Err(site.error(
                                            "check",
                                            "arity",
                                            "range expects two or three arguments",
                                        ));
                                    }
                                },
                                "div" => (2, Int, Division, Builtin::Div),
                                "Int" => (1, Number, Conversion, Builtin::Int),
                                _ => (1, Int, Number, Builtin::Number),
                            };
                            if args.len() != count {
                                return Err(arity(count));
                            }
                            if args.iter().any(|e| e.ty != input) {
                                return Err(invalid(
                                    &format!("{input} operands"),
                                    Expected::exact(input, count),
                                ));
                            }
                            (result, builtin)
                        }
                        "readLine" => {
                            if !args.is_empty() {
                                return Err(arity(0));
                            }
                            (Line, Builtin::ReadLine)
                        }
                        "print" => {
                            printable()?;
                            (Unit, Builtin::Print)
                        }
                        "debug" => {
                            let child = printable()?;
                            (
                                child.ty.clone(),
                                Builtin::Debug {
                                    expression: spelling(tokens, child.span),
                                },
                            )
                        }
                        _ => {
                            return Err(site.error(
                                "check",
                                "unknown_function",
                                format!("unknown function {name}"),
                            ));
                        }
                    };
                    (ty, Op::Call { builtin })
                }
                _ => unreachable!("parser only constructs expressions"),
            },
        },
    };
    Ok((ty, op))
}
