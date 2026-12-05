# Where Does a Token End?

Where would you cut `a <= 12` to give the parser a name, a comparison operator, and a number? Splitting at spaces gives those three pieces. Try the same procedure after removing both spaces.

Both spellings should give the parser the same kinds of tokens and the same spellings for those tokens. Some token positions will differ. Our job is to find the boundaries even where the programmer has left no space.

```hulk
a <= 12
a<=12
```

## Walk the cursor across the source

Use a small set of rules for this example. A name starts with an ASCII letter and continues with ASCII letters, digits, or underscores. A whole number is a run of one or more ASCII digits. The comparison operators have the exact spellings `<` and `<=`. A run of spaces, tabs, carriage returns, or newlines counts as whitespace that the scanner can consume.

The cursor marks the next character that has yet to be consumed. Its offset is the number of characters to its left, so it starts at zero. In `a<=12`, the character offsets are 0 for `a`, 1 for `<`, 2 for `=`, 3 for `1`, and 4 for `2`. Offset 5 is the boundary just after the source. Keep the start of the current token fixed while considering possible ends.

<img src="figures/lexer-cursor.svg" alt="The cursor begins before a, then moves past a, past the two characters of &lt;=, and past 12 to the end." style="width: 100%; max-width: 355px; height: auto; display: block; margin: auto;">

At offset 0, the name rule accepts `a`. A longer name would need a permitted continuation character at offset 1. The next character is `<`, so the longest accepted prefix is `a`. Emit a name and move the cursor one place. The `<` is still available for the next token.

At offset 1, the prefix `<` is already an operator. The next character extends it to another operator, `<=`. The two-character prefix is the longest one any of these rules accepts here. The `1` at offset 3 belongs to the next search. Taking the first accepted prefix would leave the cursor on `=`, where this rule set has no match.

At offset 3, the number rule accepts `1` and can extend it to `12`. The source ends there, so emit the number and move to offset 5. We have consumed every character and finished the scan. The result is a sequence of three tokens with no separate end token.

The diagram records where the scanner commits to a boundary. The table records the competition that decides each move. Each rule gets the same starting offset and reports how many characters it can accept there. A zero means the rule offers no candidate.

| Offset | Cursor | Whitespace | Name | Number | `<` | `<=` | Longest prefix | Emitted (kind, spelling) | Next offset |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- | ---: |
| 0 | <code>\|a&lt;=12</code> | 0 | 1 | 0 | 0 | 0 | `a` | (`name`, `a`) | 1 |
| 1 | <code>a\|&lt;=12</code> | 0 | 0 | 0 | 1 | 2 | `<=` | (`<=`, `<=`) | 3 |
| 3 | <code>a&lt;=\|12</code> | 0 | 0 | 2 | 0 | 0 | `12` | (`number`, `12`) | 5 |
| 5 | <code>a&lt;=12\|</code> | | | | | | End of input | | |

## Make progress or report the character

Try the same rules on `a@`. At offset 0, the name rule offers length 1 and every other rule offers zero. Emit the name and advance to offset 1. There every rule offers zero. Advancing anyway would silently drop a character, and retrying at the same offset would repeat the same decision forever. The scan reports a lexical error at `@`. This chapter's rule set has no match for that character. In full HULK, `@` is a string concatenation operator.

Every successful step must consume at least one character. The cursor then advances strictly toward the end, even on steps that produce no token. At a cursor inside the source, the scanner either takes a positive-length match or stops with an error. Reaching the end needs no match and ends the scan normally.

Now put a newline after `a<=12` and place `@` immediately after the newline. With offsets alone we could report an error at offset 6. For someone reading the source, line 2, column 1 is easier to find. Start line and column at 1 and advance them over every consumed character, including skipped whitespace.

| Offset before step | Line | Column | Action |
| ---: | ---: | ---: | --- |
| 0 | 1 | 1 | Emit the name `a` and advance one character |
| 1 | 1 | 2 | Emit `<=` and advance two characters |
| 3 | 1 | 4 | Emit `12` and advance two characters |
| 5 | 1 | 6 | Consume the newline without emitting a token |
| 6 | 2 | 1 | Report `(2,1) unexpected '@'` |

An ordinary character advances the column by one. A newline advances the line by one and resets the column to 1. For a match spanning several lines, count the newlines and then count the characters after the last newline to get the new column. Here a tab counts as one character, and only `\n` starts a new line. Those choices specify source coordinates independently of how an editor displays the text.

## Keep the best candidate so far

Now focus on a single decision at offset 1 in `a<=12`. Start with `best_rule` set to `None` and `best_length` set to 0. For the trace, omit the three rules that return zero. The two remaining candidates have different lengths. Which rule wins if we reverse their order?

| Rule order | Candidate | State before (`best_rule`, `best_length`) | State after |
| --- | --- | --- | --- |
| `<` then `<=` | `<` offers 1 | (`None`, 0) | (`<`, 1) |
| | `<=` offers 2 | (`<`, 1) | (`<=`, 2) |
| `<=` then `<` | `<=` offers 2 | (`None`, 0) | (`<=`, 2) |
| | `<` offers 1 | (`<=`, 2) | (`<=`, 2) |

Now add a hypothetical keyword rule with exact spelling `if`. At the start of `if`, the name and keyword rules accept the same two characters. We want the keyword here, so give it priority by putting its rule first. At the start of `ifx`, the keyword rule still offers its two-character prefix. The name rule accepts all three characters and should win. There is no need to teach the keyword rule to inspect the character after its spelling.

