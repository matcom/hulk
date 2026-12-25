# Loops

A loop evaluates an expression, its *body*, some number of times. Each evaluation is an *iteration*. A `while` decides whether to start another iteration by testing a condition. A `for` starts one iteration for each element of a sequence.

Both loops are expressions. When a loop finishes normally, it returns the last value of its body, or `()` if the body never ran. This distinction matters even in a program where we can tell in advance how many iterations there will be.

## The while expression

In `while (condition) body`, HULK evaluates the condition first. If it is true, HULK evaluates the body and goes back to the condition. If it is false, the loop ends. The condition must have type `Boolean`.

```hulk {id=count}
let mut i = 0 in
    while (debug(i < 3))
        i := i + 1
```

**Standard error**

```text {id=count-1-stderr}
{{case.count.1.stderr}}
```

The body runs with `i` equal to 0, 1 and 2. Each assignment changes the value the next test will see. The fourth test sees 3 and ends the loop.

A `while` that finishes normally after *n* iterations evaluates its condition *n* + 1 times. Any effects of the last test still occur. Moving `debug` from the condition to the body would give us only three traces. If the condition or the body fails, evaluation stops at the failure. There is no further test.

## Loop results

An assignment returns the value it stores. In the counting loop the three evaluations of the body return 1, 2 and 3. The loop returns the last of these values, `{{case.count.1.value}}`.

When the first test is false, there is no last value. The loop returns `()`, the only value of type `Unit`.

```hulk {id=empty}
while (false) 8 / 2
```

In either kind of loop, an unbraced body extends through a complete expression. Here the body is `8 / 2`. It has type `Number`. The loop has type `{{case.empty.1.type}}` and returns `{{case.empty.1.value}}`.

In general, if the body has type `T`, the loop has type `T | Unit`. As with the branches of a conditional, repeated alternatives count only once. A loop whose entire body is `print(0)` has type `Unit` whether it runs a thousand times or never.

Parentheses can put the division outside the loop.

```hulk {id=divide-loop}
(while (false) 8) / 2
```

Now the left operand can be `Unit`, so the division fails the type check. Replacing `false` with a condition we know will succeed on the first test still leaves `Unit` in the type. HULK also checks the body when the condition is always false.

```hulk {id=invalid-loop-body}
while (false) print(0) / 2
```

Here the division itself is inside the body. Its left operand has type `Unit`. HULK rejects the program before execution.

## Counting exactly

A common use of a loop is to compute a value one term at a time. To sum the integers from 1 through `n`, we can keep the next term in `i` and the sum of the preceding terms in `total`.

```hulk {id=sum-total}
let n = 3, mut i = 1, mut total = 0 in {
    while (i <= n) {
        total := total + i;
        i := i + 1;
    };
    total
}
```

The last assignment to `i` returns 4. That is the value of the loop. The enclosing block returns `total`, which is `{{case.sum-total.1.value}}`. With `n = 0` the block still returns a number, the initial value of `total`.

The relation between `i` and `total` explains why this works for every nonnegative integer `n`. At the first test there are no terms before 1, and their sum is zero. Each iteration adds the next term and advances `i` by one. At the next test, `total` again holds the sum of all the terms before `i`. A property that holds each time control reaches the test is a *loop invariant*.

The invariant tells us what the sum will be when the loop ends. To see that it ends, count the terms left to add. At each successful test there are `n - i + 1` terms left. Each iteration removes one. This argument depends on adding one to an integer always giving the next integer.

```hulk {id=exact-counter}
let mut i = 9007199254740992 in i := i + 1
```

The result is `{{case.exact-counter.1.value}}`. At this magnitude the gap between consecutive positive binary64 values is already two. HULK’s `Number` includes every integer, so the counter can still advance by one. The same rule applies if we write the initial value as `9007199254740992.0` or bind the increment to a name.

## Ranges

The counter in the sum visits a sequence we can describe before computing a single term. The expression `range(a, b)` describes the numbers starting at `a` and increasing by one while they remain strictly below `b`. The end is *exclusive*. To include `n` in the sum, we use `n + 1` as the end.

```hulk {id=bound}
let n = 3 in range(1, n + 1)
```

The result has type `Range` and displays as `{{case.bound.1.value}}`. Its three fields are the start, the end and the step. Displaying a range requires only these values, regardless of how many elements it describes.

Each traversal starts afresh at the first bound. A third argument specifies the step. A positive step takes us toward larger values and a negative step toward smaller ones. With a negative step we continue while the value is strictly *above* the end. Thus `range(5, 0, -2)` yields 5, 3 and 1. Both `range(5, 0)` and `range(0, 5, -2)` are empty.

All three arguments have type `Number`. HULK evaluates them once, from left to right, then checks that each is finite and the step is nonzero. Even an empty range must satisfy these requirements.

```hulk {id=zero-step}
range(debug(3), debug(3), debug(0))
```

**Standard error before failure**

```text {id=zero-step-1-stderr}
{{case.zero-step.1.stderr}}
```

The call fails at the third argument with `zero_step`. A nonfinite argument takes precedence. In `range(0, 1 / 0, 0)` the division gives `Infinity`, so the call fails at the second argument with `nonfinite_range`.

## The for expression

In `for (x in source) body`, HULK evaluates the source once. Each successive element supplies a fresh, read-only binding for `x` in the body. The next element comes from the traversal itself. We can now write the sum with a single mutable variable.

```hulk {id=range-sum}
let n = 3, mut total = 0 in {
    for (i in range(1, n + 1))
        total := total + i;
    total
}
```

The assignments return 1, 3 and 6. This time the loop and the block give the same value, `{{case.range-sum.1.value}}`. The distinction between them becomes visible again when the range is empty. The loop returns `()` and the block returns 0.

