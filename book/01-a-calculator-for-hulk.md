---
title: A Calculator for HULK
---

# A Calculator for HULK

What should these two programs print? Work them out before reading on. Start at the left of the first program and perform each operation as soon as you see it.

You get 20 from that strategy: add 2 and 3, then multiply by 4. HULK gives you 14 for the first program and 20 for the second. What would our calculator need to know to tell them apart?

```hulk
print(2 + 3 * 4);
print((2 + 3) * 4);
```

These are two separate programs. Each one has a single expression and a final semicolon. For this chapter, a program always calls the built-in `print` with an arithmetic expression.

We will scan the characters into tokens, parse the tokens into a tree, and then evaluate the tree. Each stage answers a different question. Let's start with the one we can answer by looking at just a few characters at a time.

## Where does a token end?

In `print(12 + 3 * 4);`, should we send the parser a 1 followed by a 2? Try covering the input with a sheet of paper and revealing one character at a time. After seeing the 1, we need to see the next character to learn whether the number continues.

We want one number token with the text `12`. We also want to remember where that token began. Later, if the parser sees something unexpected, it can report the position without going back through the source text.

| Starting column | Characters consumed | What we send to the parser |
| --- | --- | --- |
| 1 | `print` | Built-in name |
| 6 | `(` | Opening parenthesis |
| 7 | `12` | One number |
| 9 | One space | Nothing |
| 10 | `+` | Addition operator |

```python {name=tokens}
from dataclasses import dataclass
import re
import sys
from pathlib import Path


@dataclass
class Token:
    kind: str
    text: str
    line: int
    column: int
```

For this small language, a regular expression can tell us what begins at the current position. A run of digits is one token, a run of letters is a name, and each punctuation mark is one token. A name also needs a second decision. In this chapter, only `print` is available.

Try this on `printf`. Recognizing the complete name before comparing it with `print` prevents us from accepting a prefix as the built-in. A character that matches none of our cases gets its own error and position.

```python {name=recognition}
TOKEN = re.compile(r"[ \t]+|\r?\n|[0-9]+|[a-zA-Z][a-zA-Z0-9_]*|[+*();]")


class LexicalError(ValueError):
    pass


def token_kind(text):
    if text.isdecimal():
        return "number"
    if text[0].isalpha():
        return "print" if text == "print" else "name"
    return text
```

Match from the current offset every time. Spaces and tabs advance the column without yielding tokens. A newline advances the line and resets the column. We count positions from one.

What token comes after the semicolon? We add an end-of-input token so that the parser can diagnose a missing symbol at the end and can check that it has consumed the whole program.

```python {name=scanning}
def scan(source):
    offset, line, column = 0, 1, 1
    while offset < len(source):
        match = TOKEN.match(source, offset)
        if match is None:
            raise LexicalError(f"({line},{column}) unexpected {source[offset]!r}")
        text = match[0]
        offset = match.end()
        if text.endswith("\n"):
            line, column = line + 1, 1
            continue
        if not text.isspace():
            yield Token(token_kind(text), text, line, column)
        column += len(text)
    yield Token("end", "", line, column)
```

## Which operator owns this operand?

Let's go back to the two outputs. In the first program, multiplication combines 3 and 4 before addition uses that result. In the second, the parentheses make 2 and 3 a unit. What would we have to change in the tree to change the result?

In the first tree, addition is the root and multiplication is its right child. In the second, multiplication is the root and addition is its left child. The parentheses have done their work once we build the second tree. There is no node for them.

```text
    +                       *
   / \                     / \
  2   *                   +   4
     / \                 / \
    3   4               2   3
```

Which parts of these two trees are the same? Both contain number leaves and binary operator nodes. Each binary node needs an operator, a left child, and a right child.

The tree keeps the grouping and the operands that evaluation needs. We can write its two node types as Python data classes and refer to either type as an expression.

```python {name=tree}
@dataclass
class Number:
    value: int


@dataclass
class Binary:
    operator: str
    left: "Expression"
    right: "Expression"


Expression = Number | Binary
```

If both operators used one rule of the form “expression, operator, expression,” either tree could describe `2 + 3 * 4`. We can decide the grouping in the grammar. An expression takes terms separated by `+`. A term takes atoms separated by `*`. An atom is a number or a parenthesized expression.

This gives us one parsing routine for each level. All three need the same way to inspect the next token and consume it. If that token is unexpected, the consuming routine can report its line and column.

