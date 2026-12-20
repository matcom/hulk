# The Fundamentals {.part #part-i}

Two students take an exam. One scores 80 and the other 90. The following program computes their average.

```hulk
(80 + 90) / 2
```

Run it and the screen stays blank. To put the average in a report, we must say what to write.

```hulk
print("Average" @@ (80 + 90) / 2)
```

The second program writes `Average 85`. We will give the calculation a name, use it to choose a message and turn it into a function. Along the way, the distinction between computing a value and displaying it will determine where we can use each expression.

The last two chapters of this part will extend the calculation to a running total and examine how the choice of a number representation affects the result.

[01 · A program is an expression](#chap-a-program-is-an-expression){.part-chapter}

[02 · Names, scope and choice](#chap-names-scope-and-choice){.part-chapter}

[03 · Functions and recursion](#chap-functions-and-recursion){.part-chapter}

[04 · State and repetition](#chap-state-and-repetition){.part-chapter}

[05 · Numbers, text and equality](#chap-numbers-text-and-equality){.part-chapter}

\newpage

# A program is an expression {#chap-a-program-is-an-expression}

## Hello, HULK {#sec-hello-hulk}

HULK is a general-purpose programming language originally designed for teaching compiler construction at the University of Havana. Its name stands for *Havana University Language for Kompilers*.

A single expression can be a complete HULK program.

```hulk
print("Hello world")
```

Running the program above writes the following line to standard output.

```text
Hello world
```

An executable program consists of zero or more declarations followed by one *entry expression*. Execution starts with that expression, here a call to `print`. No `main` function is required. A single final semicolon is optional.

Now remove the call to `print` and leave only its argument.

```hulk
"Hello world"
```

This program is valid and produces no output. Its *result* is the string `"Hello world"`. HULK returns the value of the entry expression without automatically printing it.

\newpage

## Reading a program {#sec-reading-a-program}

An expression can span several lines.

```hulk
print(
    "Hello world"    // This is the argument.
)
```

Outside a string, `//` starts a comment that runs to the end of the line. Spaces, tabs, line breaks and comments separate tokens. You can write `print ("Hello world")`, but `pr int` is two names. A line break cannot replace the semicolon between expressions in a [block](#sec-blocks-and-sequencing).

An *identifier* begins with a letter, followed by letters, digits or underscores. HULK accepts Unicode letters. Names such as `point_2`, `café` and `π` are valid. Neither `_point` nor `2point` is valid. Case matters, so `Print` and `print` are different names. [Appendix G](#app-compatibility-and-open-decisions) lists open Unicode questions.

Inside a string, `//` represents two slashes. Use `\"` for a double quote, `\\` for a backslash, `\n` for a line break and `\t` for a tab.

### Writing a literate program {#rule-literate-prose}

A HULK source file can include Markdown.

```hulk
> # A greeting
>
> The following program writes **one line**.
> Try changing the greeting.

print("Hello world")
```

Before the first declaration, [between declarations](#sec-mutually-recursive-definitions) or before the entry expression, a line of documentation starts with `>` after any indentation. A space, tab or end of line must follow it.

Consecutive marked lines form a block. Remove the indentation, the marker and at most one following space or tab per line. Preserve everything else, including line breaks. A lone `>` contributes a blank line. The first unmarked line ends the block.

HULK retains the text and its position without affecting typing or evaluation. Documentation cannot replace the entry expression. Inside a declaration or expression, `>` remains a comparison operator.

```hulk
2
> 1
```

This program yields `true`.

\newpage

## Values and types {#sec-values-and-types}

Every expression in a valid program has a *type*. For example, `42` has type `Number`, `"42"` has type `String` and `42 == 42` has type `Boolean`. The Boolean values are `true` and `false`.

HULK is *statically typed*. Expressions are checked before the program runs. Determining the type of an expression from its parts and its context is called *type inference*.

In `40 + 2`, both operands have type `Number` and the sum has type `Number`. In `40 + "2"`, the second operand has type `String`. HULK rejects the addition. It never converts the string to a number implicitly.

A successful call to `print` returns `()`, the only value of type `Unit`. We can print it too.

```hulk
print(print("Hello"))
```

```text
Hello
()
```

The inner call writes `Hello`. The outer call writes its return value. All four types introduced here are *printable*. Each value has a textual representation.

In `print(40) + 2`, the left operand has type `Unit`. HULK rejects the addition before anything is printed.

\newpage

## Arithmetic and comparison {#sec-arithmetic-and-comparison}

The arithmetic operators take numbers and return a number. For example, `(80 + 90) / 2` yields 85. Without the parentheses, division takes precedence and `80 + 90 / 2` yields 125.

Higher rows bind more tightly.

| Operators | Operation | Grouping |
| --- | --- | --- |
| `^` | Exponentiation | Right |
| `-` (one operand) | Negation | Right |
| `* / %` | Multiplication, division, remainder | Left |
| `+ -` | Addition, subtraction | Left |
| `< <= > >=` | Order comparisons | No chaining |
| `== !=` | Equality, inequality | No chaining |

Subtraction groups to the left, so `10 - 3 - 2` yields 5. Exponentiation groups to the right, so `2 ^ 3 ^ 2` yields 512. In `-2 ^ 2` the negation comes last, giving −4. To square the negative number, write `(-2) ^ 2`.

Division is floating-point. For example, `7 / 2` yields 3.5 and the remainder `7 % 2` is 1. Comparing numbers yields a `Boolean`. Chaining comparisons as in `1 < 2 < 3` is invalid. [Section 2.4](#sec-conditions-and-short-circuits) shows how to combine them.

Precedence determines grouping. HULK evaluates the left operand first. If it fails or never returns, HULK skips the right operand.

[Chapter 5](#chap-numbers-text-and-equality) will address open cases such as `1 / 0`, `-7 % 2` and `1 == "1"`.

\newpage

## Text and observable output {#sec-text-and-observable-output}

The function `print(e)` evaluates its argument once, writes its text to standard output, adds a line break and returns `()`. The argument’s static type must guarantee printability.

| Argument | Text before the final line break |
| --- | --- |
| `"Hello\nworld"` | `Hello` and `world` on separate lines, without quotes |
| `true` or `false` | `true` or `false` |
| `()` or the [empty block](#sec-blocks-and-sequencing) `{}` | `()` |
| `42.0` | `42` |
| `3.50` or `7 / 2` | `3.5` |

Ordinary decimal output uses a period regardless of locale. HULK drops trailing fractional zeros and drops the period if no fractional digits remain. See [Appendix G](#app-compatibility-and-open-decisions) for open formatting decisions.

### Concatenation

The expression `a @ b` joins the text of two printable values. The operator `@@` inserts one space. For example, `1 @ 2` yields `"12"` and `1 @@ 2` yields `"1 2"`.

Both operators evaluate their operands once from left to right. Each operand must meet the same static requirement as `print`. Concatenation uses the same representations and yields a `String` without writing it.

Both operators group to the left, below addition and above comparisons. Compare these two independent calls.

```hulk
print("The answer is" @@ 40 + 2)
print("The answer is" @@ 40 @ 2)
```

The first writes `The answer is 42`. The second joins `"The answer is 40"` and `"2"` to write `The answer is 402`.

A separate operator for concatenation keeps the rules for addition independent of printability.

\newpage

### Inspecting an expression {#rule-debug}

To inspect a product in a sum, use `debug`. Replacing the product with `print(2 * 3)` would give the addition a `Unit` operand.

```hulk
debug(1 + debug(2 * 3))
```

The program yields 7 and writes two lines to *standard error*. Standard output stays empty.

```text
2 * 3 = 6
1 + debug(2 * 3) = 7
```

The predefined macro `debug(e)` evaluates `e` once and preserves its type and value. A [macro](#sec-hygienic-macros) can also see its argument’s syntax. Notice that the second line includes the inner call.

Only a completed evaluation produces a diagnostic. If `e` fails or never returns, the outer `debug` adds no line. Earlier output remains observable. Skipped calls write nothing. These rules apply in every build.

### Diagnostic text {#rule-diagnostic-text}

Each line shows the expression and its value separated by an equals sign with one space on each side. Strings appear in quotes.

| Expression | Line on standard error |
| --- | --- |
| `debug(3.50)` | `3.50 = 3.5` |
| `print(debug("one\ntwo"))` | `"one\ntwo" = "one\ntwo"` |
| `debug(print("one\ntwo"))` | `print("one\ntwo") = ()` |

The last two programs both write `one` and `two` on separate lines to standard output. One inspects the argument of `print`, the other its result. [Appendix B](#app-diagnostic-text) gives the exact spacing and escape rules.

The argument’s static type must guarantee a [diagnostic representation](#rule-debug-type). All four types introduced here do. Printability alone is insufficient.

[Section 2.3](#rule-debug-trace) shows how diagnostics and ordinary output interleave.
