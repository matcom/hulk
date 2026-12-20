# Names, scope and choice {#chap-names-scope-and-choice}

## Local bindings {#sec-local-bindings}

We can give the average from Chapter 1 a name and use it twice.

```hulk
let average = debug((80 + 90) / 2) in
    print("Average" @@ average @@ "Pass" @@ (average >= 60))
```

The diagnostic `(80 + 90) / 2 = 85` appears once. The program prints `Average 85 Pass true`.

In `let x = a in b`, HULK evaluates the *initializer* `a` once, even if `x` is unused. It binds `x` to the result and evaluates the *body* `b`. If the initializer fails or never returns, the body never runs. The body supplies the type and value of the `let` expression.

### Scope and type of a name {#rule-let}

HULK uses *lexical scope*. A binding covers the body and excludes its own initializer. As a complete program, `let x = x + 1 in x` is invalid because the initializer has no binding for `x`.

The body extends as far right as the enclosing expression allows. In `(let x = 6 in x) + 1` the parentheses put the addition outside the binding.

Without an annotation, the name takes the type inferred for the initializer independently of its uses. For example, `let x = 6 in x > 0` binds a `Number` and yields a `Boolean`.

## Sequential bindings {#sec-sequential-bindings}

HULK evaluates comma-separated initializers once each, from left to right. Each binding is visible in later initializers and in the body.

```hulk
let total = 80 + 90, average = total / 2 in average
```

This is equivalent in type, value and effects to `let total = 80 + 90 in (let average = total / 2 in average)`. Reversing the bindings would leave `total` undefined.

A new binding can *shadow* an earlier one, even with a different type. In `let x = 2, x = x + 3 in x * x` the second initializer reads the first `x`. The product uses the second and yields 25.

\newpage

## Blocks and sequencing {#sec-blocks-and-sequencing}

A *block* groups a sequence of expressions into one.

```hulk
let average = (80 + 90) / 2 in {
    print("Average" @@ average);
    average;
}
```

The block prints `Average 85` and returns 85. Its last expression supplies its type and value. Earlier expressions retain their effects.

### Separating expressions

A semicolon is required between consecutive expressions. A single semicolon may also follow the last expression. Adding or removing this trailing semicolon leaves the type, value and effects of the block unchanged.

| Block | Meaning |
| --- | --- |
| `{ 42 }` and `{ 42; }` | Both evaluate to 42. |
| `{ 1; 42 }` and `{ 1; 42; }` | Both discard 1 and evaluate to 42. |
| `{ 1 42 }` | Invalid. The separator is missing. |
| `{ 1;; 42 }` and `{ 42;; }` | Invalid. A semicolon cannot stand for an expression. |

The empty block `{}` has type `Unit` and yields `()` without any effects. In `{;}` there is no preceding expression, so the semicolon is invalid.

### Scope inside a block {#rule-block-eval}

```hulk
let x = 2 in {
    let x = x + 3 in print(x);
    print(x)
}
```

The first call writes `5`. The second lies outside the inner `let` and writes `2`. To share a binding across several expressions, put their block inside the `let`.

### Order of effects {#rule-debug-trace}

HULK evaluates each expression once in order. If one fails or never returns, later expressions never run. Earlier output remains observable.

In `{ print(1); debug(2); print(3) }` the diagnostic `2 = 2` goes to standard error between the lines `1` and `3` on standard output.

\newpage

## Conditions and short circuits {#sec-conditions-and-short-circuits}

A conditional is an expression. We can use it wherever we would use its result, including as the argument of a call.

```hulk
let average = (80 + 90) / 2 in
    print(if (average >= 60) "pass" else "fail")
```

The program writes `pass` followed by a line break.

In `if (c) a else b`, *c* is the *condition* and *a* and *b* are the *branches*. The condition requires parentheses. Every `if` requires an `else`. Each branch is a single expression, which may be a block.

