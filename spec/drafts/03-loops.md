# Loops

Both `while` and `for` are expressions. They return the last value of the body, or `()` if the body never runs.

## The while expression

A `while` condition must have type `Boolean`. HULK tests it before each iteration and stops when it is false. Use `debug` to trace the tests.

```hulk {id=sum-loop}
let n = 3, mut i = 1, mut total = 0 in
    while (debug(i <= n)) {
        total := total + i;
        i := i + 1;
    }
```

**Standard error**

```text {id=sum-loop-1-stderr}
i <= n = true
i <= n = true
i <= n = true
i <= n = false
```

The body runs three times. The fourth test ends the loop with `i = 4` and `total = 6`.

## Loop results

A loop returns the last value of its body. In the counting loop, `i := i + 1` returns `4` on the last iteration.

If the first test is false, the loop returns `()`, the only value of type `Unit`.

To return the sum, put the loop in a block and read `total` after the loop.

```hulk {id=sum-total}
let n = 3, mut i = 1, mut total = 0 in {
    while (i <= n) {
        total := total + i;
        i := i + 1;
    };
    total
}
```

This returns `6`. With `n = 0`, the body never runs and the block returns the initial value of `total`, `0`.

A runtime error stops the loop. A body of type `T` gives the loop type `T | Unit`.

```hulk {id=divide-loop}
let mut i = 1 in
    (while (i <= 3) i := i + 1) / 2
```

Even here the loop has type `Number | Unit`, so HULK rejects the division.

HULK also checks unreachable bodies. Dividing `Unit` is a type error, so nothing prints.

```hulk {id=invalid-loop-body}
while (false) print(0) / 2
```

An unbraced body is a complete expression. In `while (false) 8 / 2`, the division belongs to the body. In `(while (false) 8) / 2`, the division is a type error.

## Integer counters

The counter `i` and the accumulator `total` above have type `Number`. At sufficiently large values, adding one to a floating-point number can leave it unchanged. For example, `9007199254740992 + 1` rounds back to `9007199254740992`.

Use `Int` for an exact counter.

```hulk {id=exact-counter}
let mut i: Int = 9007199254740992 in
    i := i + 1
```

This returns `9007199254740993`. Unary minus, addition, subtraction and multiplication give exact `Int` results on integers. Binary arithmetic requires two operands of the same type. The operators `/` and `^` require two `Number` operands. For integer division use `div` and for the remainder use `%`.

```hulk {id=integer-division-rejected}
let i: Int = 5 in i / 2
```

HULK rejects the division before execution. Write `Number(i) / 2` to get `2.5`. Converting an integer to `Number` permits rounding. Converting the updated counter above rounds it back to `9007199254740992`.

## Contextual typing

An annotation, an assignment destination or a parameter can require an `Int`. HULK applies that requirement before defaulting an integer literal to `Number`.

```hulk {id=contextual-sum}
let n: Int = debug(2 + 2) in n
```

The annotation reaches both literals through `debug` and the addition. This returns the integer `4` and writes `2 + 2 = 4` to standard error. Adding a trace preserves the type of the expression.

An expected type passes through parentheses and `debug` to the enclosed expression, through a block to its last expression and through a conditional to each branch. An expected `Int` also reaches the operand of unary minus and both operands of `+`, `-` and `*`.

When an operation requires matching operands, either operand can supply the type of the other. With `i: Int`, the literals in `i + 1`, `1 + i` and `i != 0` all have type `Int`.

```hulk {id=counter-step}
let i: Int = 3, step = 1 in i + step
```

HULK fixes the type of each binding at its declaration. The initializer of `step` has no required type, so `step` is a `Number`. The addition is a type error. Write `step: Int = 1` to add two integers.

## Converting a count

Converting a `Number` to `Int` gives a `Result<Int, ConversionError>`. A result holds either a success value (`Ok`) or an error (`Err`).

```hulk {id=convert-count}
let n = 3.5 in Int(n)
```

This returns `Err(Fractional)`. Any finite value with a fractional part gives this error.

```hulk {id=convert-integral}
Int(3.0)
```

This returns `Ok(3)`. The conversion succeeds for every finite integer value. Both calls have the same result type.

```hulk {id=convert-nonfinite}
Int(0 / 0)
```