```python {name=parser-state}
class ParsingError(ValueError):
    pass

class Parser:
    def __init__(self, tokens):
        self.tokens = iter(tokens)
        self.current = next(self.tokens)

    def take(self, kind):
        token = self.current
        if token.kind != kind:
            location = f"({token.line},{token.column})"
            raise ParsingError(f"{location} expected {kind!r}, found {token.kind!r}")
        self.current = next(self.tokens, token)
        return token
```

Start at the smallest level. If an atom begins with an opening parenthesis, parse a complete expression inside it and consume the closing parenthesis. This is how parentheses let an addition become a single operand of multiplication.

For a term, parse the first atom and keep it as the left operand. Each time you find a star, combine the tree already built with the next atom. Look at what happens if you find two stars in a row of operations.

```python {name=parser-term}
    def atom(self):
        if self.current.kind == "(":
            self.take("(")
            expression = self.expression()
            self.take(")")
            return expression
        return Number(int(self.take("number").text))

    def term(self):
        left = self.atom()
        while self.current.kind == "*":
            self.take("*")
            left = Binary("*", left, self.atom())
        return left
```

An expression follows the same pattern with terms and addition. In `2 + 3 * 4`, the call that parses the term on the right consumes all of `3 * 4`. When it returns, addition gets that whole subtree.

The outer rule expects `print`, an opening parenthesis, an expression, a closing parenthesis, and a semicolon. Checking for end of input prevents us from silently accepting a second program after the first.

```python {name=parser-expression}
    def expression(self):
        left = self.term()
        while self.current.kind == "+":
            self.take("+")
            left = Binary("+", left, self.term())
        return left

    def program(self):
        self.take("print")
        self.take("(")
        expression = self.expression()
        self.take(")")
        self.take(";")
        self.take("end")
        return expression
```

## What does the tree evaluate to?

For the first program, start at addition. Its left operand evaluates to 2. To find the right value, evaluate multiplication, which evaluates its children to 3 and 4. The multiplication returns 12 and the addition returns 14.

The evaluator needs one case for a literal and one for a binary operation. This chapter uses whole-number literals, addition, and multiplication with small values. We'll extend the numeric subset as the language grows.

```python {name=evaluator}
def evaluate(expression):
    if isinstance(expression, Number):
        return expression.value
    left = evaluate(expression.left)
    right = evaluate(expression.right)
    if expression.operator == "+":
        return left + right
    return left * right
```

The program rule has already established that the outer operation is `print`. We can implement that operation in the entry point of this pilot. First collect the tokens and parse the program, then evaluate its expression and print the value.

Now remove the last closing parenthesis from `print((2 + 3) * 4);`. Which token will the parser see when it expects that parenthesis? It sees the semicolon at line 1, column 18. The error stops execution before any value is printed.

```python {name=entry-point}
def main(path):
    try:
        source = Path(path).read_text(encoding="utf-8")
        expression = Parser(list(scan(source))).program()
    except LexicalError as error:
        print(f"LEXICAL: {error}", file=sys.stderr)
        return 1
    except ParsingError as error:
        print(f"SYNTACTIC: {error}", file=sys.stderr)
        return 2
    print(evaluate(expression))
    return 0
```

A successful invocation writes the value to standard output and exits with status zero. A lexical error exits with status one, and a syntactic error exits with status two. Both put the diagnostic on standard error.

Python calls the entry point when you run the generated file as a script. Keeping that call outside the parser also lets us import the parser in a Python session and inspect the tree.

```python {name=cli}
if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1]))
```

## Assemble the calculator

Each named block supplies one part of the Python program. The export block puts those parts in source order. The scanner can now produce tokens for the parser, and the parser can give the evaluator a complete expression.

The book build expands these references and runs `scriptorium tangle` to produce `calculator.py`. Give the generated program a HULK file with `python calculator.py input.hulk`. Try the two opening expressions in separate files.

```python {export=calculator.py}
<<tokens>>

<<recognition>>

<<scanning>>

<<tree>>

<<parser-state>>
<<parser-term>>
<<parser-expression>>

<<evaluator>>
<<entry-point>>
<<cli>>
```

## Predict, then extend

Draw the tree for `print(2 + 3 + 4);`. Which addition ends up at the root? The numeric answer alone cannot tell you whether the parser grouped from the left or from the right, because both groupings give 9.

Add subtraction at the same precedence as addition. Trace `print(9 - 3 - 2);` before running it. The intended grouping gives 4. If you get 8, check which subtree your parser builds first and explain why it became the right operand.