Each element of a range has type `Number`. The source is evaluated before the loop variable comes into scope. An outer variable with the same name can therefore supply a bound.

```hulk {id=range-shadow}
let i = 5 in {
    for (i in range(i, 0, -2)) print(i);
    print(i)
}
```

**Standard output**

```text {id=range-shadow-1-stdout}
{{case.range-shadow.1.stdout}}
```

The first three lines come from the successive bindings of the inner `i`. The last line comes from the outer `i`, which has kept its value throughout.

## Fractional steps and rounding

For integer bounds and an integer step, we can reproduce a range with a `while` that adds the step after each iteration. With a fractional step, that substitution can change how many times the body runs.

```hulk {id=indexed-count}
let mut count = 0 in {
    for (x in range(0, 1, 0.1))
        count := count + 1;
    count
}
```

This returns `{{case.indexed-count.1.value}}`. Now use a variable to hold the next value of `x`.

```hulk {id=added-count}
let mut count = 0, mut x = 0 in {
    while (x < 1) {
        count := count + 1;
        x := x + 0.1;
    };
    count
}
```

This returns `{{case.added-count.1.value}}`. The difference comes from what each loop remembers between iterations.

Both start with the same step. A finite binary fraction can be written as an integer divided by a power of two. One tenth cannot, because its reduced denominator contains a factor of five. The nearest binary64 value is slightly larger than one tenth. HULK prints it as `0.1` because reading that short decimal recovers the stored value.

The `while` keeps the result of the previous addition. Each addition rounds, and the next addition starts from that rounded result. After ten additions, `x` is still just below 1. The test succeeds once more.

A range keeps an exact integer index `k`, starting at zero. For start `a` and step `s`, the candidate at index `k` is the result of rounding the exact value of `a + k·s` once. In particular, the product has no separate rounding step. At index 10 the exact product is just above 1 and rounds to 1. That candidate fails the test.

| Index | Repeated addition | Range candidate |
| --- | --- | --- |
| 0 | 0 | 0 |
| 5 | 0.5 | 0.5 |
| 6 | 0.6 | 0.6000000000000001 |
| 9 | 0.8999999999999999 | 0.9 |
| 10 | 0.9999999999999999 | 1 |

The last row shows the first candidate the range excludes. The `while` still has one more addition to perform.

A small enough increment can even round away completely. At `9007199254740992`, adding `0.5` gives a value halfway between two representable integers. The tie goes to the even integer, so the result equals the starting value. Repeating that assignment would leave the counter there indefinitely.

```hulk {id=repeated-value}
let a = 9007199254740992 in
    for (x in range(a, a + 2, 0.5)) print(x)
```

**Standard output**

```text {id=repeated-value-1-stdout}
{{case.repeated-value.1.stdout}}
```

The first line is the starting value. The first half step rounds back to `a`. At index 2 the two half steps give exactly one, so the range yields `a + 1`. At index 3 the tie rounds to `a + 2`, the excluded end. The index advances even when the displayed value repeats. Appendix D proves that every valid range has finitely many elements.

## Nested loops

A loop body can itself be a loop. The inner loop evaluates its source each time the outer loop enters its body. We can use that fact to enumerate every unordered pair of distinct integers from 1 through 3 exactly once. Choose the larger member `i` first, then choose `j` from the integers below it.

```hulk {id=range-pairs}
for (i in range(1, 4))
    for (j in range(1, i))
        print(i @@ j)
```

**Standard output**

```text {id=range-pairs-1-stdout}
{{case.range-pairs.1.stdout}}
```

When `i` is 1, the inner range is empty. When `i` is 2, it contains only 1. When `i` is 3, it contains 1 and 2. Each pair has a unique larger member, so no pair can appear in two different outer iterations.

## Euclid’s algorithm

A range is useful when we can describe the values to visit in advance. In Euclid’s algorithm, each division tells us which division to perform next.

We want the greatest common divisor of two positive integers `x` and `y`. Write `x = qy + r`, where `q` is the integer quotient and `r` is the remainder `x % y`. Any common divisor of `x` and `y` divides `x - qy`, so it divides `r`. Conversely, any common divisor of `y` and `r` divides `qy + r`, so it divides `x`.

We can therefore replace the pair `(x, y)` with `(y, r)` and keep exactly the same common divisors. The set of common divisors is our loop invariant.

There are other ways to preserve that set. We could exchange the two numbers at every step and go on forever. The advantage of taking the remainder is that `0 <= r < y`. Each step makes the second nonnegative integer strictly smaller. Once it reaches zero, every divisor of the first integer also divides zero, so the first integer is the answer.

```hulk {id=gcd}
let mut x = 150, mut y = 100 in {
    while (y != 0) {
        let r = x % y in {
            x := y;
            y := r;
        }
    };
    x
}
```

The `let` saves the remainder while both operands still have their old values. Assigning `x := y` first would make the next remainder `y % y`, which is always zero here.

The successive pairs are `(150, 100)`, `(100, 50)` and `(50, 0)`. The last assignment returns 0. The block returns `{{case.gcd.1.value}}`. Dividing the original numbers by their greatest common divisor reduces the ratio 150:100 to 3:2.

The proof used the fact that the inputs are positive integers. The type `Number` also admits fractions, infinities and `NaN`. For a number `x`, the test `x % 1 == 0` checks that it is a finite integer. The additional test `x > 0` restricts it to the domain of the proof.

To reduce the ratio 150:100:75, we can first compute the greatest common divisor of 150 and 100, then repeat the same calculation with the result and 75. In the next chapter we give the calculation a name so we can use it twice.
