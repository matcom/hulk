use crate::{
    Error, Result, Span,
    lex::{Kind, Literal, Token, Tokens},
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Tree<T> {
    pub nodes: Vec<Node<T>>,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Node<T> {
    pub span: Span,
    pub site: Span,
    pub children: Vec<usize>,
    pub kind: T,
}
impl<T> Node<T> {
    pub fn map<U>(self, kind: U) -> Node<U> {
        Node {
            span: self.span,
            site: self.site,
            children: self.children,
            kind,
        }
    }
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Annotation {
    pub name: String,
    pub span: Span,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Binding {
    pub name: String,
    pub mutable: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub enum Syntax<N = String, D = Binding> {
    Let,
    Bind {
        declaration: D,
        annotation: Option<Annotation>,
    },
    Literal(Literal),
    Block,
    Name(N),
    Call {
        name: N,
        label: String,
    },
    Conditional,
    While,
    Iter(D),
    For,
    Not,
    Neg,
    Extract(String),
    Binary(String),
}
pub const LIMIT: usize = 96;

pub fn parse(input: Tokens) -> Result<Tree<Syntax>> {
    let mut p = Parser {
        tokens: &input.tokens,
        pos: 0,
        nodes: vec![],
        heights: vec![],
    };
    p.expr(0, 0)?;
    p.take(";");
    p.expect("")?;
    Ok(Tree { nodes: p.nodes })
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    nodes: Vec<Node<Syntax>>,
    heights: Vec<usize>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &'a Token {
        &self.tokens[self.pos]
    }
    fn take(&mut self, text: &str) -> bool {
        if self.peek().lexeme != text {
            return false;
        }
        self.pos += 1;
        true
    }
    fn expect(&mut self, text: &str) -> Result<()> {
        if !self.take(text) {
            return Err(Error::parse(self.peek().span, "expected_token"));
        }
        Ok(())
    }
    fn identifier(&mut self) -> Result<&'a Token> {
        let token = self.peek();
        if token.kind != Kind::Identifier {
            return Err(Error::parse(token.span, "expected_name"));
        }
        self.pos += 1;
        Ok(token)
    }

    fn binding(&mut self, depth: usize) -> Result<usize> {
        let start = self.pos;
        let mutable = self.take("mut");
        let name = self.identifier()?;
        let annotation = if self.take(":") {
            let ty = self.identifier()?;
            Some(Annotation {
                name: ty.lexeme.clone(),
                span: ty.span,
            })
        } else {
            None
        };
        self.expect("=")?;
        let value = self.expr(0, depth + 1)?;
        self.node(
            start,
            name.span,
            Syntax::Bind {
                declaration: Binding {
                    name: name.lexeme.clone(),
                    mutable,
                },
                annotation,
            },
            vec![value],
        )
    }

    fn label(&self, start: usize) -> String {
        let mut label = String::new();
        let mut end = self.tokens[start].span[0];
        for t in &self.tokens[start..self.pos] {
            if t.span[0] > end {
                label.push(' ');
            }
            label.push_str(&t.lexeme);
            end = t.span[1];
        }
        label
    }
    fn span(&self, start: usize) -> Span {
        [
            self.tokens[start].span[0],
            self.tokens[self.pos - 1].span[1],
        ]
    }
    fn node(
        &mut self,
        start: usize,
        site: Span,
        kind: Syntax,
        children: Vec<usize>,
    ) -> Result<usize> {
        // Each declaration adds a continuation around the rest of the list.
        let layers = if matches!(kind, Syntax::Let) {
            children.len() - 1
        } else {
            1
        };
        let height = layers
            + children
                .iter()
                .map(|&i| self.heights[i])
                .max()
                .unwrap_or_default();
        if height > LIMIT {
            return Err(Error::parse(site, "nesting_limit"));
        }
        self.heights.push(height);
        let id = self.nodes.len();
        self.nodes.push(Node {
            span: self.span(start),
            site,
            kind,
            children,
        });
        Ok(id)
    }
    // An elif starts another conditional in the false arm.
    fn conditional(&mut self, depth: usize) -> Result<usize> {
        let start = self.pos - 1;
        let site = self.tokens[start].span;
        self.expect("(")?;
        let condition = self.expr(0, depth + 1)?;
        self.expect(")")?;
        let yes = self.expr(0, depth + 1)?;
        let no = if self.take("elif") {
            self.conditional(depth + 1)?
        } else {
            self.expect("else")?;
            self.expr(0, depth + 1)?
        };
        self.node(start, site, Syntax::Conditional, vec![condition, yes, no])
    }

    fn expr(&mut self, min: u8, depth: usize) -> Result<usize> {
        use Syntax::*;
        let start = self.pos;
        let token = self.peek();
        let at = token.span;
        if depth >= LIMIT {
            return Err(Error::parse(at, "nesting_limit"));
        }
        self.pos += 1;
        let mut lhs = match token.lexeme.as_str() {
            "let" => {
                let mut children = vec![];
                loop {
                    children.push(self.binding(depth + 1)?);
                    if !self.take(",") {
                        break;
                    }
                }
                self.expect("in")?;
                children.push(self.expr(0, depth + 1)?);
                self.node(start, at, Let, children)?
            }
            "(" if !self.take(")") => {
                let inner = self.expr(0, depth + 1)?;
                self.expect(")")?;
                self.nodes[inner].span = self.span(start);
                inner
            }
            "(" => self.node(start, at, Block, vec![])?,
            "{" => {
                let mut items = vec![];
                while !self.take("}") {
                    items.push(self.expr(0, depth + 1)?);
                    if !self.take(";") {
                        self.expect("}")?;
                        break;
                    }
                }
                self.node(start, at, Block, items)?
            }
            "if" => self.conditional(depth)?,
            "for" => {
                self.expect("(")?;
                let header = self.pos;
                let variable = self.identifier()?;
                self.expect("in")?;
                let source = self.expr(0, depth + 1)?;
                let binding = self.node(
                    header,
                    variable.span,
                    Iter(Binding {
                        name: variable.lexeme.clone(),
                        mutable: false,
                    }),
                    vec![source],
                )?;
                self.expect(")")?;
                let body = self.expr(0, depth + 1)?;
                self.node(start, at, For, vec![binding, body])?
            }
            "while" => {
                self.expect("(")?;
                let condition = self.expr(0, depth + 1)?;
                self.expect(")")?;
                let body = self.expr(0, depth + 1)?;
                self.node(start, at, While, vec![condition, body])?
            }
            "-" | "!" => {
                let x = self.expr(7, depth + 1)?;
                let kind = if token.lexeme == "!" { Not } else { Neg };
                self.node(start, at, kind, vec![x])?
            }
            s if token.kind == Kind::Identifier => {
                let name = s.to_string();
                if self.take("(") {
                    let begin = self.pos;
                    let mut args = vec![];
                    if self.peek().lexeme != ")" {
                        loop {
                            args.push(self.expr(0, depth + 1)?);
                            if !self.take(",") {
                                break;
                            }
                        }
                    }
                    let label = self.label(begin);
                    self.expect(")")?;
                    self.node(start, at, Call { name, label }, args)?
                } else {
                    self.node(start, at, Name(name), vec![])?
                }
            }
            _ => {
                let v = token
                    .value
                    .clone()
                    .ok_or(Error::parse(at, "expected_expression"))?;
                self.node(start, at, Literal(v), vec![])?
            }
        };
        let mut compared = false;
        loop {
            let op = self.peek();
            let prec = match op.lexeme.as_str() {
                ":=" => 0,
                "|" => 1,
                "&" => 2,
                "==" | "!=" | "<" | "<=" | ">" | ">=" => 3,
                "@" | "@@" => 4,
                "+" | "-" => 5,
                "*" | "/" | "%" => 6,
                "^" => 8,
                "!" => 9,
                _ => break,
            };
            if prec < min {
                break;
            }
            if prec == 3 {
                if compared {
                    return Err(Error::parse(op.span, "chained_comparison"));
                }
                compared = true;
            }
            self.pos += 1;
            if op.lexeme == "!" {
                lhs = self.node(start, op.span, Extract(self.label(start)), vec![lhs])?;
            } else {
                let right = self.expr(
                    if matches!(op.lexeme.as_str(), "^" | ":=") {
                        prec
                    } else {
                        prec + 1
                    },
                    depth + 1,
                )?;
                lhs = self.node(start, op.span, Binary(op.lexeme.clone()), vec![lhs, right])?;
            }
        }
        Ok(lhs)
    }
}
