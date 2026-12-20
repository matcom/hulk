# The Fundamentals {.part #part-i}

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

[Appendix B](#app-surface-forms) will specify character classes and Unicode normalization.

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

```text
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
