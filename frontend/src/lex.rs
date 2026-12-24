use crate::{Error, Result, Span};
use serde::{Deserialize, Serialize};
use unicode_general_category::{GeneralCategory, get_general_category};

pub(crate) fn letter(c: char) -> bool {
    use GeneralCategory::*;
    matches!(
        get_general_category(c),
        UppercaseLetter | LowercaseLetter | TitlecaseLetter | ModifierLetter | OtherLetter
    )
}

pub(crate) fn name_continuation(c: char) -> bool {
    c == '_' || letter(c) || get_general_category(c) == GeneralCategory::DecimalNumber
}

#[derive(Serialize, Deserialize)]
pub struct Tokens {
    pub tokens: Vec<Token>,
}

#[derive(Serialize, Deserialize)]
pub struct Token {
    pub kind: Kind,
    pub lexeme: String,
    pub span: Span,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Literal>,
}
#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Kind {
    Number,
    String,
    Boolean,
    Identifier,
    Keyword,
    Operator,
    Punctuation,
    Eof,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum Literal {
    Number { digits: String },
    Text(String),
    Boolean(bool),
}

pub fn tokens(source: &str) -> Result<Tokens> {
    let mut tokens = Vec::new();
    let mut rest = source;
    while let Some(c) = rest.chars().next() {
        let start = rest;
        let offset = source.len() - rest.len();
        if rest.starts_with("//") {
            rest = rest.split_once('\n').map_or("", |(_, tail)| tail);
            continue;
        }
        rest = &rest[c.len_utf8()..];
        match c {
            c if c.is_whitespace() => continue,
            c if letter(c) => rest = rest.trim_start_matches(name_continuation),
            '0'..='9' => {
                let digits = |x: char| x.is_ascii_digit();
                rest = rest.trim_start_matches(digits);
                if let Some(after) = rest.strip_prefix('.') {
                    if !after.starts_with(digits) {
                        return Err(Error::lex(offset, "invalid_number"));
                    }
                    rest = after.trim_start_matches(digits);
                }
                if let Some(after) = rest.strip_prefix(['e', 'E']) {
                    let after = after.strip_prefix(['+', '-']).unwrap_or(after);
                    if !after.starts_with(digits) {
                        return Err(Error::lex(offset, "invalid_number"));
                    }
                    rest = after.trim_start_matches(digits);
                }
            }
            '"' => {
                let mut chars = rest.char_indices();
                loop {
                    match chars.next() {
                        Some((i, '"')) => {
                            rest = &rest[i + 1..];
                            break;
                        }
                        Some((_, '\\')) => {
                            chars.next();
                        }
                        Some((_, '\n' | '\r')) | None => {
                            return Err(Error::lex(offset, "unterminated_string"));
                        }
                        _ => {}
                    }
                }
            }
            '@' if rest.starts_with('@') => rest = &rest[1..],
            ':' | '=' | '!' | '<' | '>' if rest.starts_with('=') => rest = &rest[1..],
            '(' | ')' | '{' | '}' | ';' | ',' | '+' | '-' | '*' | '/' | '%' | '^' | '@' | '!'
            | '<' | '>' | '=' | ':' | '&' | '|' => {}
            _ => return Err(Error::lex(offset, "unexpected_character")),
        }

        let text = &start[..start.len() - rest.len()];
        let (kind, value) = match c {
            '0'..='9' => (
                Kind::Number,
                Some(Literal::Number {
                    digits: text.into(),
                }),
            ),
            '"' => (Kind::String, Some(Literal::Text(decode(text, offset)?))),
            _ if text == ":=" => (Kind::Operator, None),
            '(' | ')' | '{' | '}' | ';' | ',' | ':' => (Kind::Punctuation, None),
            _ if matches!(text, "true" | "false") => {
                (Kind::Boolean, Some(Literal::Boolean(text == "true")))
            }
            _ if matches!(
                text,
                "let" | "in" | "mut" | "if" | "elif" | "else" | "function" | "while" | "for"
            ) =>
            {
                (Kind::Keyword, None)
            }
            c if letter(c) => (Kind::Identifier, None),
            _ => (Kind::Operator, None),
        };
        tokens.push(Token {
            kind,
            lexeme: text.into(),
            span: [offset, offset + text.len()],
            value,
        });
    }
    tokens.push(Token {
        kind: Kind::Eof,
        lexeme: String::new(),
        span: [source.len(); 2],
        value: None,
    });
    Ok(Tokens { tokens })
}
fn decode(text: &str, offset: usize) -> Result<String> {
    let mut result = String::new();
    let mut chars = text[1..text.len() - 1].char_indices();
    while let Some((i, c)) = chars.next() {
        if c != '\\' {
            result.push(c);
            continue;
        }
        let invalid = Error::lex(offset + 1 + i, "invalid_escape");
        result.push(match chars.next() {
            Some((_, c @ ('"' | '\\'))) => c,
            Some((_, 'n')) => '\n',
            Some((_, 't')) => '\t',
            Some((_, 'u')) if chars.next().is_some_and(|(_, c)| c == '{') => {
                let mut value = 0;
                let mut count = 0;
                loop {
                    let (_, digit) = chars.next().ok_or(invalid)?;
                    if digit == '}' && count > 0 {
                        break;
                    }
                    if count == 6 {
                        return Err(invalid);
                    }
                    value = 16 * value + digit.to_digit(16).ok_or(invalid)?;
                    count += 1;
                }
                char::from_u32(value).ok_or(invalid)?
            }
            _ => return Err(invalid),
        });
    }
    Ok(result)
}
