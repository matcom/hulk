"""A Pygments lexer derived from the HULK editor highlighting rules."""

from pathlib import Path

import yaml
from pygments.lexer import RegexLexer
from pygments.token import Comment, Keyword, Name, Number, Operator, String, Text

GRAMMAR = Path(__file__).resolve().parents[2] / "syntax" / "hulk.yaml"
KINDS = {
    "comments": Comment.Single,
    "numbers": Number,
    "keywords": Keyword,
    "constants": Keyword.Constant,
    "builtins": Name.Builtin,
    "operators": Operator,
    "bindings": Name.Variable,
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
