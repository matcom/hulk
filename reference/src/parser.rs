use crate::{
    Diagnostic, Span,
    lexer::{Kind, Token},
};

pub enum Form<'a> {
    Plain,
    Match(Vec<Arm<'a>>),
    Variable,
    For(&'a Token<'a>),
    Not,
    Binding {
        mutable: bool,
        annotation: Option<Annotation<'a>>,
    },
}

pub struct Annotation<'a> {
    pub name: &'a str,
    pub arguments: Vec<&'a str>,
    pub span: Span,
}

pub struct Arm<'a> {
    pub pattern: Pattern<'a>,
    pub arrow: Span,
    pub guard: Option<Syntax<'a>>,
    pub body: Syntax<'a>,
}

pub struct Pattern<'a> {
    pub token: &'a Token<'a>,
    pub span: Span,
    pub inner: Option<Box<Pattern<'a>>>,
    pub binding: Option<&'a Token<'a>>,
    pub negative: bool,
}

pub struct Syntax<'a> {
    pub form: Form<'a>,
    pub token: &'a Token<'a>,
    pub span: Span,
    pub children: Vec<Syntax<'a>>,
    height: usize,
}

struct Parser<'a> {
    tokens: &'a [Token<'a>],
    index: usize,
}

// Bound both recursive descent and the height of left-associative trees.
const LIMIT: usize = 96;

fn infix(text: &str) -> Option<(u8, u8)> {
    Some(match text {
        ":=" => (1, 1),
        "|" => (2, 3),
        "&" => (4, 5),
        "==" | "!=" => (6, 7),
        "<" | "<=" | ">" | ">=" => (8, 9),
        "@" | "@@" => (10, 11),
        "+" | "-" => (12, 13),
        "*" | "/" | "%" => (14, 15),
        "^" => (18, 18),
        _ => return None,
    })
}

fn comparison(text: &str) -> bool {
    matches!(text, "==" | "!=" | "<" | "<=" | ">" | ">=")
}

fn identifier(token: &Token) -> bool {
    matches!(token.kind, Kind::Name(_))
        && !matches!(
            token.text,
            "function"
                | "match"
                | "let"
                | "mut"
                | "in"
                | "if"
                | "elif"
                | "else"
                | "while"
                | "for"
                | "true"
                | "false"
        )
}

pub struct Module<'a> {
    pub functions: Vec<Declaration<'a>>,
    pub root: Syntax<'a>,
}

pub struct Declaration<'a> {
    pub span: Span,
    pub name: &'a Token<'a>,
    pub params: Vec<Parameter<'a>>,
    pub result: Option<Annotation<'a>>,
    pub body: Syntax<'a>,
}

pub struct Parameter<'a> {
    pub name: &'a Token<'a>,
    pub annotation: Option<Annotation<'a>>,
}

