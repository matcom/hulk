# Expressions

An *expression* is a computation that produces a value when it finishes normally. In HULK, a function body, a conditional, a loop or an entire program can be a single expression.

Optional declarations precede the *entry expression* of a program. The final semicolon is optional.

```hulk {id=average}
(80 + 90) / 2
```

The expression has value `{{case.average.1.value}}`. A call to `print` displays that value.

```hulk {id=show-average}
print((80 + 90) / 2);
```

This program writes `{{case.show-average.1.stdout}}` followed by a newline and returns `{{case.show-average.1.value}}`, the only value of type `{{case.show-average.1.type}}`.

## Numbers and comparisons

Every numeric literal has type `Number`. Its spelling determines its value. For example, `2`, `2.0` and `2e0` all denote the same integer. In the average above, both the sum and the quotient have type `Number`.

HULK represents every integer exactly. For fractions it uses the nonintegral values of IEEE 754 binary64. Each operation rounds its exact finite result to the nearest representable value, with ties going to even. Appendix D gives the full rules.

Dividing `1` by `0` gives `Infinity`, dividing by `-0` gives `-Infinity`, and `0 / 0` gives `NaN`. All three results have type `Number`.

Arithmetic operators, from highest to lowest precedence, are `^`, unary `-`, then `* / %`, then `+ -`. Exponentiation associates to the right. The other binary operators associate to the left.

```hulk {id=power}
print(-2 ^ 2);
```

This prints `{{case.power.1.stdout}}`.

Comparisons return a `Boolean` (`true` or `false`). The operators `==` and `!=` test equality and inequality. HULK compares two numbers or two strings. Strings compare lexicographically by Unicode scalar value, so `"Z" < "a"` is true. Booleans and `Unit` support only equality and inequality. Comparing `1` with `"1"` is a type error. Comparisons cannot be chained.

```hulk {id=target}
print((80 + 91) / 2 >= 85.5);
```

This prints `{{case.target.1.stdout}}`.

Comparisons with `NaN` return `false` except for `!=`, which returns `true`.

## Strings

String literals use double quotes. The operators `@` and `@@` concatenate the printed forms of their operands. `@@` inserts one space between them. Both associate to the left and bind less tightly than arithmetic operators but more tightly than comparisons.

```hulk {id=percentage}
print("Average:" @@ (80 + 91) / 2 @ "%");
```

**Output**

```text {id=percentage-1-stdout}
{{case.percentage.1.stdout}}
```

`print`, `@` and `@@` use the same text for a value. Strings appear without quotes, Booleans as `true` or `false`, and `Unit` as `()`. The special numeric values print as `Infinity`, `-Infinity` and `NaN`.

## Reading a line and evaluation order

Here the label comes from standard input.

```hulk {id=read-label}
print(readLine()! @@ (80 + 91) / 2 @ "%");
```

**Input**

```text {id=read-label-1-stdin}
{{case.read-label.1.stdin}}
```

**Output**

```text {id=read-label-1-stdout}
{{case.read-label.1.stdout}}
```

`readLine()!` returns the line as a `String`, stripping only the line ending. A blank line gives `""`. The call `readLine()` returns an `Option<String>`. It gives `Some(line)` for a line and `None` at end of input. The postfix `!` extracts the line or stops execution with a runtime error on `None`.

HULK evaluates each required operand once, from left to right, before applying the operation. Thus `readLine()! @@ readLine()!` joins two lines in input order. A runtime error stops evaluation and preserves earlier output. Returning `None` alone does not stop evaluation.

## Inspecting an expression

Printing the sum changes the value that reaches the division.

```hulk {id=unit-error}
print(80 + 91) / 2;
```

The division requires a number, but `print` returns `{{case.show-average.1.type}}`. HULK checks types before execution, so this program never prints the sum.

The function `debug` preserves the value of the sum. It evaluates its argument once, writes the expression and its value to standard error, and returns the value.

```hulk {id=inspect-total}
print("Average:" @@ debug(80 + 91) / 2);
```

**Standard error**

```text {id=inspect-total-1-stderr}
{{case.inspect-total.1.stderr}}
```

**Standard output**

```text {id=inspect-total-1-stdout}
{{case.inspect-total.1.stdout}}
```

## Expression blocks

A block evaluates its expressions in order. Braces delimit the block, and semicolons separate its expressions. The last expression determines the block’s type and value, even with a trailing semicolon. An empty block `{}` has type `Unit` and value `()`.

```hulk {id=block}
print({
    print("Average:");
    (80 + 91) / 2;
});
```

**Output**

```text {id=block-1-stdout}
{{case.block.1.stdout}}
```
