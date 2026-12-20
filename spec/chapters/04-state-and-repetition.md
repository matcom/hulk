# State and repetition {#chap-state-and-repetition}

## Bindings and locations {#sec-bindings-and-locations}

The average in [Chapter 3](#sec-declaring-a-function) took two grades at once. If grades arrive one at a time, we can keep a running total.

```hulk
let mut total = 0 in {
    total := total + 80;
    total := total + 90;
    total / 2
}
```

The program yields 85. The `=` in the declaration initializes `total`. Each `:=` replaces its current value.

A plain `let` is read-only. Each evaluation of a `mut` binding creates a fresh writable *location*. Its type, inferred from the initializer or given by an annotation, stays fixed.

### Reading a value

```hulk
let mut total = 80, before = total in {
    total := total + 90;
    print(before @@ total)
}
```

This prints `80 170`. The name `before` keeps the value read before the write. The modifier `mut` applies only to the name that follows it. In `let mut a = 0, mut b = 0 in a := b := 1` both names are writable.

Function parameters are read-only. To update a local copy, write `let mut n = n in …` inside the function. The initializer reads the parameter. The new name [shadows](#sec-sequential-bindings) it. Assigning to the local cannot change the caller’s binding.

\newpage

## Assignment as an expression {#sec-assignment-as-an-expression}

We can display the new total as we update it.

```hulk
let mut total = 80 in {
    print(total := total + 90);
    total / 2
}
```

The program writes `170` and yields 85. An assignment returns the value just stored. Its static type is the type of the target.

In `x := e`, the nearest binding of `x` must be writable. HULK checks `e` against the type of that binding. Only a name can be a target in Part I. Both checks happen before execution, even for an assignment in a skipped branch.

| Expression | Result |
| --- | --- |
| `let x = 1 in x := 2` | Static error. The binding is read-only. |
| `let mut x = 1 in x := "2"` | Static error. The location holds numbers. |
| `let mut x = 1 in let x = 2 in x := 3` | Static error. The inner binding hides the writable one. |

### Order of writes

HULK identifies the target, evaluates the right operand once, then stores its value. If the operand [fails](#rule-checked-arithmetic) or never returns, the assignment makes no final write. Earlier writes by the operand still take effect.

```hulk
let mut total = 80 in
    total := total + (total := 90)
```

The left operand of `+` reads 80 before the inner assignment stores 90. The outer assignment stores and returns 170.

Assignment has the [lowest operator precedence](#app-precedence) and groups to the right. With two writable names, `a := b := debug(85)` reports once, writes `b` first and then `a`.

\newpage

## The while expression {#sec-the-while-expression}

Suppose the first exam has a score of 80 and each successive score is five points higher.

```hulk
let mut score = 80, mut total = 0 in
    while (score <= 90) {
        total := total + score;
        score := score + 5
    }
```

The total reaches 255, but the program returns **95**. The last expression in the body updates `score`. The loop returns the value of the last completed body when the next test is false.

In `while (condition) body`, the condition must be a `Boolean` and the body is one expression, often a block. HULK tests the condition before each iteration, including the first. A false test ends the loop. Its effects still occur. Like the body of a `let`, the loop body extends as far right as its enclosing expression permits. This also applies to `for`.

### When the body never runs {#rule-loop-result}

If the first test is false, the loop yields `()`. A loop can return its body’s value or `()`, so HULK infers the [union](#rule-if-infer) of the body type and `Unit`, even when the first condition is a constant. An expected type must accept both possibilities.

The loop above has type `Number ∪ Unit`. The same rule rejects `1 + (while (false) 42)` because `()` cannot be added to a number. To get a number even for an empty sequence, read the accumulator after the loop.

```hulk
let mut score = 80, mut total = 0 in {
    while (score <= 90) {
        total := total + score;
        score := score + 5
    };
    total
}
```

This version yields 255. Starting at 95 yields 0.

A failing test or body stops the loop and propagates the failure. A loop that keeps receiving `true` and completing its body [diverges](#rule-divergence). Neither case returns the last value.

\newpage

## Counting and ranges {#sec-counting-and-ranges}

When the number of grades is known, let a `for` expression supply the index.

```hulk
let mut total = 0 in {
    for (i in range(0, 3))
        total := total + (80 + 5 * i);
    total / 3
}
```

The three values of `i` are 0, 1 and 2. The program yields 85. A range includes its start and excludes its end. Each step adds one. If the start equals or exceeds the end, the range is empty.

### Evaluating the bounds {#rule-range-bounds}

```hulk
let mut limit = 3 in
    for (i in range(0, debug(limit))) {
        limit := 0;
        print(i)
    }
```

The diagnostic `limit = 3` appears once. Standard output receives 0, 1 and 2 on separate lines. Changing `limit` cannot shorten a traversal that has already started.

Each `for` evaluates its source once and starts a fresh traversal. As in any [call](#rule-call-eval), `range` evaluates the start and then the end. Only after both return does it validate their values.

For `Number` bounds, each value must be a whole number between −(2⁵³ − 1) and 2⁵³ − 1 inclusive. Invalid bounds fail before iteration, even for an empty range. Thus `range(0.5, debug(3))` reports `3 = 3` before failing. [Chapter 5](#sec-integers-and-naturals) introduces exact integer bounds.

Each iteration binds the next value to a fresh read-only name scoped to the body. The name can shadow an outer binding. The range expression still sees the outer binding.

A `for` expression follows the [same result rule](#rule-loop-result) as `while`. It yields the last body value on exhaustion and `()` for an empty traversal. A failure propagates immediately. [Chapter 10](#sec-the-general-for-expression) will extend traversal to collections.

\newpage

## Reasoning about state {#sec-reasoning-about-state}

A course may have no recorded grades. We can handle that case without dividing by zero.

```hulk
function report(count: Number) =>
    let mut total = 0 in {
        for (i in range(0, count))
            total := total + (80 + 5 * i);
        if (count > 0) print(total / count)
        else print("pending")
    };

{
    report(3);
    report(0)
}
```

The program writes `85` and `pending` on separate lines. Both calls return `()`. Each call initializes its own `total`. Only the first evaluates the division.

### Replacing a loop

For these two calls, replacing the `for` expression with the following expression preserves the report.

```hulk
let mut i = 0 in
    while (i < count) {
        total := total + (80 + 5 * i);
        i := i + 1
    }
```

At the start of each iteration, `i` is the number of grades already included in `total`. Both loops add the same next grade in the same order. Their final values differ for `count = 3`. The `for` yields 255 and the `while` yields 3. Here the enclosing block discards that value.

The replacement also assumes a valid, stable bound. Replacing `count` with `debug(count)` would produce one diagnostic in the range and four in the `while` test for three grades. Matching final totals alone cannot establish that two loops are interchangeable.