pub fn parse<'a>(tokens: &'a [Token<'a>]) -> Result<Module<'a>, Diagnostic> {
    let mut p = Parser { tokens, index: 0 };
    let mut functions = Vec::new();
    while p.peek().text == "function" {
        functions.push(p.declaration()?);
    }
    let root = p.expr(0, 0)?;
    p.accept(";");
    p.require("")?;
    Ok(Module { functions, root })
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &'a Token<'a> {
        &self.tokens[self.index]
    }
    fn accept(&mut self, text: &str) -> bool {
        if self.peek().text != text {
            return false;
        }
        self.index += 1;
        true
    }
    fn require(&mut self, text: &str) -> Result<(), Diagnostic> {
        if self.accept(text) {
            return Ok(());
        }
        let expected = if text.is_empty() {
            "end of program"
        } else {
            text
        };
        Err(self
            .peek()
            .span
            .error("parse", "expected_token", format!("expected {expected}")))
    }

    fn name(&mut self) -> Result<&'a Token<'a>, Diagnostic> {
        let token = self.peek();
        if !identifier(token) {
            return Err(token
                .span
                .error("parse", "expected_name", "expected a name"));
        }
        self.index += 1;
        Ok(token)
    }

    fn annotation(&mut self) -> Result<Option<Annotation<'a>>, Diagnostic> {
        if !self.accept(":") {
            return Ok(None);
        }
        let token = self.name()?;
        let mut arguments = Vec::new();
        if matches!(token.text, "Option" | "Result") && self.accept("<") {
            loop {
                arguments.push(self.name()?.text);
                if !self.accept(",") {
                    break;
                }
            }
            self.require(">")?;
        }
        Ok(Some(Annotation {
            name: token.text,
            arguments,
            span: Span {
                start: token.span.start,
                end: self.tokens[self.index - 1].span.end,
            },
        }))
    }

    fn declaration(&mut self) -> Result<Declaration<'a>, Diagnostic> {
        let start = self.peek().span.start;
        self.require("function")?;
        let name = self.name()?;
        self.require("(")?;
        let mut params = Vec::new();
        if !self.accept(")") {
            loop {
                params.push(Parameter {
                    name: self.name()?,
                    annotation: self.annotation()?,
                });
                if !self.accept(",") {
                    break;
                }
            }
            self.require(")")?;
        }
        let result = self.annotation()?;
        let body = if self.accept("=>") {
            let expr = self.expr(0, 0)?;
            self.require(";")?;
            expr
        } else {
            let token = self.peek();
            self.require("{")?;
            let children = self.block(0)?;
            self.node(token, token.span, children)?
        };
        let span = Span {
            start,
            end: self.tokens[self.index - 1].span.end,
        };
        Ok(Declaration {
            span,
            name,
            params,
            result,
            body,
        })
    }

    fn block(&mut self, depth: usize) -> Result<Vec<Syntax<'a>>, Diagnostic> {
        let mut children = Vec::new();
        while !self.accept("}") {
            children.push(self.expr(0, depth + 1)?);
            if !self.accept(";") {
                self.require("}")?;
                break;
            }
        }
        Ok(children)
    }

    fn binding(&mut self, depth: usize) -> Result<Syntax<'a>, Diagnostic> {
        let start = self.peek().span;
        let mutable = self.accept("mut");
        let name = self.name()?;
        let annotation = self.annotation()?;
        self.require("=")?;
        let value = self.expr(0, depth + 1)?;
        let mut node = self.node(name, start, vec![value])?;
        node.form = Form::Binding {
            mutable,
            annotation,
        };
        Ok(node)
    }

    fn pattern(&mut self, depth: usize) -> Result<Pattern<'a>, Diagnostic> {
        let start = self.peek().span.start;
        if depth >= LIMIT {
            return Err(self.peek().span.error(
                "parse",
                "nesting_limit",
                "pattern too deeply nested",
            ));
        }
        let negative = self.accept("-");
        let token = self.peek();
        let mut binding = None;
        let mut inner = None;
        match token.text {
            _ if matches!(token.kind, Kind::Number(_)) => self.index += 1,
            _ if negative => {
                return Err(token
                    .span
                    .error("parse", "expected_pattern", "expected a number"));
            }
            "_" | "true" | "false" => self.index += 1,
            "?" => {
                self.index += 1;
                binding = Some(self.name()?);
            }
            "(" => {
                self.index += 1;
                self.require(")")?;
            }
            _ if matches!(token.kind, Kind::Text(_)) => self.index += 1,
            _ if identifier(token) => {
                self.index += 1;
                if self.accept("(") {
                    inner = Some(Box::new(self.pattern(depth + 1)?));
                    self.require(")")?;
                }
            }
            _ => {
                return Err(token
                    .span
                    .error("parse", "expected_pattern", "expected a pattern"));
            }
        }
        Ok(Pattern {
            token,
            negative,
            binding,
            inner,
            span: Span {
                start,
                end: self.tokens[self.index - 1].span.end,
            },
        })
    }

    fn arms(&mut self, depth: usize) -> Result<Vec<Arm<'a>>, Diagnostic> {
        self.require("{")?;
        let mut arms = Vec::new();
        while !self.accept("}") {
            let pattern = self.pattern(depth + 1)?;
            let guard = self
                .accept("if")
                .then(|| self.expr(0, depth + 1))
                .transpose()?;
            let arrow = self.peek().span;
            self.require("=>")?;
            let body = self.expr(0, depth + 1)?;
            self.require(";")?;
            arms.push(Arm {
                pattern,
                guard,
                arrow,
                body,
            });
        }
        Ok(arms)
    }

    fn expr(&mut self, min: u8, depth: usize) -> Result<Syntax<'a>, Diagnostic> {
        let token = self.peek();
        if depth >= LIMIT {
            return Err(token
                .span
                .error("parse", "nesting_limit", "expression too deeply nested"));
        }
        self.index += 1;
        let mut children = Vec::new();
        let mut form = Form::Plain;
        match token.text {
            "match" => {
                self.require("(")?;
                children.push(self.expr(0, depth + 1)?);
                self.require(")")?;
                form = Form::Match(self.arms(depth)?);
            }
            "let" => {
                loop {
                    children.push(self.binding(depth + 1)?);
                    if !self.accept(",") {
                        break;
                    }
                }
                self.require("in")?;
                children.push(self.expr(0, depth + 1)?);
            }
            "while" | "for" => {
                self.require("(")?;
                if token.text == "for" {
                    form = Form::For(self.name()?);
                    self.require("in")?;
                }
                children.push(self.expr(0, depth + 1)?);
                self.require(")")?;
                children.push(self.expr(0, depth + 1)?);
            }
            "if" => {
                loop {
                    self.require("(")?;
                    children.push(self.expr(0, depth + 1)?);
                    self.require(")")?;
                    children.push(self.expr(0, depth + 1)?);
                    if !self.accept("elif") {
                        break;
                    }
                }
                self.require("else")?;
                children.push(self.expr(0, depth + 1)?);
            }
            "!" => {
                form = Form::Not;
                children.push(self.expr(16, depth + 1)?);
            }
            "(" => {
                if !self.accept(")") {
                    children.push(self.expr(0, depth + 1)?);
                    self.require(")")?;
                }
            }
            "{" => children = self.block(depth)?,
            "-" => children.push(self.expr(16, depth + 1)?),
            "true" | "false" => {}
            _ => match token.kind {
                Kind::Number(_) | Kind::Text(_) => {}
                Kind::Name(_) if identifier(token) => {
                    if !self.accept("(") {
                        form = Form::Variable;
                    } else if !self.accept(")") {
                        loop {
                            children.push(self.expr(0, depth + 1)?);
                            if !self.accept(",") {
                                break;
                            }
                        }
                        self.require(")")?;
                    }
                }
                _ => {
                    return Err(token.span.error(
                        "parse",
                        "expected_expression",
                        "expected expression",
                    ));
                }
            },
        }
        let mut left = self.node(token, token.span, children)?;
        if let Form::Match(arms) = &form {
            for arm in arms {
                left.height = left
                    .height
                    .max(1 + arm.body.height)
                    .max(1 + arm.guard.as_ref().map_or(0, |g| g.height));
            }
            if left.height > LIMIT {
                return Err(left.span.error(
                    "parse",
                    "nesting_limit",
                    "expression too deeply nested",
                ));
            }
        }
        left.form = form;
        loop {
            let op = self.peek();
            let span = left.span;
            if self.accept("!") {
                left = self.node(op, span, vec![left])?;
                continue;
            }
            let Some((lbp, rbp)) = infix(op.text) else {
                break;
            };
            if lbp < min {
                break;
            }
            self.index += 1;
            let right = self.expr(rbp, depth + 1)?;
            if comparison(op.text) && [&left, &right].iter().any(|e| comparison(e.token.text)) {
                return Err(op.span.error(
                    "parse",
                    "chained_comparison",
                    "parenthesize nested comparisons",
                ));
            }
            left = self.node(op, span, vec![left, right])?;
        }
        Ok(left)
    }

    fn node(
        &self,
        token: &'a Token<'a>,
        mut span: Span,
        children: Vec<Syntax<'a>>,
    ) -> Result<Syntax<'a>, Diagnostic> {
        span.end = self.tokens[self.index - 1].span.end;
        let height = 1 + children.iter().map(|c| c.height).max().unwrap_or(0);
        if height > LIMIT {
            return Err(span.error("parse", "nesting_limit", "expression too deeply nested"));
        }
        Ok(Syntax {
            form: Form::Plain,
            token,
            span,
            children,
            height,
        })
    }
}
