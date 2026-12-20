# Numbers, text and equality {#chap-numbers-text-and-equality}

## Integers and naturals {#sec-integers-and-naturals}

The [report](#sec-reasoning-about-state) accepts a `Number` and prints an average. We can separate the calculation from the report. The following function takes a nonnegative integer count and returns the exact total.

```hulk
function total(count: Nat): Nat =>
    let mut sum: Nat = 0 in {
        for (i in range(0, count))
            sum := sum + (80 + 5 * i);
        sum
    };

total(3)
```

This program yields the natural number 255. The call `total(2.5)` is a static error. With `total(0)` the range is empty and the result is 0.

| Type | Values |
| --- | --- |
| `Nat` | All integers from zero upwards |
| `Int` | All mathematical integers |
| `U8`, `U16`, `U32`, `U64` | With *n* bits, 0 through 2ⁿ − 1 |
| `I8`, `I16`, `I32`, `I64` | With *n* bits, −2ⁿ⁻¹ through 2ⁿ⁻¹ − 1 |

A fixed width limits the values a calculation can produce. For instance, `U8` can hold each grade and the sum above, but adding one more point would [overflow](#sec-conversions-and-arithmetic-failure).

### How literals acquire a type {#rule-numeric-literals}

Without a numeric context, `3` and `3.0` both have type `Number`. A decimal integer literal takes the required numeric type if its value fits. A decimal point or exponent, as in `3.0` or `3e2`, requires a floating-point type. A leading minus counts when checking the range of a signed literal. Thus `let x: I8 = -128 in x` is valid, but 128 would be out of range.

Arithmetic requires matching operand types. Where several types are possible, an expected numeric result type selects one. Otherwise a typed operand sets the type of a neighboring literal, including in comparisons. With no other constraint, arithmetic defaults to `Number`, as in [average](#sec-optional-annotations).

The bounds of `range` share an integer type or both have type `Number`. In `range(0, count)` the bound `count` gives the zero and the index type `Nat`. Integer ranges advance exactly. A nonempty `U8` range ending at 255 stops after the value 254. Exhaustion cannot overflow.

\newpage

## Floating-point numbers {#sec-floating-point-numbers}

The name `Number` is an alias for `F64`. It uses the IEEE 754 binary64 format. Use `F32` for binary32 when you need its smaller range and precision.

```hulk
let x: F32 = 16777216 in
    print((x + 1) - x)
```

The program prints `0`. At this magnitude the next larger `F32` value is 16777218. The exact sum lies halfway between them. HULK rounds to the nearest representable value. At a tie it chooses the one whose last stored binary digit is zero. Here that is 16777216. Changing the annotation to `F64` makes the program print `1`.

HULK rounds a floating-point literal directly to its type. It rounds each addition, subtraction, multiplication and division separately. Grouping and intermediate rounding matter. An implementation cannot combine operations if doing so changes the result. Gradual underflow retains subnormal values before rounding to zero.

### Exceptional results {#rule-floating-exceptions}

Floating-point operations can produce signed zeros, infinities and a value called *NaN* (not a number). These are values of the same floating-point type. They do not stop evaluation.

| Expression | Result |
| --- | --- |
| `1 / 0` | Positive infinity |
| `1 / -0.0` | Negative infinity |
| `0 / 0` | NaN |
| `(1 / 0) - (1 / 0)` | NaN |
| `0 * (1 / 0)` | NaN |

Floating overflow rounds to the infinity of the corresponding sign. A nonzero finite value divided by zero gives infinity, negative exactly when the signs differ. An invalid floating operation produces NaN. NaN propagates through the four basic arithmetic operations. Use `isNaN(x)` to recognize it and `isFinite(x)` to exclude both NaN and infinities. Each accepts either float type and returns a `Boolean`.

\newpage

### Printing a number {#rule-print-number}

```hulk
let mean = (80 + 81 + 83) / 3 in {
    print(mean);
    print(mean >= 81.5)
}
```

```text
81.33333333333333
false
```

For a finite nonzero float, `print` uses the fewest significant decimal digits that round back to that value at its own precision. Among equally short candidates, choose the closest to the exact value, breaking ties with an even last digit.

Use ordinary decimal notation when the leading digit’s decimal exponent is between −6 and 20 inclusive. Otherwise use one digit before the point, lowercase `e` and a decimal exponent with no leading zeros or plus sign. Omit an empty fractional part and its point.

| Expression | Text |
| --- | --- |
| `0.1 + 0.2` | `0.30000000000000004` |
| `1e-6` | `0.000001` |
| `1e-7` | `1e-7` |
| `1e21` | `1e21` |
| `0.0` and `-0.0` | `0` and `-0` |
| `1 / 0` and `-1 / 0` | `Infinity` and `-Infinity` |
| `0 / 0` | `NaN` |

Integers use decimal digits with a leading minus only for negative values. Numeric output is independent of locale. [Concatenation](#sec-text-and-observable-output) and the value side of [diagnostics](#rule-diagnostic-text) use these same representations.

\newpage

## Conversions and arithmetic failure {#sec-conversions-and-arithmetic-failure}

The following program keeps the total and the count exact until division.

```hulk
let total: Nat = 255, count: Nat = 3 in
    print(Number(total) / Number(count))
```

It prints `85`. HULK never implicitly promotes a value from one numeric type to another. Once a binding has a type, reading it in a different context cannot change that type.

Write the destination type as a call to convert a numeric value. A conversion evaluates its argument once. An integer destination requires a finite, integral value within range. A floating conversion rounds to the nearest value at the destination precision, breaking ties to even. Overflow yields infinity with the source sign. Conversions preserve the sign of zero and infinity. NaN converts to NaN.

| Expression | Outcome |
| --- | --- |
| `Int(3.0)` | The integer 3 |
| `Int(3.5)` | Failure. The fractional part is nonzero. |
| `U8(256)` | Failure. The number exceeds 255. |
| `F32(16777217)` | The float 16777216 |
| `let x: U8 = 256 in x` | Static error. The literal is out of range. |

A conversion supplies no expected type to its argument. For example, `Int(9007199254740993)` first rounds the argument to `Number`. Use `let x: Int = 9007199254740993 in x` to preserve the exact integer.

### Checked arithmetic {#rule-checked-arithmetic}

Addition, subtraction, multiplication, negation and remainder return the operand type. For integers, their results must fit that type. A result outside it fails during evaluation. This includes subtracting a larger natural from a smaller one. No operation wraps around silently.

```hulk
let mut n: U8 = 255 in {
    print(n);
    n := n + 1
}
```

The program writes `255`, then fails before the assignment can store a value. The same calculation in a skipped branch causes no failure. An out-of-range literal is a static error even in a skipped branch.

\newpage

### Quotients and remainders {#rule-remainder}

The operator `/` requires floating-point operands. Use `div(a, b)` for integers of the same type. With only integer literals and no other constraint, `div` selects `Int`. It returns their common type and truncates the quotient toward zero. Both integer division and integer remainder by zero fail. A quotient outside the result type also fails.

For finite operands and a nonzero divisor, `a % b` is the remainder after truncating the exact quotient toward zero. It has the sign of `a` when nonzero. HULK computes the remainder independently of whether that quotient fits.

| Expression | Result |
| --- | --- |
| `7 / 2` | 3.5 |
| `div(7, 2)` | 3 |
| `-7 % 2` | −1 |
| `7 % -2` | 1 |
| `-7.5 % 2` | −1.5 |
| `1 % 0` | NaN |

A floating remainder rounds once to the operand type. An exact zero keeps the dividend’s sign. A finite dividend modulo infinity gives the dividend. A zero divisor, infinite dividend or NaN operand gives NaN.

### Choosing where to round

Suppose we publish whole-number averages for two groups of two students each.

```hulk
let a: Nat = 161, b: Nat = 163 in {
    print(div(div(a, 2) + div(b, 2), 2));
    print(div(a + b, 4))
}
```

Dividing each group first discards two halves and gives 80. Adding first preserves them and gives 81.

\newpage

## Characters, strings and bytes {#sec-characters-strings-and-bytes}

To include student names in the report, we need to distinguish the text we display from the bytes we send.

```hulk
let name = "José" in {
    print(length(name));
    print(length(utf8(name)));
    print(slice(name, 0, 3))
}
```

```text
4
5
Jos
```

A `String` is an immutable sequence of Unicode scalar values. A `Char` holds one scalar value. Surrogate code points are invalid. The final `é` above is one scalar value encoded in two UTF-8 bytes.

The call `at(name, 3)` returns the `Char` for `é`. The call `slice(name, 3, 4)` returns a `String` containing it. Printing either writes the same character. A diagnostic encloses a character in single quotes and a string in double quotes. [Appendix B](#app-diagnostic-text) covers escaping.

### Indexing and conversion {#rule-text-index}

A `Bytes` value is an immutable sequence of `U8` values. Decode it explicitly before printing or inspecting it with `debug`. The functions `length`, `at` and `slice` accept both text and bytes. All positions start at zero and have type `Nat`.

| Call | Result |
| --- | --- |
| `length(s)` | Number of scalars or bytes, as a `Nat` |
| `at(s, i)` | Element at `i`, which must be less than the length |
| `slice(s, i, j)` | Same sequence type, including `i` and excluding `j` |
| `utf8(s)` | UTF-8 encoding of a `String` as `Bytes` |
| `decode(b)` | Strict UTF-8 decoding of `Bytes` as a `String` |

A slice requires `0 <= i`, `i <= j` and `j <= length(s)`. Equal bounds give the empty sequence. Invalid positions or invalid UTF-8 fail during evaluation. For example, `decode(slice(utf8("José"), 0, 4))` ends partway through `é` and fails.

A displayed character may comprise several scalars. A slice can separate a letter from a combining accent. Neither decoding nor slicing normalizes the text.

\newpage

## Equality and built-in operations {#sec-equality-and-built-in-operations}

The two spellings below can look identical. The first ends in a single `é`. The second ends in `e` followed by a combining acute accent.

```hulk
let a = "José", b = "Jose\u{301}" in {
    print(length(a) @@ length(b));
    print(a == b)
}
```

The output is `4 5` followed by `false` on the next line. In a string, `\u{301}` denotes the scalar with hexadecimal code point 301. A scalar escape requires one to six hexadecimal digits and a valid scalar value. An invalid escape is a static error.

### Comparing values {#rule-value-equality}

Equality and ordering both require operands of the same type that support the comparison. The table lists the available comparisons. HULK rejects `1 == "1"` and comparisons between distinct numeric types. A union permits comparison only if every possible operand pair supports it. Neither `Object` nor `Printable` alone supplies an equality rule.

| Values | Equality and ordering |
| --- | --- |
| Integers | Mathematical value and order |
| Floats | Numeric value and order, with the exceptions below |
| `Char` | Unicode scalar value |
| `String` and `Bytes` | Equal elements in order, compared lexicographically |
| `Boolean` and `Unit` | Equality only. Both occurrences of `()` are equal. |

Signed zeros compare equal. NaN compares unequal even to itself. Every ordered comparison involving NaN yields `false`. In all cases `!=` negates `==`.

These comparisons inspect values. They reveal nothing about whether two bindings occupy the same location. [Chapter 8](#sec-classes-and-instances) will introduce object identity.

\newpage

### Mathematical functions {#rule-math-builtins}

These functions take and return `Number` values. The constants `PI` and `E` are π and the base of natural logarithms rounded to `Number`.

| Expression | Meaning | Example |
| --- | --- | --- |
| `sqrt(x)` | Nonnegative square root | `sqrt(81)` yields 9 |
| `sin(x)`, `cos(x)` | Sine and cosine in radians | `cos(0)` yields 1 |
| `exp(x)` | Exponential with base `E` | `exp(0)` yields 1 |
| `log(b, x)` | Logarithm of `x` to base `b` | `log(2, 8)` yields 3 |

The power operator `^` takes two `Number` operands and returns a `Number`. With a zero base and a finite exponent, the result is 1 for exponent zero, zero for a positive exponent and infinity for a negative exponent. Zero and infinity take a negative sign only for a negative zero base and an odd integer exponent. Thus `(-0.0) ^ -1` yields `-Infinity`.

For finite inputs, `sqrt` of a negative number and a strictly negative base raised to a fractional power give NaN. The logarithm requires a positive argument and a positive base other than 1. Invalid inputs give NaN. Round valid results to the nearest `Number`, ties to even.

For these functions and powers, NaN inputs produce NaN. The square root of positive infinity is positive infinity. The function `exp` maps negative infinity to zero and positive infinity to itself. Other infinite inputs give NaN.

### Random draws {#rule-random-draws}

Drawing twice and using a draw twice are different operations.

```hulk
let x = rand() in print(x == x)
```

The program always prints `true`. In `rand() == rand()` the calls make separate draws. They can coincide.

Each call to `rand()` returns a `Number` chosen uniformly from the 2⁵³ values `k / 2^53` for integers `k` from 0 through 2⁵³ − 1. Zero is possible and 1 is excluded. No particular sequence is promised.

A random draw is an [observable effect](#sec-observable-effects), even if the program discards the value.
