use crate::{Error, Result};

#[derive(Clone, Copy)]
pub struct Token<'a> {
    pub text: &'a str,
    pub offset: usize,
}

pub fn tokens(source: &str) -> Result<Vec<Token<'_>>> {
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
            c if c.is_alphabetic() => {
                rest = rest.trim_start_matches(|x: char| x.is_alphanumeric() || x == '_')
            }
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
            '=' | '!' | '<' | '>' if rest.starts_with('=') => rest = &rest[1..],
            '(' | ')' | '{' | '}' | ';' | ',' | '+' | '-' | '*' | '/' | '%' | '^' | '@' | '!'
            | '<' | '>' => {}
            _ => return Err(Error::lex(offset, "unexpected_character")),
        }
        tokens.push(Token {
            text: &start[..start.len() - rest.len()],
            offset,
        });
    }
    tokens.push(Token {
        text: "",
        offset: source.len(),
    });
    Ok(tokens)
}

pub fn decode(token: Token<'_>) -> Result<String> {
    let mut result = String::new();
    let mut chars = token.text[1..token.text.len() - 1].char_indices();
    while let Some((i, c)) = chars.next() {
        if c != '\\' {
            result.push(c);
            continue;
        }
        let invalid = Error::lex(token.offset + 1 + i, "invalid_escape");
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
