# Variables and Conditionals

A variable gives a name to a value within a region of the program called its *scope*. A conditional expression selects a branch according to a Boolean condition and returns the value of that branch.

## Variables

A `let` expression binds a name to a value. Here `avg` holds the average, which the program displays and compares with a target.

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

Although `avg` appears twice after `in`, the trace contains only one line. HULK evaluates the *initializer* once, before the body, even if the body never uses the name.

HULK infers the type of `avg` from its initializer. A type annotation specifies the required type.

```hulk {id=typed-average}
let avg: Number = (80 + 91) / 2 in avg >= 85
```

The expression after `in` gives the whole `let` its type and value, here `{{case.typed-average.1.type}}` and `{{case.typed-average.1.value}}`.

HULK checks the initializer against the annotation before execution. Writing `"85"` instead of `(80 + 91) / 2` is a type error. The annotation cannot convert a string to a number.

## Scope and shadowing

Commas separate the bindings in a `let` expression. HULK evaluates them from left to right.

```hulk {id=shadow}
let x = 2, x = x + 3 in x * x
```

A name becomes visible only after its initializer finishes. The addition uses the first `x`, whose value is `2`. The second binding then *shadows* the first, so the multiplication uses `5` twice and returns `{{case.shadow.1.value}}`.

Without the first binding, the program fails to compile because the `x` in `x + 3` has no definition in scope.

A binding is local to its `let`. The two bindings can even have different types.

```hulk {id=outer-name}
let x = 2 in {
    print(let x = "two" in x);
    print(x * x);
}
```

This prints `two` and then `4`. The inner `let` ends before the second call to `print`.

## Mutable variables and assignment

The two bindings in `let x = 2, x = x + 3 in x * x` are both read-only. The keyword `mut` makes a variable writable. An assignment with `:=` changes its value.

```hulk {id=update-x}
let mut x = 2 in {
    x := x + 3;
    x * x;
}
```

This also returns `{{case.update-x.1.value}}`. The assignment itself returns `5`.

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

Each `mut` applies only to the name that follows it. Here `step := 4` is an error because `step` is read-only. The initial `2` gives `x` the fixed type `Number`, so `x := "five"` is also an error. HULK rejects both before execution.

Assignments can form a chain because each assignment returns a value. The operator `:=` has the lowest precedence and associates to the right.

```hulk {id=chained-assignment}
let mut x = 0, mut y = 0 in {
    x := y := 5;
    x + y;
}
```

HULK stores `5` in `y`, then in `x`. The sum is `{{case.chained-assignment.1.value}}`.

## Boolean operators

Comparisons cannot be chained. Two comparisons joined by `&` (and) test whether a score lies in a range. The corresponding test for a score outside the range uses `|` (or).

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

A conditional expression distinguishes three cases. The average can fall below the target, meet it exactly or exceed it.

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

A condition can change a variable. In `let mut x = 0 in { if ((x := 1) == 0) x := 2 else x := x + 3; x }`, the test stores 1 and returns false. The `else` branch sees 1 and stores 4. The final `x` returns 4. A skipped condition or branch makes no changes.

A conditional can have any number of `elif` branches. The final `else` is required. In a nested conditional, each `else` belongs to the nearest unfinished `if`.

In `if (true) 10 else 4 + 2`, the addition belongs to the final branch. The result is `10`. In `(if (true) 10 else 4) + 2`, the addition applies to the whole conditional and gives `12`.

With `90` in place of `91`, the program prints `85 at target`. With `89` it prints `84.5 below target`.

## Branch evaluation and types

```hulk {id=skip-debug}
if (true) 85.5
elif (debug(2) > 0) 2
else debug(0)
```

The first condition is true. The result is `{{case.skip-debug.1.value}}` and neither call to `debug` runs.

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

Here `x` holds one value at a time. Before execution, HULK checks the division for both possible types. Division requires a number, so the `String` alternative makes this a type error. With the annotation `: Number`, HULK flags `x` at its declaration. Every branch of the initializer must now supply a number, and `"error"` is a string.

A mutable variable keeps the type inferred from its initializer. In `let mut x = if (true) 1 else "error" in x := "retry"`, the assignment returns the string `"retry"` and has type `Number | String`. Assigning a number later would also be valid. Assigning a Boolean would fail the type check.