The condition must have type `Boolean`. HULK checks both branches, even for a constant condition. Branches of the same type give the conditional that type, here `String`. See [Section 2.5](#sec-types-across-branches) for mixed types.

HULK evaluates the condition once. If it yields `true`, HULK evaluates *a*. If it yields `false`, HULK evaluates *b*. The conditional yields the value of the selected branch. A failure propagates to the enclosing expression. If the condition fails or never returns, neither branch runs.

### Several conditions

Add `elif` clauses to test more conditions.

```hulk
let average = (80 + 90) / 2 in
    if (average >= 90) "excellent"
    elif (average >= 60) "pass"
    else "fail"
```

The result is `"pass"`. Each `elif` introduces a conditional inside the preceding `else`. HULK evaluates conditions in order until one succeeds. At 90 the first test succeeds and the second never runs. If none succeeds, HULK evaluates the final `else` branch.

### Nested conditionals {#rule-if-grouping}

Each `else` completes the innermost unfinished `if`. Parentheses around a nested conditional are optional. These two expressions both yield 2.

```hulk
if (true) if (false) 1 else 2 else 3
if (true) (if (false) 1 else 2) else 3
```

The final branch extends as far to the right as the enclosing expression permits. In `if (true) 1 else 2 + 3` the addition belongs to the skipped branch. The result is 1. In `(if (true) 1 else 2) + 3` the result is 4.

\newpage

### Boolean operators {#rule-boolean-operators}

To test a range, combine two comparisons. Chaining them as `1 < x < 10` is invalid.

```hulk
let x = 7 in print(1 < x & x < 10)
```

The program prints `true`. In HULK, `&` and `|` are Boolean operators. They do not operate on the bits of a number. Every operand must have type `Boolean` and the result has type `Boolean`.

### Short circuits {#rule-short-circuit}

The following equivalences hold for Boolean operands, including the order of effects.

| Expression | Meaning | Equivalent conditional |
| --- | --- | --- |
| `!a` | Negation | `if (a) false else true` |
| `a & b` | Conjunction | `if (a) b else false` |
| `a \| b` | Disjunction | `if (a) true else b` |

Both binary operators skip the right operand when the left determines the result. In the following program the diagnostic appears only for scores of at least 60.

```hulk
let score = 85 in
    score >= 60 & debug(score < 90)
```

The program returns `true` and reports `score < 90 = true`. With `score = 50` it returns `false` silently.

HULK still checks the skipped operand. For example, `false & print("A")` is invalid because `print` returns `Unit`. Similarly, `false & 42` is invalid even though `if (false) 42 else false` is a valid conditional.

### Precedence

The operator `!` has the same precedence as unary `-`. Both bind more tightly than concatenation, so `!true @ "x"` means `(!true) @ "x"` and yields `"falsex"`. Writing `!(true @ "x")` would apply `!` to a string, a type error.

Comparisons bind more tightly than `&`, which binds more tightly than `|`. Both binary Boolean operators group to the left. Thus, `!a | b & c` means `(!a) | (b & c)`. [Appendix B](#app-precedence) lists the operators introduced so far.

\newpage

## Types across branches {#sec-types-across-branches}

The two branches of a conditional can have different types. Consider a report that shows a score or the word `"pending"`.

```hulk
let graded = true,
    result = if (graded) 85 else "pending"
in print(result)
```

Only one branch runs, but the type of `result` must account for both. The program writes `85`. Changing `graded` to `false` makes it write `pending`.

### Inference and checking {#rule-subsumption}

HULK uses *bidirectional typing*. It can infer the type of an expression from its parts or check the expression against a type required by its context. For example, addition requires both operands to be numbers.

An expression whose inferred type is a *subtype* of the expected type passes the check. A subtype can be used wherever its supertype is required. Every type is a subtype of itself, and subtyping is transitive. Both `Number` and `String` are subtypes of `Object`. Neither is a subtype of the other.

### Inferring a result type {#rule-if-infer}

With no expected type, HULK infers the *union* of the branch types. In our example the type of `result` is `Number ∪ String`, even when the condition is a constant. The selected value undergoes no conversion. We use ∪ in the book only. HULK has no union annotation syntax in this draft.

A union may be used where a type is expected exactly when every alternative is a subtype of that type. Each alternative is itself a subtype of the union. An operation on a union must be available for every alternative.

Each `elif` adds another branch. Order, grouping and repetition of alternatives make no difference. A supertype absorbs any of its subtypes, so `Number ∪ Number` is `Number` and `Number ∪ Object` is `Object`.

\newpage

### Checking against an expected type {#rule-if-check}

Try adding a bonus to the score before printing it.

```hulk
let graded = true in
    print(5 + (if (graded) 85 else "pending"))
```

The addition requires `Number`, so HULK checks both branches against `Number`. The string makes the program invalid. Put the addition inside the branch that has a score.

```hulk
let graded = true in
    print(if (graded) 85 + 5 else "pending")
```

This program writes `90`. Both branches meet the requirement of `print`.

An expected type for a `let` applies to its body. In a nonempty block it applies to the last expression. A *type annotation* in `let x: T = a in b` requires the initializer `a` to check against `T` and gives `x` type `T` throughout its scope.

### Printing through an annotation {#rule-printable}

```hulk
let result: Printable = if (true) 85 else "pending"
in print(result)
```

Both `Number` and `String` are subtypes of `Printable`. The annotation preserves printability. Replacing it with `Object` still permits both branches, but now `print(result)` is a static error. The same restriction applies to each operand of `@` and `@@`.

### Inspecting a value {#rule-debug-type}

An expected type passes through `debug` to its argument. Its static type must also guarantee a diagnostic representation. A union qualifies exactly when every alternative does. The same value can support different operations depending on the type we give the name.

| Binding | Type of `x` | `print(x)` | `debug(x)` |
| --- | --- | --- | --- |
| `let x = 85` | `Number` | Valid | Valid |
| `let x: Printable = 85` | `Printable` | Valid | Invalid |
| `let x: Object = 85` | `Object` | Invalid | Invalid |

Omit the annotation on `result` to keep both alternatives. Depending on the condition, `debug(result)` reports either `result = 85` or `result = "pending"` and returns the original value.
