use crate::{Diagnostic, Position, Span};
use unicode_general_category::{GeneralCategory, get_general_category};

fn letter(c: char) -> bool {
    use GeneralCategory::*;
    matches!(
        get_general_category(c),
        UppercaseLetter | LowercaseLetter | TitlecaseLetter | ModifierLetter | OtherLetter
    )
}

#[derive(Debug, Clone)]
pub enum Kind<'a> {
    Number(f64),
    Text(String),
    Name(&'a str),
    Symbol,
    End,
}
#[derive(Debug, Clone)]
pub struct Token<'a> {
    pub kind: Kind<'a>,
    pub text: &'a str,
    pub span: Span,
}

struct Lexer<'a> {
    rest: &'a str,
    pos: Position,
}

impl Lexer<'_> {
    fn peek(&self) -> Option<char> {
        self.rest.chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.rest = &self.rest[c.len_utf8()..];
        self.pos.offset += c.len_utf8();
        if c == '\n' {
            self.pos.line += 1;
            self.pos.column = 1;
        } else {
            self.pos.column += 1;
        }
        Some(c)
    }

    fn take_while(&mut self, test: impl Fn(char) -> bool) {
        while self.peek().is_some_and(&test) {
            self.bump();
        }
    }

    fn span(&self, start: Position) -> Span {
        Span {
            start,
            end: self.pos,
        }
    }

    fn string(&mut self, start: Position) -> Result<String, Diagnostic> {
        let mut value = String::new();
        loop {
            let at = self.pos;
            match self.bump() {
                Some('"') => return Ok(value),
                None | Some('\n' | '\r') => {
                    return Err(self.span(start).error(
                        "lex",
                        "unterminated_string",
                        "expected closing quote",
                    ));
                }
                Some('\\') => {
                    let decoded = match self.bump() {
                        Some(c @ ('"' | '\\')) => Some(c),
                        Some('n') => Some('\n'),
                        Some('t') => Some('\t'),
                        Some('u') if self.peek() == Some('{') => {
                            self.bump();
                            let digits = self.rest;
                            self.take_while(|c| c.is_ascii_hexdigit());
                            let len = digits.len() - self.rest.len();
                            if (1..=6).contains(&len) && self.bump() == Some('}') {
                                u32::from_str_radix(&digits[..len], 16)
                                    .ok()
                                    .and_then(char::from_u32)
                            } else {
                                None
                            }
                        }
                        _ => None,
                    };
                    value.push(decoded.ok_or_else(|| {
                        self.span(at)
                            .error("lex", "invalid_escape", "invalid string escape")
                    })?);
                }
                Some(c) => value.push(c),
            }
        }
    }

    fn digits(&mut self, start: Position) -> Result<(), Diagnostic> {
        let before = self.pos.offset;
        self.take_while(|c| c.is_ascii_digit());
        if self.pos.offset == before {
            return Err(self
                .span(start)
                .error("lex", "invalid_number", "expected decimal digits"));
        }
        Ok(())
    }
}

pub fn lex(source: &str) -> Result<Vec<Token<'_>>, Diagnostic> {
    let mut l = Lexer {
        rest: source,
        pos: Position::START,
    };
    let mut in_sum = false;
    let mut tokens: Vec<Token> = Vec::new();
    while let Some(c) = l.peek() {
        let start = l.pos;
        l.bump();
        let kind = match c {
            c if c.is_whitespace() => continue,
            '/' if l.peek() == Some('/') => {
                l.take_while(|c| c != '\n');
                continue;
            }
            '"' => Kind::Text(l.string(start)?),
            '0'..='9' => {
                l.take_while(|c| c.is_ascii_digit());
                if l.peek() == Some('.') {
                    l.bump();
                    l.digits(start)?;
                }
                if matches!(l.peek(), Some('e' | 'E')) {
                    l.bump();
                    if matches!(l.peek(), Some('+' | '-')) {
                        l.bump();
                    }
                    l.digits(start)?;
                }
                let n = source[start.offset..l.pos.offset]
                    .parse::<f64>()
                    .map_err(|error| {
                        l.span(start)
                            .error("lex", "invalid_number", error.to_string())
                    })?;
                Kind::Number(n)
            }
            c if letter(c) => {
                l.take_while(|c| {
                    c == '_'
                        || letter(c)
                        || get_general_category(c) == GeneralCategory::DecimalNumber
                });
                Kind::Name(&source[start.offset..l.pos.offset])
            }
            // In a sum annotation the closing > can touch = or =>.
            '<' if matches!(tokens.as_slice(), [.., colon, name]
                if colon.text==":" && matches!(name.text, "Option"|"Result")) =>
            {
                in_sum = true;
                Kind::Symbol
            }
            '>' if in_sum => {
                in_sum = false;
                Kind::Symbol
            }
            ':' | '=' | '!' | '<' | '>' if l.peek() == Some('=') => {
                l.bump();
                Kind::Symbol
            }
            '=' if l.peek() == Some('>') => {
                l.bump();
                Kind::Symbol
            }
            '@' if l.peek() == Some('@') => {
                l.bump();
                Kind::Symbol
            }
            '(' | ')' | '{' | '}' | ',' | ';' | '+' | '-' | '*' | '/' | '%' | '^' | '@' | '!'
            | '<' | '>' | '=' | ':' | '?' | '_' | '&' | '|' => Kind::Symbol,
            _ => {
                return Err(l.span(start).error(
                    "lex",
                    "unexpected_character",
                    format!("unexpected character {c:?}"),
                ));
            }
        };
        tokens.push(Token {
            kind,
            text: &source[start.offset..l.pos.offset],
            span: l.span(start),
        });
    }
    tokens.push(Token {
        kind: Kind::End,
        text: "",
        span: l.span(l.pos),
    });
    Ok(tokens)
}
