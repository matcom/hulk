use crate::{
    Diagnostic, Span,
    lexer::{Kind, Token},
};

pub enum Form<'a> {
    Plain,
    Variable,
    For(&'a Token<'a>),
    Not,
    Binding {
        mutable: bool,
        annotation: Option<&'a Token<'a>>,
    },
}

pub struct Syntax<'a> {
    pub form: Form<'a>,
    pub token: &'a Token<'a>,
    pub span: Span,
    pub children: Vec<Syntax<'a>>,
    pub exact_literal: bool,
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
            "let" | "mut" | "in" | "if" | "elif" | "else" | "while" | "for" | "true" | "false"
        )
}

pub fn parse<'a>(tokens: &'a [Token<'a>]) -> Result<Syntax<'a>, Diagnostic> {
    let mut p = Parser { tokens, index: 0 };
    let root = p.expr(0, 0)?;
    p.accept(";");
    p.require("")?;
    Ok(root)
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

    fn binding(&mut self, depth: usize) -> Result<Syntax<'a>, Diagnostic> {
        let start = self.peek().span;
        let mutable = self.accept("mut");
        let name = self.name()?;
        let annotation = if self.accept(":") {
            Some(self.name()?)
        } else {
            None
        };
        self.require("=")?;
        let value = self.expr(0, depth + 1)?;
        let mut node = self.node(name, start, vec![value])?;
        node.form = Form::Binding {
            mutable,
            annotation,
        };
        Ok(node)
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
            "{" => {
                while !self.accept("}") {
                    children.push(self.expr(0, depth + 1)?);
                    if !self.accept(";") {
                        self.require("}")?;
                        break;
                    }
                }
            }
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
            exact_literal: false,
            height,
        })
    }
}
