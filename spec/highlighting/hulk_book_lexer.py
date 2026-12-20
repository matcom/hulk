"""A Pygments lexer derived from the HULK editor highlighting rules."""

from pathlib import Path

import yaml
from pygments.lexer import RegexLexer
from pygments.token import Comment, Generic, Keyword, Name, Number, Operator, String, Text

GRAMMAR = Path(__file__).resolve().parents[2] / "syntax" / "hulk.yaml"
KINDS = {
    "comments": Comment.Single,
    "numbers": Number,
    "keywords": Keyword,
    "constants": Keyword.Constant,
    "builtins": Name.Builtin,
    "operators": Operator,
    "macros": Name.Variable,
    "types": Keyword.Type,
    "complex_types": Keyword.Type,
}


def lexer_rules():
    grammar = yaml.safe_load(GRAMMAR.read_text(encoding="utf-8"))["tokens"]
    string = grammar["strings"]
    # A leading comparison on a continuation line is still an operator.
    prose = r"(?:\A|(?<=[;}]))\s*?^[ \t]*>(?=[ \t]|$).*(?:\n[ \t]*>(?=[ \t]|$).*)*"
    root = [(prose, Comment.Special), (r"\s+", Text), (string["begin"], String, "string")]
    for name in grammar:
        if name == "strings":
            continue
        group = grammar[name]
        patterns = [group] if "match" in group else group.values()
        root.extend((pattern["match"], KINDS[name]) for pattern in patterns)
    root.extend([(r"[^\W\d_]\w*", Name), (r".", Text)])
    body = [(pattern["match"], String.Escape) for pattern in string["patterns"]]
    body.extend([(string["end"], String, "#pop"), (r"[^\n]", String)])
    return {"root": root, "string": body}


class HulkLexer(RegexLexer):
    name = "HULK"
    aliases = ["hulk"]
    filenames = ["*.hulk"]
    tokens = lexer_rules()


class HulkFormalLexer(RegexLexer):
    """Judgments and equations in the specification, distinct from HULK source."""

    name = "HULK formal notation"
    aliases = ["hulk-rule", "hulk-formal"]
    tokens = {
        "root": [
            (r"\s+", Text),
            (r"─+", Generic.Heading),
            (r'"(?:\\.|[^"\\])*"', String),
            (r"[ΓΣρ][₀-₉]*", Name.Namespace),
            (r"[αβγετ][₀-₉]*", Name.Variable),
            (r"<:|[⊢⇒⇐⇓⇑≡→↦∪·:]", Operator.Word),
            (r"\b(let|in|if|else|true|false|calls|yields)\b", Keyword),
            (r"\b(debug|print|diagnostic|line|D)\b", Name.Builtin),
            (r"\b[A-Z]\w*", Keyword.Type),
            (r"\d+", Number),
            (r"[a-z]\w*", Name),
            (r"[-+*=<>!&|/]", Operator),
            (r".", Text),
        ]
    }
