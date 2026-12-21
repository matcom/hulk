# Variables and Conditionals

How do you print an average and test it against a target without computing it twice?

## Variables

Give the average a name with `let`.

```hulk {id=name-average}
let avg = debug((80 + 91) / 2) in
    print(avg @@ (avg >= 85));
```

**Standard error**

```text {id=name-average-1-stderr}
{{case.name-average.1.stderr}}
```

**Standard output**

```text {id=name-average-1-stdout}
{{case.name-average.1.stdout}}
```

Although `avg` appears twice after `in`, you see only one trace. HULK evaluates the *initializer* once, before the body, even if the body never uses the name.

HULK infers the type of `avg` from its initializer. Use a type annotation to require a particular type.

```hulk {id=typed-average}
let avg: Number = (80 + 91) / 2 in avg >= 85
```

The expression after `in` gives the whole `let` its type and value, here `{{case.typed-average.1.type}}` and `{{case.typed-average.1.value}}`.

HULK checks the initializer against the annotation before execution. Writing `"85"` instead of `(80 + 91) / 2` is a type error. The annotation cannot convert a string to a number.

## Scope and shadowing

Separate multiple bindings with commas. HULK evaluates them from left to right.

```hulk {id=shadow}
let x = 2, x = x + 3 in x * x
```

Which `x` does the addition use? A name becomes visible only after its initializer finishes. The addition uses `2`. The second binding then *shadows* the first, so the multiplication uses `5` twice and returns `{{case.shadow.1.value}}`.

Remove the first binding and the program fails to compile. The `x` in `x + 3` is now out of scope.

A binding is local to its `let`. The two bindings can even have different types.

```hulk {id=outer-name}
let x = 2 in {
    print(let x = "two" in x);
    print(x * x);
}
```

This prints `two` and then `4`. The inner `let` ends before the second call to `print`.

## Mutable variables and assignment

The two bindings in `let x = 2, x = x + 3 in x * x` are both read-only. To change the value of a single variable, declare it with `mut` and assign to it with `:=`.

```hulk {id=update-x}
let mut x = 2 in {
    x := x + 3;
    x * x;
}
```

This also returns `{{case.update-x.1.value}}`. What value does the assignment itself return?

```hulk {id=assignment-value}
let mut x = 2, step = 3 in {
    print(x := x + step);
    print(x * x);
}
```

**Output**

```text {id=assignment-value-1-stdout}
{{case.assignment-value.1.stdout}}
```

An assignment returns the value it stores and has the type of the destination. HULK finds the destination first, then evaluates the right side once. If that evaluation fails, the assignment makes no write.

Each `mut` applies only to the name that follows it. Here `step := 4` is an error because `step` is read-only. The type of `x` stays fixed, so `x := "five"` is also an error. HULK rejects both before execution.

Since an assignment returns a value, you can chain assignments. The operator `:=` has the lowest precedence and associates to the right.

```hulk {id=chained-assignment}
let mut x = 0, mut y = 0 in {
    x := y := 5;
    x + y;
}
```

HULK stores `5` in `y`, then in `x`. The sum is `{{case.chained-assignment.1.value}}`.

## Boolean operators

Comparisons cannot be chained. Use `&` (and) to test whether a score lies in a range, or `|` (or) to test whether it lies outside.

```hulk {id=valid-score}
let score = 85 in 0 <= score & score <= 100
```

```hulk {id=outside-range}
let score = 105 in score < 0 | score > 100
```

Both return `{{case.valid-score.1.value}}`. Prefix `!` negates a Boolean. Postfix `!` in `readLine()!` extracts the line.

Prefix `!` binds as tightly as unary minus. Comparisons bind more tightly than `&`, and `&` binds more tightly than `|`. Both operands of `&` and `|` must be Boolean.

```hulk {id=skip-right}
let score = -1 in 0 <= score & debug(score <= 100)
```

This returns `{{case.skip-right.1.value}}` without a trace. Both operators *short-circuit*. HULK skips the right operand of `&` when the left is false, and the right operand of `|` when the left is true. It still checks both operands before execution.

## Conditional expressions

Instead of printing `true` or `false`, report where the average falls relative to the target.

```hulk {id=compare-average}
let avg = (80 + 91) / 2,
    target = 85,
    result = if (avg > target) "above"
             elif (avg == target) "at"
             else "below"
in print(avg @@ result @@ "target");
```

**Output**

```text {id=compare-average-1-stdout}
{{case.compare-average.1.stdout}}
```

An `if` is an expression. Each condition must have type `Boolean`. HULK tests the conditions in order and stops at the first true one. It evaluates only the corresponding branch. If every condition is false, it evaluates the `else` branch.

You can write any number of `elif` branches. The final `else` is required. In a nested conditional, each `else` belongs to the nearest unfinished `if`.

In `if (true) 10 else 4 + 2`, the addition belongs to the final branch. The result is `10`. Write `(if (true) 10 else 4) + 2` to get `12`.

In the average program, change `91` to `90` and the program prints `85 at target`. With `89` it prints `84.5 below target`.

## Branch evaluation and types

Which calls to `debug` run here?

```hulk {id=skip-debug}
if (true) 85.5
elif (debug(2) > 0) 2
else debug(0)
```

Neither. The first condition is true, so the result is `{{case.skip-debug.1.value}}`. HULK skips the second condition as well as both remaining branch bodies.

Before execution, HULK checks every condition and every branch.

```hulk {id=invalid-branch}
if (true) 85.5 else print(0) / 2
```

Even though the condition is always true, the division is a type error. The result of `print(0)` is `Unit`.

The branches can have different types.

```hulk {id=union-result}
if (true) 1 else "error"
```

The value is the number `{{case.union-result.1.value}}`. HULK infers the *union* of all branch types, including `else`, even when the conditions are constant. Here the inferred type is `{{case.union-result.1.type}}`.

```hulk {id=union-division}
let x = if (true) 1 else "error" in x / 2
```

Division requires a number. The inferred type of `x` includes `String`, so HULK rejects the division before execution. Add `: Number` to the binding and HULK flags `x` at its declaration. Every branch of the initializer must now supply a number, and `"error"` is a string.
