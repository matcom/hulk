# Expressions

In HULK, a function body, a conditional, a loop or an entire program can be a single expression.

An executable program consists of zero or more declarations followed by an *entry expression*. The final semicolon is optional.

```hulk {id=average}
(80 + 90) / 2
```

Its value is `85`. To print it, write

```hulk {id=show-average}
print((80 + 90) / 2);
```

This program writes `85` followed by a newline and returns `()`, the only value of type `Unit`.

## Numbers and comparisons

Both integer and decimal literals default to `Number`, a double-precision floating-point type.

`*`, `/` and `%` bind more tightly than `+` and `-`. Operators at either level associate to the left. Exponentiation (`^`) associates to the right and binds more tightly than unary minus.

```hulk {id=power}
print(-2 ^ 2);  // -4
```

Comparisons return a `Boolean` (`true` or `false`). Use `==` and `!=` for equality and inequality. Comparisons cannot be chained.

```hulk {id=target}
print((80 + 91) / 2 >= 85.5);  // true
```

## Strings

String literals use double quotes. The operators `@` and `@@` concatenate the printed forms of their operands. `@@` inserts one space between them. Both associate to the left and bind less tightly than arithmetic operators but more tightly than comparisons.

```hulk {id=percentage}
print("Average:" @@ (80 + 91) / 2 @ "%");
```

**Output**

```text {id=percentage-1-stdout}
Average: 85.5%
```

## Reading a line

To read the label from standard input, replace `"Average:"` with `readLine()!`.

```hulk {id=read-label}
print(readLine()! @@ (80 + 91) / 2 @ "%");
```

**Input**

```text {id=read-label-1-stdin}
Midterm:
```

**Output**

```text {id=read-label-1-stdout}
Midterm: 85.5%
```

`readLine()!` returns the line as a `String`, stripping only the line ending. A blank line gives `""`. If there’s no line left to read, the postfix `!` causes a runtime error.

HULK evaluates each required operand once, from left to right. Thus `readLine()! @@ readLine()!` joins two lines in input order.

## Inspecting an expression

Suppose you want to see the sum before dividing it by two.

```hulk {id=unit-error}
print(80 + 91) / 2;
```

The division requires a number, but `print` returns `Unit`. HULK checks types before execution, so this program never prints `171`.

Use `debug` instead. It evaluates its argument once, writes the expression and its value to standard error, and returns the value.

```hulk {id=inspect-total}
print("Average:" @@ debug(80 + 91) / 2);
```

**Standard error**

```text {id=inspect-total-1-stderr}
80 + 91 = 171
```

**Standard output**

```text {id=inspect-total-1-stdout}
Average: 85.5
```

## Expression blocks

A block evaluates its expressions in order. Enclose them in braces and separate them with semicolons. The last expression determines the block’s type and value, even with a trailing semicolon. An empty block `{}` has type `Unit` and value `()`.

```hulk {id=block}
print({
    print("Average:");
    (80 + 91) / 2;
});
```

**Output**

```text {id=block-1-stdout}
Average:
85.5
```
