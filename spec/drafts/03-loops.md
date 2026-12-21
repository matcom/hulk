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

The last expression in the body is `i := i + 1`, so the loop returns `4`.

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

This returns `9007199254740993`. The annotation gives the initializer type `Int`. The addition requires another `Int`, so the literal `1` also has type `Int`. Addition, subtraction and multiplication of two `Int` values produce an exact `Int`.

```hulk {id=counter-step}
let i: Int = 3, step = 1 in i + step
```

This is a type error. The initializer of `step` has no required type, so `step` is a `Number`. Write `step: Int = 1` to add two integers. Write `Number(i) + step` to use floating-point arithmetic and allow rounding. Converting the updated counter in the first example to `Number` rounds it back to `9007199254740992`.

Converting a `Number` to `Int` requires a finite integer value. The conversion returns a *result*. A result holds either a success value (`Ok`) or an error (`Err`).

```hulk {id=convert-count}
let n = 3.5 in Int(n)
```

The expression returns an `Err` because `3.5` is fractional. A caller can handle it and continue. Write `Int(n)!` to extract the integer on success and stop with a runtime error on failure. With `n = 3.0`, extraction gives the integer `3`.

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

## Ranges with a step

The two-argument form uses a step of one. A third `Int` argument sets the step explicitly. A positive step yields values below the upper bound. A negative step yields values above the final bound. If the starting value already fails the test, the range is empty.

A step of zero is invalid. The three-argument call returns `Result<Range, ZeroStep>`. A successful call holds a range. Use `!` to extract it when failure should stop the program.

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

## Euclid’s algorithm

To reduce 150:100, find the greatest common divisor. Euclid’s algorithm replaces the pair `(x, y)` with `(y, x % y)` until `y` is zero. The final value of `x` is the divisor.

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