The division gives `NaN`. The conversion returns `Err(NonFinite)`, the same error as for either infinity.

```hulk {id=ignored-conversion}
let ignored = Int(3.5) in print(1)
```

This prints `1`. Returning `Err` allows evaluation to continue.

```hulk {id=extract-conversion}
let n = Int(3.5)! in print(n)
```

Here `!` stops execution with a runtime error before anything is printed. On success, `!` extracts the integer.

## Ranges

`range(start, end)` returns a `Range`. It yields consecutive integers starting at `start` and stopping before `end`. The arguments must have type `Int`, so the literals in `range(1, 4)` are integers. The range yields `1`, `2` and `3`. Each traversal starts again at the first bound. If `start >= end`, this two-argument range is empty.

```hulk {id=bound-type}
let n = 4 in range(1, n)
```

HULK rejects the `Number` argument before execution. Declare `n: Int = 4` or convert an existing `Number` explicitly with `range(1, Int(n)!)`.

## The for expression

A `for` expression evaluates its source once and runs the body once per element, in order. Each iteration introduces a new read-only binding local to the body. Of the types introduced so far, only `Range` supplies elements for a loop. Each element has type `Int`. As with `while`, an unbraced body is a complete expression.

```hulk {id=range-sum}
let mut total: Int = 0 in {
    for (i in range(1, 4))
        total := total + i;
    total
}
```

The block returns the integer `6`. The range supplies the successive values of `i`, so the only mutable variable is `total`.

A `for` with body type `T` has type `T | Unit`. It returns the last body value, or `()` for an empty source.

HULK checks the entire upper bound as an `Int` expression.

```hulk {id=exact-bound}
for (i in range(9007199254740992, 9007199254740992 + 1))
    print(i)
```

The upper bound is the exact integer `9007199254740993`. This prints `9007199254740992` once.

## Ranges with a step

The two-argument form uses a step of one. A third `Int` argument sets the step explicitly. A positive step yields values below the upper bound. A negative step yields values above the final bound. If the starting value already fails the test, the range is empty.

A step of zero is invalid. The three-argument call returns `Result<Range, ZeroStep>`. A nonzero step gives `Ok` with the range. Use `!` to extract it when failure should stop the program.

```hulk {id=range-shadow}
let i: Int = 5, odds = range(i, 0, -2)! in {
    for (i in odds) print(i);
    print(i);
}
```

**Output**

```text {id=range-shadow-1-stdout}
5
3
1
5
```

The final `print` uses the outer binding of `i`.

```hulk {id=range-validation}
let a: Int = 3, b: Int = 3, step: Int = 0 in
    range(debug(a), debug(b), debug(step))
```

HULK evaluates the arguments once, from left to right, then checks the step. The three traces are `a = 3`, `b = 3` and `step = 0`. The call returns `Err(ZeroStep)` even when the bounds are equal. Without `!`, this error is an ordinary result.

## Nested loops

The source of an inner loop can depend on the current value of the outer variable.

```hulk {id=range-pairs}
for (i in range(1, 4))
    for (j in range(1, i))
        print(i @@ j);
```

**Output**

```text {id=range-pairs-1-stdout}
2 1
3 1
3 2
```

HULK evaluates `range(1, i)` once per outer iteration. The first range is empty. The next two yield one and two elements respectively.

## Integer division and Euclid’s algorithm

To reduce 150:100, repeatedly replace `(x, y)` with `(y, x % y)` until `y` is zero. Then `x` is the greatest common divisor.

```hulk {id=gcd}
let mut x: Int = 150, mut y: Int = 100 in {
    while (y != 0) {
        let r = (x % y)! in {
            x := y;
            y := r;
        }
    };
    x
}
```

For `Int` operands, `div(x, y)` and `x % y` return `Result<Int, DivisionByZero>`. A zero divisor gives `Err(DivisionByZero)`. Otherwise the quotient truncates toward zero. The remainder has the sign of the dividend when nonzero. Here the loop tests `y != 0` before each remainder, so extraction always succeeds.

Each iteration binds `r` to the remainder before overwriting `x`. The successive pairs are `(150, 100)`, `(100, 50)` and `(50, 0)`. The loop returns `0` and the outer block returns `50`, giving the ratio 3:2.

With `y = 0` initially, the block returns `150` without evaluating `x % y`.
