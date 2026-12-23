use crate::lex::{self, Token};
use crate::{Error, Result};

pub struct Node<'a> {
    pub offset: usize,
    pub kind: Kind<'a>,
    height: usize,
}

pub enum Kind<'a> {
    Number(f64),
    Text(String),
    Boolean(bool),
    Block(Vec<Node<'a>>),
    Read,
    Print(Box<Node<'a>>),
    Debug(String, Box<Node<'a>>),
    Extract(String, Box<Node<'a>>),
    Neg(Box<Node<'a>>),
    Binary(&'a str, Box<Node<'a>>, Box<Node<'a>>),
}

use Kind::*;

const LIMIT: usize = 96;

fn node(offset: usize, kind: Kind<'_>) -> Result<Node<'_>> {
    let height = 1 + match &kind {
        Binary(_, x, y) => x.height.max(y.height),
        Neg(x) | Print(x) | Debug(_, x) | Extract(_, x) => x.height,
        Block(nodes) => nodes.iter().map(|n| n.height).max().unwrap_or_default(),
        _ => 0,
    };
    if height > LIMIT {
        return Err(Error::parse(offset, "nesting_limit"));
    }
    Ok(Node {
        offset,
        kind,
        height,
    })
}

pub fn parse(source: &str) -> Result<Node<'_>> {
    let mut parser = Parser {
        tokens: lex::tokens(source)?,
        pos: 0,
    };
    let root = parser.expr(0, 0)?;
    parser.take(";");
    parser.expect("")?;
    Ok(root)
}

struct Parser<'a> {
    tokens: Vec<Token<'a>>,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Token<'a> {
        self.tokens[self.pos]
    }

    fn take(&mut self, text: &str) -> bool {
        if self.peek().text != text {
            return false;
        }
        self.pos += 1;
        true
    }

    fn expect(&mut self, text: &str) -> Result<()> {
        if !self.take(text) {
            return Err(Error::parse(self.peek().offset, "expected_token"));
        }
        Ok(())
    }

    // Keep spelling inside tokens. Replace any gap (including comments) by one space.
    fn label(&self, start: usize) -> String {
        let mut label = String::new();
        let mut end = self.tokens[start].offset;
        for token in &self.tokens[start..self.pos] {
            if token.offset > end {
                label.push(' ');
            }
            label.push_str(token.text);
            end = token.offset + token.text.len();
        }
        label
    }

    fn expr(&mut self, min: u8, depth: usize) -> Result<Node<'a>> {
        let start = self.pos;
        let token = self.peek();
        let at = token.offset;
        if depth >= LIMIT {
            return Err(Error::parse(at, "nesting_limit"));
        }
        self.pos += 1;
        let mut lhs = match token.text {
            "(" => {
                if self.take(")") {
                    node(at, Block(vec![]))?
                } else {
                    let inner = self.expr(0, depth + 1)?;
                    self.expect(")")?;
                    inner
                }
            }
            "{" => {
                let mut items = vec![];
                while !self.take("}") {
                    items.push(self.expr(0, depth + 1)?);
                    if !self.take(";") {
                        self.expect("}")?;
                        break;
                    }
                }
                node(at, Block(items))?
            }
            "-" => node(at, Neg(Box::new(self.expr(5, depth + 1)?)))?,
            "true" | "false" => node(at, Boolean(token.text == "true"))?,
            "readLine" => {
                self.expect("(")?;
                self.expect(")")?;
                node(at, Read)?
            }
            "print" | "debug" => {
                self.expect("(")?;
                let begin = self.pos;
                let x = Box::new(self.expr(0, depth + 1)?);
                let kind = if token.text == "debug" {
                    Debug(self.label(begin), x)
                } else {
                    Print(x)
                };
                self.expect(")")?;
                node(at, kind)?
            }
            s if s.starts_with('"') => node(at, Text(lex::decode(token)?))?,
            s if s.starts_with(|c: char| c.is_ascii_digit()) => node(
                at,
                Number(s.parse().map_err(|_| Error::lex(at, "invalid_number"))?),
            )?,
            _ => return Err(Error::parse(at, "expected_expression")),
        };
        let mut compared = false;
        loop {
            let op = self.peek();
            let prec = match op.text {
                "==" | "!=" | "<" | "<=" | ">" | ">=" => 1,
                "@" | "@@" => 2,
                "+" | "-" => 3,
                "*" | "/" | "%" => 4,
                "^" => 6,
                "!" => 7,
                _ => break,
            };
            if prec < min {
                break;
            }
            if prec == 1 {
                if compared {
                    return Err(Error::parse(op.offset, "chained_comparison"));
                }
                compared = true;
            }
            self.pos += 1;
            if op.text == "!" {
                lhs = node(op.offset, Extract(self.label(start), Box::new(lhs)))?;
                continue;
            }
            let right = self.expr(if op.text == "^" { prec } else { prec + 1 }, depth + 1)?;
            lhs = node(op.offset, Binary(op.text, Box::new(lhs), Box::new(right)))?;
        }
        Ok(lhs)
    }
}
