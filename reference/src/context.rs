//! Constrain integer literals before checking operations. A requirement can
//! arrive from either operand, including a name bound in a nested scope.
//! This pass only selects literals. The verifier still checks every type.
use crate::{
    lexer::Kind,
    parser::{Form, Syntax},
};

#[derive(Clone, Copy, PartialEq)]
enum Hint {
    Int,
    CheckedInt,
    Other,
}
use Hint::*;

// Only follow edges along which the result requires an integer. In
// particular, extraction and independent initializers are boundaries.
fn require_int(node: &mut Syntax) {
    if !matches!(node.form, Form::Plain) {
        return;
    }
    let last = node.children.len().saturating_sub(1);
    match node.token.text {
        "(" | "debug" | "+" | "-" | "*" => node.children.iter_mut().for_each(require_int),
        "let" | "{" => {
            if let Some(body) = node.children.last_mut() {
                require_int(body);
            }
        }
        "if" => {
            for (i, child) in node.children.iter_mut().enumerate() {
                if i % 2 == 1 || i == last {
                    require_int(child);
                }
            }
        }
        _ if matches!(node.token.kind, Kind::Number(_)) => {
            node.exact_literal = node.token.text.bytes().all(|c| c.is_ascii_digit());
        }
        _ => {}
    }
}

pub fn constrain(root: &mut Syntax) {
    infer(root, &mut Vec::new());
}

fn infer<'a>(node: &mut Syntax<'a>, locals: &mut Vec<(&'a str, Hint)>) -> Hint {
    let name = node.token.text;
    let base = locals.len();
    let children = &mut node.children;
    match node.form {
        Form::Variable => {
            return locals
                .iter()
                .rev()
                .find(|(n, _)| *n == name)
                .map_or(Other, |(_, h)| *h);
        }
        Form::Binding { annotation, .. } => {
            let init = &mut children[0];
            let inferred = infer(init, locals);
            let hint = if annotation.is_some_and(|t| t.text == "Int") {
                require_int(init);
                Int
            } else {
                inferred
            };
            locals.push((name, hint));
            return hint;
        }
        Form::For(variable) => {
            infer(&mut children[0], locals);
            locals.push((variable.text, Int));
            infer(&mut children[1], locals);
            locals.truncate(base);
            return Other;
        }
        Form::Plain | Form::Not => {}
    }
    let hints: Vec<_> = children.iter_mut().map(|c| infer(c, locals)).collect();
    locals.truncate(base);
    let last = hints.last().copied().unwrap_or(Other);
    match name {
        "(" | "debug" | "{" | "let" => last,
        "if" if hints.iter().skip(1).step_by(2).all(|h| *h == last) => last,
        ":=" => {
            if hints[0] == Int {
                require_int(&mut children[1]);
            }
            hints[0]
        }
        "range" | "div" | "Number" => {
            children.iter_mut().for_each(require_int);
            if name == "div" { CheckedInt } else { Other }
        }
        "Int" => CheckedInt,
        "!" if matches!(node.form, Form::Plain) && last == CheckedInt => Int,
        "+" | "-" | "*" | "%" | "==" | "!=" | "<" | "<=" | ">" | ">=" if hints.contains(&Int) => {
            for (child, hint) in children.iter_mut().zip(hints) {
                if hint != Int {
                    require_int(child);
                }
            }
            match name {
                "%" => CheckedInt,
                "+" | "-" | "*" => Int,
                _ => Other,
            }
        }
        _ => Other,
    }
}
