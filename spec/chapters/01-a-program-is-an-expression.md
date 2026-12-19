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

Notice that we have written a single expression on three lines. A line break does not end an expression in HULK. The opening parenthesis after `print` introduces the argument of the call, and the closing parenthesis indicates where the call ends.

A semicolon separates consecutive expressions in a block. A line break alone cannot serve as a separator. As with the entry expression, the semicolon after the last expression in a block is optional. We will examine this rule in [Section 2.3](#sec-blocks-and-sequencing).

Outside a string literal, two consecutive slashes introduce a *comment*. The comment extends to the end of the line. In particular, if we move the closing parenthesis after the word `argument` on the same line, it becomes part of the comment and the call is incomplete.

Spaces, tabs, line breaks and comments can separate the individual symbols of a program. You can write `print ("Hello world")` with a space before the opening parenthesis. You cannot write `pr int` in place of `print`, since these are two separate names.

A name, also called an *identifier*, begins with a letter and may contain letters, digits and underscores. For example, `point`, `point2` and `point_2` are valid identifiers. HULK distinguishes uppercase and lowercase letters. Thus, `Print` and `print` are different names.

Inside a string literal, spaces and slashes are part of the string. Consider the following program.

```hulk
print("Type \"//\" to begin a comment.")
```

Running this program produces the following output.

```text
Type "//" to begin a comment.
```

The sequence `\"` represents a double quote inside the string. Other *escape sequences* include `\n` for a line break, `\t` for a tab and `\\` for a single backslash.

Throughout this book we will use expressions such as `print(e)` to describe a general form. In this notation, *e* stands for an expression supplied by the programmer. The parentheses belong to the call.

\newpage

## Values and types {#sec-values-and-types}

Consider the following three expressions.

```hulk
42
"42"
42 == 42
```

Each line is a separate example. The first expression evaluates to the number 42. The second evaluates to a string containing the digits 4 and 2. The third compares two numbers for equality and evaluates to `true`.

Every expression in a valid HULK program has a *type*. The type of an expression determines which operations you can perform on its value. The types of the three expressions above are `Number`, `String` and `Boolean`, respectively. The two values of type `Boolean` are `true` and `false`.

HULK is *statically typed*. The types of expressions are checked before the program runs. Notice that none of the examples above mentions a type. Determining a type from the expression and its context is called *type inference*.

Consider the following program.

```hulk
print(40 + 2)
```

Both operands have type `Number`, and adding two numbers produces a number. We will write this rule as follows.

```text
a : Number      b : Number
──────────────────────────
      a + b : Number
```

Read `a : Number` as “the expression *a* has type `Number`.” The statements above the line are the premises of the rule. When both hold, we can conclude the statement below the line.

What happens if we put quotes around the second operand?

```hulk
print(40 + "2")
```

The second operand now has type `String`. HULK does not implicitly convert it to a number. The program has a type error and is rejected before execution.

A call to `print` is itself an expression. Its type is `Unit`, a type with a single value. All successful calls to `print` return this same value, regardless of what they write. Thus, `print(40) + 2` also has a type error. It produces no output.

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
| `*` `/` `%` | Multiplication, division, remainder | Left |
| `+` `-` | Addition, subtraction | Left |
| `<` `<=` `>` `>=` | Order comparisons | No chaining |
| `==` `!=` | Equality, inequality | No chaining |

The last column describes *associativity*. For example, `10 - 3 - 2` means `(10 - 3) - 2` and evaluates to 5. On the other hand, `2 ^ 3 ^ 2` means `2 ^ (3 ^ 2)` and evaluates to 512.

Notice that the minus sign in `-2 ^ 2` applies to the result of the power. The result is −4. To square the negative number, write `(-2) ^ 2`.

For operands of type `Number`, `/` denotes floating-point division. Thus, `7 / 2` evaluates to 3.5. The expression `7 % 2` evaluates to 1, the remainder of dividing 7 by 2. Chapter 5 specifies rounding, exceptional values and the rules for the other numeric types.

A comparison of two numbers produces a value of type `Boolean`. For example, `2 + 3 * 4 == 14` evaluates to `true`. A sequence such as `1 < 2 < 3` is invalid. Section 2.4 explains how to combine two comparisons.

Precedence determines how operands are grouped. In each binary operation above, HULK evaluates the left operand first. If that evaluation fails or does not terminate, the right operand is never evaluated.

\newpage

## Text and observable output {#sec-text-and-observable-output}

The operator `@` concatenates two strings. For example, the following program prints `Hello world`.

```hulk
print("Hello" @ " " @ "world")
```

The expression `a @@ b` is equivalent to `a @ " " @ b`. It inserts one space between the strings. Thus, we can also write `print("Hello" @@ "world")`.

Both operators group to the left and have lower precedence than addition and higher precedence than comparisons. When one operand is a string and the other is a number, HULK uses the text representation of the number. Consider the following program.

```hulk
print("The answer is" @@ 40 + 2)
```

The addition is performed first, so the program prints `The answer is 42`. What happens if we replace `+` with `@`?

```hulk
print("The answer is" @@ 40 @ 2)
```

The first concatenation produces the string `"The answer is 40"`. Appending the text representation of 2 gives `"The answer is 402"`.

A call to `print` evaluates its argument once, writes its text representation to standard output and appends a line break. For a string, the text consists of the characters in the string, without the enclosing quotes. The Boolean values are written as `true` and `false`.

How many lines does `print("Hello\nworld")` write?

```text
Hello
world
```

The string contains one line break, and `print` supplies another.

We call the sequence of characters written to standard output the *output trace* of the program. The calls `print("Hello world")` and `print("Hello\nworld")` both return the single value of type `Unit`. Their output traces differ by one character. Where the first call writes a space, the second writes a line break.
