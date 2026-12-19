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

## Reading a program {#sec-reading-a-program .outline}

Names, whitespace, comments, literals, escapes, delimiters and notation for syntax.

## Values and types {#sec-values-and-types .outline}

Number, Boolean, String and Unit. Expressions, values and typing judgments.

## Arithmetic and comparison {#sec-arithmetic-and-comparison .outline}

Signs, powers, remainder, division, precedence, operand order and failure.

## Text and observable output {#sec-text-and-observable-output .outline}

Concatenation, text conversion, print and observable traces.
