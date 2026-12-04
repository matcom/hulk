# Where Does a Token End?

Suppose you want to split a program into words and symbols. Where would you cut `a <= 12`? Splitting at spaces gives three pieces. Try the same procedure after removing both spaces.

The second spelling gives the parser the same name, comparison, and number. We need a way to find the boundaries inside a continuous run of characters.

```hulk
a <= 12
a<=12
```

## Read one character past a decision

Put a cursor at the start of `a<=12`. After reading `a`, we have a complete name, but the next character could make it a longer one. When we see `<`, we can emit the name. The next token starts at that same `<`.

Now focus on the comparison. When we have read `<`, we already have a valid operator. Should we emit it? If the next character is `=`, we can recognize the longer operator `<=`. When the next character is `1`, the longest operator we saw is still `<=`. We emit it and leave the digit for the next token.

| Input just examined | Longest valid prefix at this token's start | Decision |
| --- | --- | --- |
| `<` | `<` | Keep looking |
| `<=` | `<=` | Keep looking |
| `<=1` | `<=` | Emit `<=`; start again at `1` |

At each position, we keep the **longest valid prefix**. When two rules recognize the same number of characters, the earlier rule wins. The choice is local to the current token. The next search starts at the end of the token we just recognized.

## What should the scanner do?

The scanner repeats one operation: ask the rules which token begins at the current position. It keeps the spelling and the position of the token, and advances past it. Whitespace has a rule too. It advances the position without producing a token.

What if no rule recognizes a prefix? We know exactly where the scanner got stuck, so we can report the character at that position. The parser will receive tokens only where the scanner was able to make a decision.

```python {name=scan}
def scan(source, rules):
    offset, line, column = 0, 1, 1
    while offset < len(source):
        rule, length = longest_match(source, offset, rules)
        if rule is None:
            char = source[offset]
            raise LexicalError(f"({line},{column}) unexpected {char!r}")
        text = source[offset : offset + length]
        if rule.kind is not None:
            yield Token(rule.kind, text, line, column)
        offset += length
        line, column = advance(text, line, column)
```

```python {export=lexer.py echo=false}
<<scan>>
```

## Name the pieces the scanner uses

A token has a **kind**, which the parser uses to decide what can come next, and a **lexeme**, the spelling found in the source. Two names can have the same kind and different spellings. The scanner preserves both, along with a line and column counted from one.

A rule supplies a token kind and a function that answers a question about the current position: how many characters can this rule recognize here? That number is zero if it finds no match. A recognizer can use any technique that gives the length of its longest accepted prefix.

```python {name=model}
@dataclass(frozen=True)
class Token:
    kind: str
    text: str
    line: int
    column: int


@dataclass(frozen=True)
class Rule:
    kind: str | None
    recognize: Callable[[str, int], int]
```

```python {export=lexer.py echo=false}
from collections.abc import Callable
from dataclasses import dataclass
import re


class LexicalError(ValueError):
    pass


<<model>>
```

## Which rule wins?

Try the rule for `<` and the rule for `<=` at the start of `<=12`. The first recognizes one character and the second recognizes two. It should make no difference which rule we tried first.

Now imagine two rules recognize the same prefix. Keeping the winner when the lengths are equal gives priority to the earlier rule. The comparison is strictly greater because a longer prefix always wins and an equal prefix never replaces the winner.

```python {name=selection}
def longest_match(source, offset, rules):
    best_rule, best_length = None, 0
    for rule in rules:
        length = rule.recognize(source, offset)
        if length > best_length:
            best_rule, best_length = rule, length
    return best_rule, best_length
```

```python {export=lexer.py echo=false}
<<selection>>


def advance(text, line, column):
    lines = text.split("\n")
    if len(lines) == 1:
        return line, column + len(text)
    return line + len(lines) - 1, len(lines[-1]) + 1
```

## Give the scanner some rules

An operator such as `<=` has one spelling. Names and whole numbers have infinitely many possible spellings. For the rules in this chapter, a greedy run of allowed characters supplies the longest match. We can describe those runs with small patterns, one per class of token.

The two recognizer builders adapt these descriptions to the same interface. One checks for an exact string. The other tries a pattern at the current position. Each pattern in this table recognizes a greedy run of characters. Later we will build recognizers that find the longest accepted prefix for more general descriptions.

```python {name=recognizers}
def literal(spelling):
    def recognize(source, offset):
        return len(spelling) if source.startswith(spelling, offset) else 0
    return recognize


def pattern(description):
    compiled = re.compile(description)

    def recognize(source, offset):
        match = compiled.match(source, offset)
        return match.end() - offset if match else 0

    return recognize
```

```python {export=lexer.py echo=false}
<<recognizers>>
```

Start with whitespace, names, whole numbers, and `<`. What happens if we run the scanner on `a<12`? The length of the name is one, the length of the operator is one, and the length of the number is two.

Now add `<=` after the existing rules. The scanner can recognize both `<` and `<=` at the same position in `a<=12`. The two-character rule wins, even though it comes later.

```python {name=rules}
BASIC_RULES = (
    Rule(None, pattern(r"[ \t\r\n]+")),
    Rule("name", pattern(r"[A-Za-z][A-Za-z0-9_]*")),
    Rule("number", pattern(r"[0-9]+")),
    Rule("<", literal("<")),
)

COMPARISON_RULES = (*BASIC_RULES, Rule("<=", literal("<=")))
```

```python {export=lexer.py echo=false}
<<rules>>
```

## Predict the next token

Trace `a<12` with both rule sets and `a<=12` with the extended set. Add an exact rule for `if`. Which position in the rule list lets that rule win on `if` while keeping `ifx` a name? On `if`, the two lengths are equal. On `ifx`, the name is longer.

Finally, put `@` on a line by itself after `a<=12`. Predict what the scanner reports with these rules. An error at line 2, column 1 tells us the scanner kept track of the input even when it did not emit a whitespace token.

The scanner can now give the next stage tokens with positions. The next question is whether those tokens form a program, and what structure the program has.