| Input | Priority order | After the first candidate | Second candidate | Final state |
| --- | --- | --- | --- | --- |
| `if` | keyword, name | (`if`, 2) | name offers 2 | (`if`, 2) |
| `if` | name, keyword | (`name`, 2) | keyword offers 2 | (`name`, 2) |
| `ifx` | keyword, name | (`if`, 2) | name offers 3 | (`name`, 3) |
| `ifx` | name, keyword | (`name`, 3) | keyword offers 2 | (`name`, 3) |

All four rows start from (`None`, 0). To keep the earlier rule on a tie, update both pieces of state only when the new length is strictly greater than `best_length`. With `>=`, a later rule could replace an equally long winner, and a zero could replace the initial state. With `>`, after each rule the pair describes the earliest rule offering the longest positive length seen so far, or remains (`None`, 0) if none has offered one. After the last rule, the pair decides the scanner's next move.

## Give the token and the rule a contract

The parser needs to distinguish names, numbers, and operators. The token's **kind** is the label it can test. The exact substring we consumed is the **lexeme**, stored as `text`. For example, `a` and `ifx` can both have kind `name`, while their lexemes tell later stages which names appeared. A number token keeps its digits as written. The line and column record where the lexeme begins, so a later diagnostic can point to it.

A rule supplies a kind and a recognizer. Use `None` for the kind when a rule should consume text and emit nothing, as with whitespace. The recognizer takes the entire source and the current offset. It considers prefixes starting at that offset and returns the length of the longest one it accepts. A rule must report either zero for no match or a positive length within the remaining source. An empty match cannot be a successful rule because it would leave the cursor where it began.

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

## Select a rule and move the cursor

The selection loop implements the state updates from the trace. Each rule receives the original offset for this decision, including the rules visited after a candidate has been found. Moving the cursor when the first candidate appeared would ask later rules a different question.

The returned pair gives the scanner both the rule to use and the length to consume. A missing rule means that every candidate length was zero. In that case the scanner can report the error at the current cursor and its current coordinates.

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

A positive length identifies the lexeme as the slice from `offset` up to `offset + length`. The scanner yields a token with the current line and column if the winning rule has a kind. Because `scan` yields tokens one at a time, a caller can receive earlier tokens before asking for the next one and encountering an error.

Both emitting and skipping use the same cursor update. After a successful step, the offset is the end of the consumed slice and the line and column describe the next character. Recording token coordinates before the update gives the location of the token's first character.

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

## Describe spellings and runs

An operator such as `<=` has one spelling. The literal recognizer checks for that exact string at the offset and reports its full length if it fits. A name or number can have arbitrarily many spellings, so we describe those sets with patterns instead. Both kinds of recognizer answer the same question about a prefix, which lets the scanner use them in the same list.

The pattern builder compiles its description once. Its recognizer uses `match` with the supplied offset to require that the match start there. A match later in the input would skip characters the scanner has yet to account for. The end of a match is an offset in the source, so subtract the starting offset to get its length.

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

The whitespace pattern `[ \t\r\n]+` matches one or more consecutive spaces, tabs, carriage returns, or newlines. The number pattern `[0-9]+` matches one or more consecutive ASCII digits. In both, the greedy `+` consumes the whole matching run. The name pattern `[A-Za-z][A-Za-z0-9_]*` requires one ASCII letter, then consumes as many allowed continuation characters as it can. Its `*` permits zero continuation characters, so `a` matches, and the required first letter means the complete pattern still consumes at least one character.

For these patterns, consuming the full run gives the longest accepted prefix because there is no later requirement to satisfy. Pattern matching alone does not guarantee that property for arbitrary descriptions. For instance, Python's `re` tries alternatives in order, so a pattern such as `a|ab` can return length 1 on `ab`. The longest-length contract belongs to each recognizer. The scanner can compare only the lengths it receives.

Start with the basic rules for whitespace, names, whole numbers, and `<`. Adding a rule for `<=` changes the answers at offsets where those two characters appear together. The same selection loop and cursor update handle both rule sets.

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

## Practice

With `COMPARISON_RULES`, predict the token sequence for `a_2<=007`, including each spelling and starting column. Then try the same source with `BASIC_RULES`. Which tokens can you receive before a failure, and at which coordinate does it occur? Finally, use the extended rules on the source represented by `"a_2<=007\n  @"`. At what offset, line, and column does the scanner stop?

Write down your candidate lengths at the comparison operator before running the examples. This is the one decision where changing the rule list can change the next cursor position.

### Answer

With the extended rules the tokens are a name `a_2` at column 1, an operator `<=` at column 4, and a number `007` at column 6. The name's continuation accepts both the underscore and the digit. The number rule consumes all three digits and the token preserves the leading zeros. The two comparison rules offer lengths 1 and 2 at offset 3.

With the basic rules, the scanner yields the same name and then `<` at column 4. It next tries offset 4 and reports `(1,5) unexpected '='`. With the extended rules on the two-line source, the whitespace rule consumes the newline and both spaces in a single match. The scanner stops at offset 11 with `(2,3) unexpected '@'`.

The scanner can now give the next stage tokens with positions. The next question is whether those tokens form a program, and what structure the program has.
