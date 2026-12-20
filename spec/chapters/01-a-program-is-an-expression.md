# The Fundamentals {.part #part-i}

Two students take an exam. One scores 80 and the other 90. A program computes their average, 85. You run the program and the screen stays blank. Has the calculation failed?

In this part we will learn to answer that question by following the evaluation of an expression. We will distinguish the value an expression produces from the text it writes. We will also see why HULK can reject a program before it writes a single character, even when the error occurs in a branch that would never run.

The first examples fit on one line. As we introduce names, blocks and functions, we will keep asking the same questions. Which expression runs next? What does each name denote at that point? Which conclusions can we draw from the types alone?

The last two chapters of this part take up calculations that change a running total and the choice of a representation for the numbers involved. By then the difference between computing an average and displaying it will have a second consequence. Rounding a number for a report and rounding it before the next calculation can give different answers.

[01 · A program is an expression](#chap-a-program-is-an-expression){.part-chapter}

[02 · Names, scope and choice](#chap-names-scope-and-choice){.part-chapter}

[03 · Functions and recursion](#chap-functions-and-recursion){.part-chapter}

[04 · State and repetition](#chap-state-and-repetition){.part-chapter}

[05 · Numbers, text and equality](#chap-numbers-text-and-equality){.part-chapter}

\newpage

# A program is an expression {#chap-a-program-is-an-expression}

## Hello, HULK {#sec-hello-hulk}

HULK is a general-purpose programming language originally designed for teaching compiler construction at the University of Havana. Its name stands for *Havana University Language for Kompilers*.

HULK is designed to be learned incrementally. You can write a complete program with a single *expression*. An expression is a piece of code that can be evaluated to obtain a value.

The following is a valid HULK program.

```hulk
print("Hello world")
```

Running the program above writes the following line to standard output.

```text
Hello world
```

Notice that the program does not declare a `main` function. In HULK, an executable program consists of zero or more declarations followed by a single expression, called the *entry expression*. Execution begins by evaluating this expression. In the program above, the entry expression is a call to the built-in function `print`.

The final semicolon is optional. At the end of a file, `print("Hello world");` and `print("Hello world")` are equivalent.

Now remove the call to `print` and leave only its argument.

```hulk
"Hello world"
```

Is this still a valid program? If so, what does it print?

The string literal `"Hello world"` is itself an expression, so the program is valid. Evaluating it yields the string `Hello world`. Running the program produces no output.

The value of the entry expression is the *result* of the program. HULK does not automatically print this value.

\newpage

## Reading a program {#sec-reading-a-program}

The following program produces the same output as the first program in this chapter.

```hulk
print(
    "Hello world"    // This is the argument.
)
```

The parentheses delimit the argument of `print`. Notice that a single expression can occupy several lines.

A semicolon separates consecutive expressions in a block. A line break alone cannot separate them. As with the entry expression, the final semicolon is optional (see [Section 2.3](#sec-blocks-and-sequencing)).

Outside a string literal, `//` introduces a *comment* that extends to the end of the line. If we move the closing parenthesis to the end of the comment line, the call is incomplete.

Spaces, tabs, line breaks and comments can separate the individual symbols of a program. You can write `print ("Hello world")` with a space before the opening parenthesis. You cannot write `pr int` in place of `print`, since these are two separate names.

A name, also called an *identifier*, begins with a letter. The remaining characters may be letters, digits or underscores. HULK accepts Unicode letters, so `point_2`, `café`, `π` and `α2` are valid identifiers. Neither `_point` nor `2point` is valid. Identifiers are case-sensitive. Thus, `Print` and `print` are different names.

This draft leaves the exact Unicode character classes and the treatment of equivalent spellings open.

Inside a string literal, spaces and slashes are part of the string.

```hulk
print("Type \"//\" to begin a comment.")
```

Running this program produces the following output.

```text
Type "//" to begin a comment.
```

The sequence `\"` represents a double quote inside the string. Other *escape sequences* include `\n` for a line break, `\t` for a tab and `\\` for a single backslash.

When we write `print(e)` to describe the general form of a call, *e* stands for an expression. The parentheses belong to the call.

\newpage

### Writing a literate program {#rule-literate-prose}

We can include an explanation in the same file as the program.

```hulk
> # A greeting
>
> The following program writes **one line**.
> Try changing the greeting.

print("Hello world")
```

Running this program still writes just `Hello world` followed by a line break. A reader that displays the program as a document can render the heading and the explanation as Markdown and show the call as HULK code.

At the top level, `>` introduces a *documentation line* when it is the first character after any indentation and is followed by a space, a tab or the end of the line. The marker is recognized before the first declaration, between complete declarations and before the entry expression. A program with no declarations can start with documentation, as this one does.

Consecutive documentation lines form a *documentation block*. Remove the indentation, the marker and at most one following space or tab from each line. Keep the remaining characters and line breaks in order. A line containing just `>` contributes a blank line. The first unmarked line ends the block. Each line of prose needs its own marker, so deleting a blank line cannot turn the next declaration into prose.

HULK retains each block and its position in the source document. The text has no effect on typing or evaluation. A block cannot supply the entry expression. [Chapter 3](#sec-declaring-a-function) shows how to place blocks between declarations.

What happens if a line begins with `>` after the entry expression has started?

```hulk
2
> 1
```

The two lines form a single comparison, `2 > 1`, which yields `true`. The marker has no special meaning inside an expression or a declaration. You can still use `//` to comment on part of an expression.

\newpage

## Values and types {#sec-values-and-types}

Consider the following three expressions.

```hulk
42
"42"
42 == 42
```

Each line is a separate example. The first yields the number 42, the second a string containing the digits 4 and 2, and the third the Boolean value `true`.

Every expression in a valid HULK program has a *type*. The types of the three expressions above are `Number`, `String` and `Boolean`, respectively. The two values of type `Boolean` are `true` and `false`.

HULK is *statically typed*. Expressions are checked before the program runs. Determining the type of an expression from its parts and its context is called *type inference*.

Consider the expression `40 + 2`. Both operands have type `Number`, and adding two numbers produces a number. We will write this rule as follows.

```hulk-rule
a : Number      b : Number
──────────────────────────
a + b : Number
```

Read `a : Number` as “the expression *a* has type `Number`.” The statements above the line are the premises of the rule. When both hold, we can conclude the statement below the line.

What happens if we write `40 + "2"`? The second operand has type `String`. HULK does not implicitly convert it to a number, so the expression has a type error.

The type `Unit` has exactly one value. Its literal is `()`. A successful call to `print` returns this value. What does the following program print?

```hulk
print(print("Hello"))
```

```text
Hello
()
```

The inner call writes the first line and returns `()`. The outer call receives this value and writes the second line. All four types introduced here are *printable*. This means that each of their values has a textual representation.

In `print(40) + 2`, the left operand has type `Unit`. The addition is invalid, so HULK rejects the program before it prints anything.

\newpage

## Arithmetic and comparison {#sec-arithmetic-and-comparison}

What is the result of the following expression?

```hulk
2 + 3 * 4
```

Multiplication has higher *precedence* than addition, so the expression means `2 + (3 * 4)` and evaluates to 14. To perform the addition first, write `(2 + 3) * 4`. The result is now 20.

The following table lists the operators introduced in this section in order of decreasing precedence. Operators in the same row have the same precedence.

| Operators | Operation | Grouping |
| --- | --- | --- |
| `^` | Exponentiation | Right |
| `-` (one operand) | Negation | Right |
| `* / %` | Multiplication, division, remainder | Left |
| `+ -` | Addition, subtraction | Left |
| `< <= > >=` | Order comparisons | No chaining |
| `== !=` | Equality, inequality | No chaining |

The last column describes *associativity*. For example, `10 - 3 - 2` means `(10 - 3) - 2` and evaluates to 5. On the other hand, `2 ^ 3 ^ 2` means `2 ^ (3 ^ 2)` and evaluates to 512.

Notice that the minus sign in `-2 ^ 2` applies to the result of the power. The result is −4. To square the negative number, write `(-2) ^ 2`.

For operands of type `Number`, `/` denotes floating-point division. Thus, `7 / 2` yields 3.5. The expression `7 % 2` yields 1, the remainder of dividing 7 by 2.

Comparing two numbers yields a `Boolean`. For example, `2 + 3 * 4 == 14` yields `true`. Chaining comparisons as in `1 < 2 < 3` is invalid. [Section 2.4](#sec-conditions-and-short-circuits) shows how to combine comparisons.

Precedence determines grouping. HULK evaluates the left operand first. If it fails or never returns, HULK skips the right operand.

[Chapter 5](#chap-numbers-text-and-equality) will specify rounding, exceptional arithmetic such as `1 / 0`, remainders with negative operands such as `-7 % 2` and whether values of different types can be compared for equality, as in `1 == "1"`.

\newpage

## Text and observable output {#sec-text-and-observable-output}

The function `print` accepts a single printable value. It evaluates its argument once, writes the textual representation of the value to standard output, appends a line break and returns `()`. The static type of the argument must guarantee printability.

For a string, `print` writes the characters in the string without the enclosing quotes. The Boolean values are written as `true` and `false`. The program `print({})` prints `()`, the value of an empty block (see [Section 2.3](#sec-blocks-and-sequencing)).

### Writing numbers

What does `print(3.50)` write? The literals `3.50` and `3.5` denote the same value. In both cases, `print` writes `3.5` followed by a line break.

Each number has a default textual representation independent of the system locale. In ordinary decimal notation, HULK uses a period as the decimal separator, omits trailing zeros in the fractional part and omits the separator if the fractional part is zero.

| Program | Output |
| --- | --- |
| `print(42)` and `print(42.0)` | `42` |
| `print(3.50)` | `3.5` |
| `print(7 / 2)` | `3.5` |
| `print(1 / 4)` | `0.25` |

Chapter 5 will specify rounding, scientific notation, signed zero and exceptional values.

### Output traces

How many lines does `print("Hello\nworld")` write?

```text
Hello
world
```

One line break comes from the string and one from `print`. The sequence of characters written to standard output is the *output trace* of the program.

Both `print("Hello world")` and `print("Hello\nworld")` return `()`. Their output traces differ by one character. The space in the first becomes a line break in the second.

\newpage

### Concatenation

The expression `a @ b` concatenates the textual representations of two printable values. Writing `a @@ b` inserts one space, just as in `a @ " " @ b`.

Both operators accept any two printable operands and produce a `String`. The static type of each operand must guarantee printability. HULK evaluates each operand once, from left to right, and uses the same textual representation as `print`. Concatenation itself writes nothing to standard output. [Chapter 9](#sec-structural-protocols) will explain how a user-defined type can be printable.

| Expression | Value |
| --- | --- |
| `"Hello" @@ "world"` | `"Hello world"` |
| `1 @ 2` | `"12"` |
| `1 @@ 2` | `"1 2"` |
| `true @ false` | `"truefalse"` |
| `42 @ ()` | `"42()"` |
| `"x =" @@ 3.50` | `"x = 3.5"` |

Notice that neither operand of `1 @ 2` is a string. With `@` we can also combine a number and a string. Thus, `40 @ "2"` yields `"402"`, whereas `40 + "2"` is a type error.

Both concatenation operators group to the left. They have lower precedence than addition and higher precedence than comparisons. Consider the following program.

```hulk
print("The answer is" @@ 40 + 2)
```

The addition is performed first, so the program prints `The answer is 42`. What happens if we replace `+` with `@`?

```hulk
print("The answer is" @@ 40 @ 2)
```

The first concatenation produces the string `"The answer is 40"`. Appending the textual representation of 2 gives `"The answer is 402"`.

A separate operator for concatenation keeps the rules for addition independent of printability.

\newpage

### Inspecting an expression {#rule-debug}

Suppose we want to see the value of `2 * 3` while evaluating `1 + 2 * 3`. What happens if we write `1 + print(2 * 3)`?

The program is invalid. The call to `print` has type `Unit`, and addition requires two numbers. We can use `debug` instead.

```hulk
1 + debug(2 * 3)
```

The program yields 7 and writes nothing to standard output. It writes the following line to a separate channel called *standard error*.

```text
2 * 3 = 6
```

The predefined macro `debug(e)` evaluates *e* once. When *e* yields a value, `debug` writes the expression, an equals sign with one space on each side, the diagnostic representation of the value and a line break to standard error. It returns that same value. The type of `debug(e)` is the type of *e*.

Now inspect the entire sum as well.

```hulk
debug(1 + debug(2 * 3))
```

```text
2 * 3 = 6
1 + debug(2 * 3) = 7
```

The inner expression finishes first. Notice that the second line shows the expression we wrote, including the inner `debug`. An ordinary function receives a value. A *macro* also has access to the syntax of its argument. [Chapter 18](#sec-hygienic-macros) explains how macros work.

If *e* fails or never returns, the enclosing `debug` writes no line of its own. Any output already produced by *e* remains observable. A skipped expression produces no diagnostic. These rules apply in every build.

\newpage

### What appears in a diagnostic? {#rule-diagnostic-text}

Compare these two programs.

```hulk
print(debug("one\ntwo"))
```

```hulk
debug(print("one\ntwo"))
```

Both programs write `one` and `two` on separate lines to standard output. Both return `()`. Their diagnostics differ.

| Program | Line written to standard error |
| --- | --- |
| First | `"one\ntwo" = "one\ntwo"` |
| Second | `print("one\ntwo") = ()` |

In the first program `debug` sees a string. In the second it sees the result of `print`. The sequence `\n` in a diagnostic string consists of a backslash and the letter `n`. It keeps the string on one line.

Now compare `debug(3.50)` with `debug(3.5)`.

```text
3.50 = 3.5
3.5 = 3.5
```

The left side preserves the spelling of the expression. The right side shows its value. Numbers, Boolean values and `()` look just as they do with `print`. Strings appear in quotes. [Appendix B](#app-diagnostic-text) gives the exact rules for spacing and escapes.

The static type of the argument must guarantee a diagnostic representation. All four types introduced so far do. This requirement is separate from printability. [Section 2.5](#rule-printable) explains what happens when an expression can have values of several types.

The characters written to standard error form the *diagnostic trace*. [Section 2.3](#rule-debug-trace) shows how to record the order of writes to both channels.
