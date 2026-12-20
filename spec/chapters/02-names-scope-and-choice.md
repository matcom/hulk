# Names, scope and choice {#chap-names-scope-and-choice}

## Local bindings {#sec-local-bindings}

How many lines does the following program print?

```hulk
let greeting = "Hello" in
    print(greeting @@ greeting)
```

The program calls `print` once. It writes the following line.

```text
Hello Hello
```

A *binding* associates a name with a value. In the expression `let x = a in b`, the expression *a* is the *initializer* and *b* is the *body*. Within the body, *x* refers to the value of the initializer unless another binding of *x* intervenes.

HULK evaluates the initializer once, then evaluates the body with the new binding. The value of the body is the value of the entire `let` expression. If the initializer fails or does not terminate, evaluation never reaches the body.

Now move the call to `print` into the initializer.

```hulk
let greeting = print("Hello") in
    print(greeting @@ greeting)
```

What does the second call receive?

```text
Hello
() ()
```

The first call writes `Hello` and returns `()`. Both occurrences of `greeting` refer to this value. Reading the name a second time does not repeat the call. Even `let greeting = print("Hello") in 42` writes the first line, although its body never uses `greeting`.

### Lexical scope

The region in which a binding is visible is its *scope*. HULK uses *lexical scope*. We can determine which binding a name refers to by reading the text of the program.

The scope of *x* in `let x = a in b` includes *b* and excludes *a*. In the complete program `let x = x + 1 in x`, the occurrence of `x` in the initializer has no binding. This is a static error.

\newpage

### Types and values of names {#rule-let}

What do we need to know about `x` to type the product? What do we need to evaluate it?

```hulk
let x = 6 in x * 7
```

A *typing context* Γ associates names with types. An *environment* ρ associates names with values. The symbol ↦ indicates a binding. Other names keep their previous bindings.

| Type checking | Evaluation |
| --- | --- |
| `Γ[x ↦ Number]` gives `x` type `Number`. | `ρ[x ↦ 6]` gives `x` the value 6. |
| The product has type `Number`. | The product yields 42. |

We read `Γ ⊢ a ⇒ A` as “in context Γ, we infer type *A* for expression *a*.” The rule **LET** gives the type of the entire expression.

```hulk-rule
Γ ⊢ a ⇒ A       Γ[x ↦ A] ⊢ b ⇒ B
────────────────────────────────
Γ ⊢ let x = a in b ⇒ B
```

First infer the type of the initializer independently of the body. Then infer the type of the body with the new binding. Here the body and the entire expression have type `Number`.

The judgment `ρ ⊢ e ⇓ v, τ` means that *e* evaluates successfully to *v* in ρ with [trace](#rule-debug-trace) τ. We omit the trace only when both channels are silent. We can omit ρ for a literal.

```hulk-formal
1.  6 ⇓ 6
2.  ρ[x ↦ 6] ⊢ x * 7 ⇓ 42
3.  ρ ⊢ let x = 6 in x * 7 ⇓ 42
```

### Substitution

We can also obtain the product by replacing `x` with `6` in the body. Only occurrences that refer to this binding are replaced. This operation is called *substitution*.

Suppose we want to replace `x` with the name `y` in `let y = 2 in x + y`. Writing `let y = 2 in y + y` would make the local binding capture the first `y`. If the outer `y` is 10, we obtain 4 instead of 12.

Rename the local `y` to an unused name first. The result of *capture-free substitution* is `let z = 2 in y + z`. Substituting an unevaluated call for a name could also repeat its effects, as we saw with `greeting`.

\newpage

## Sequential bindings {#sec-sequential-bindings}

What is the value of the following expression?

```hulk
let x = 2, x = x + 3 in x * x
```

Does the second initializer refer to the first `x`? Can we even use the same name twice?

A single `let` can introduce several bindings separated by commas. HULK evaluates the initializers once each, from left to right. Each binding is visible in later initializers and in the body until another binding hides it. The rule **LET.SEQ** defines the meaning of the comma by nesting one `let` expression inside another.

```hulk-formal
let x = a, y = b in c  ≡  let x = a in (let y = b in c)
```

The symbol ≡ means that the two forms have the same typing and behavior. The names *x* and *y* may coincide. For a longer list, repeat the rule from the left.

Our example is therefore equivalent to the following program.

```hulk
let x = 2 in
    let x = x + 3 in
        x * x
```

1. The first initializer yields 2. The outer binding associates `x` with 2.
2. The second initializer reads the outer `x`. Adding 3 gives 5.
3. In the inner body, both occurrences of `x` refer to the new binding. The product is 25.

When a new binding hides an earlier binding of the same name, we say that it *shadows* the earlier one. Shadowing leaves the outer binding intact. The two bindings may even have different types. In `let x = 2 in (let x = "two" in x)`, the inner body has type `String` and yields `"two"`.

In general, the body extends as far to the right as the enclosing expression allows. For example, `let x = 6 in x + 1` binds `x` throughout the sum. Parentheses can end the body earlier. In `(let x = 6 in x) + 1`, the addition takes place outside the binding.

The order matters. The program `let a = 6, b = a * 7 in b` yields 42. In `let b = a * 7, a = 6 in b` the name `a` has no binding when we check the first initializer.

\newpage

## Blocks and sequencing {#sec-blocks-and-sequencing}

How can a program print two lines if it has only one entry expression?

```hulk
{
    print("Hello");
    print("world")
}
```

The sequence of expressions enclosed in braces is a *block*. The block is itself the entry expression of this program. Running it writes two lines.

```text
Hello
world
```

HULK evaluates each expression once, in order. If one fails or does not terminate, the remaining expressions are never evaluated.

The type of a nonempty block is the type of its last expression. Its value, if evaluation completes, is the value of that expression. Earlier expressions retain their effects even though the block discards their values.

Consider the following program.

```hulk
print({
    print("Computing the answer");
    40 + 2;
})
```

The inner call writes the first line and returns `()`. The block discards this value and yields 42. The outer call writes the second line.

```text
Computing the answer
42
```

Which binding does each call to `print` use in the following block?

```hulk
let x = 2 in {
    let x = x + 3 in print(x);
    print(x)
}
```

The first call uses the inner binding and writes `5`. The second lies outside its scope, so it uses the outer binding and writes `2`.

\newpage

### Separating expressions

Notice the semicolon after `40 + 2` in the earlier example. A semicolon is required between consecutive expressions. A single semicolon may also follow the last expression. Adding or removing this trailing semicolon leaves the type, value and effects of the block unchanged.

| Block | Meaning |
| --- | --- |
| `{ 42 }` and `{ 42; }` | Both evaluate to 42. |
| `{ 1; 42 }` and `{ 1; 42; }` | Both discard 1 and evaluate to 42. |
| `{ 1 42 }` | Invalid. The separator is missing. |
| `{ 1;; 42 }` and `{ 42;; }` | Invalid. A semicolon cannot stand for an expression. |

The empty block `{}` has type `Unit` and yields `()` without any effects. In `{;}` there is no preceding expression, so the semicolon is invalid.

### The extent of a binding

Consider the following program.

```hulk
{
    let x = 6 in print(x);
    print(x * 7)
}
```

Does it print 6 before it fails?

The body of the `let` is the single expression `print(x)`. There is no binding for `x` in the second expression of the block. HULK rejects the entire program, so it prints nothing.

To use the same binding in both calls, make the block the body of the `let`.

```hulk
let x = 6 in {
    print(x);
    print(x * 7)
}
```

Running this program writes two lines.

```text
6
42
```

\newpage

### Recording the output of a block {#rule-block-eval}

Do the following two expressions have the same value? Do they have the same output trace?

```hulk
42
```

```hulk
{ print("Hello"); 42 }
```

Both yield 42. The first writes nothing. The second writes `Hello` followed by a line break. Let ε denote the empty trace. We can now record both results explicitly.

```hulk-formal
ρ ⊢ 42 ⇓ 42, ε
ρ ⊢ { print("Hello"); 42 } ⇓ 42, "Hello\n"
```

The rule **BLOCK.EVAL** describes the successful evaluation of a block with two expressions. We write `τ₁ · τ₂` for the first trace followed by the second, preserving the channel of each character.

```hulk-rule
ρ ⊢ a ⇓ v₁, τ₁        ρ ⊢ b ⇓ v₂, τ₂
────────────────────────────────────
ρ ⊢ { a; b } ⇓ v₂, τ₁ · τ₂
```

Evaluate *a* first, then *b*. Keep the value of *b* and both traces, in order. For a longer block, append the trace of each successive expression. The empty block yields `()` with trace ε.

The rule **LET.EVAL** combines traces in the same order. Only the body sees the new binding.

```hulk-rule
ρ ⊢ a ⇓ u, τ₁        ρ[x ↦ u] ⊢ b ⇓ v, τ₂
─────────────────────────────────────────
ρ ⊢ let x = a in b ⇓ v, τ₁ · τ₂
```

What happens when the initializer of a binding produces output?

```hulk
let x = print("A") in { print(x); x }
```

1. The initializer yields `()` with trace `"A\n"`. Bind `x` to `()`.
2. In this environment, `print(x)` yields `()` with trace `"()\n"`. Reading `x` yields `()` with trace ε. The block therefore yields `()` with trace `"()\n"`.
3. The trace of the `let` is the initializer's trace followed by the body's trace. The result is `()` and the complete trace is `"A\n()\n"`.

The judgment ⇓ describes an evaluation that finishes with a value. If evaluation fails or continues indefinitely, any output already written remains observable.

\newpage

### Recording diagnostics {#rule-debug-trace}

In what order does the following program write to the two channels?

```hulk
let x = debug(2 + 3) in {
    print(x);
    debug(x * x)
}
```

1. The initializer writes `2 + 3 = 5` to standard error and yields 5.
2. The call to `print` writes `5` to standard output and returns `()`.
3. The last expression writes `x * x = 25` to standard error and yields 25. This is the result of the block and of the program.

A *trace* records the characters written during evaluation, in order, together with the channel of each character. We write `"s"` for text sent to standard output and `D("s")` for text sent to standard error. The letter `D` belongs to our notation. It does not appear in the diagnostic.

By **LET.EVAL** and **BLOCK.EVAL**, the complete trace is

```hulk-formal
D("2 + 3 = 5\n") · "5\n" · D("x * x = 25\n")
```

Keeping only the characters sent to standard output gives the output trace `"5\n"`. Keeping only those sent to standard error gives the diagnostic trace `"2 + 3 = 5\nx * x = 25\n"`.

Let *line(e, v)* denote the [diagnostic text](#rule-diagnostic-text) for expression *e* and value *v*, including the final line break. The rule **DEBUG.EVAL** appends this line after the trace of the argument.

```hulk-rule
ρ ⊢ e ⇓ v, τ
───────────────────────────────────────────
ρ ⊢ debug(e) ⇓ v, τ · D(line(e, v))
```

For example, the premise for `debug(x * x)` in the block has value 25 and empty trace. The conclusion has the same value and trace `D("x * x = 25\n")`.

\newpage

## Conditions and short circuits {#sec-conditions-and-short-circuits}

What does the following program print?

```hulk
let n = 7 in
    print(if (n % 2 == 0) "even" else "odd")
```

The expression `n % 2 == 0` evaluates to `false`. The program writes `odd` followed by a line break.

In `if (c) a else b`, *c* is the *condition* and *a* and *b* are the *branches*. The condition requires parentheses. Every `if` requires an `else`. Each branch is a single expression, which may be a block.

The condition must have type `Boolean`. The program `if (1) 2 else 3` has a type error. HULK checks both branches, even when the condition is a constant. If both branches infer the same type, HULK infers that type for the conditional. The opening conditional therefore has type `String`. [Section 2.5](#sec-types-across-branches) covers branches of different types.

HULK evaluates the condition once. If it yields `true`, HULK evaluates *a*. If it yields `false`, HULK evaluates *b*. The conditional yields the value of the selected branch. A failure propagates to the enclosing expression. If the condition fails or never returns, neither branch runs.

### Several conditions

Suppose we want to distinguish zero from the other even numbers.

```hulk
let n = 0 in
    if (n == 0) print("zero")
    elif (n % 2 == 0) print("even")
    else print("odd")
```

Both comparisons would yield `true`. How many lines does the program write?

Only one. The first condition succeeds, so the program prints `zero`. It never evaluates the second condition. Each `elif` introduces a conditional inside the preceding `else` branch. The expression above has the same meaning as the following one.

```hulk
let n = 0 in
    if (n == 0) print("zero")
    else (if (n % 2 == 0) print("even") else print("odd"))
```

There may be any number of `elif` clauses. Conditions are evaluated in order until one succeeds. If all conditions yield `false`, HULK evaluates the final `else` branch.

\newpage

### Nested conditionals {#rule-if-grouping}

Which `else` belongs to the first `if`?

```hulk
if (true) if (false) 1 else 2 else 3
```

Each `else` belongs to the innermost `if` still awaiting its final branch. The first `else` completes the inner conditional. The second completes the outer one. Parentheses around a nested conditional are optional. Adding them makes the grouping explicit.

```hulk
if (true) (if (false) 1 else 2) else 3
```

The outer condition selects the inner conditional. Its condition is false, so the result is 2. The same grouping applies if we put each branch on a separate line.

As with the body of a `let`, the final branch extends as far to the right as the enclosing expression permits. Consider these two programs.

```hulk
if (true) 1 else 2 + 3
```

```hulk
(if (true) 1 else 2) + 3
```

The first program yields 1. The addition belongs to the branch that is skipped. In the second program the conditional yields 1 and the addition yields 4.

### Boolean operators {#rule-boolean-operators}

How can we test whether `x` lies strictly between 1 and 10? As we saw in [Section 1.4](#sec-arithmetic-and-comparison), the expression `1 < x < 10` is invalid.

```hulk
let x = 7 in print(1 < x & x < 10)
```

The operator `&` denotes *conjunction*. Both comparisons yield `true`, so the program prints `true`. The operator `|` denotes *disjunction* and `!` denotes *negation*. Every operand must have type `Boolean`. The result also has type `Boolean`.

\newpage

### Short circuits {#rule-short-circuit}

For expressions *a* and *b* of type `Boolean`, the following equivalences specify the result, the order of evaluation and the effects.

```hulk-formal
!a       ≡   if (a) false else true
a & b    ≡   if (a) b else false
a | b    ≡   if (a) true else b
```

These operators act on Boolean values. They do not operate on the individual bits of a number. The binary operators *short-circuit*. If the left operand determines the result, HULK skips the right operand, including any effects it would have produced.

Which operands does HULK evaluate in the following program?

```hulk
{
    debug(false) & debug(true);
    debug(false) | debug(true)
}
```

1. The conjunction evaluates its left operand and yields `false`. It skips `debug(true)`.
2. The disjunction evaluates both operands and yields `true`. This is the value of the block.

The program writes nothing to standard output. Standard error receives three lines.

```text
false = false
false = false
true = true
```

The Boolean premise matters. In `false & print("A")` the right operand has type `Unit`. The program is rejected before execution. Similarly, `false & 42` is invalid even though `if (false) 42 else false` is valid. [Section 2.5](#rule-if-infer) explains the type of the latter expression.

### Precedence

What does `!true @ "x"` mean? The operator `!` has the same precedence as unary `-`. Both bind more tightly than concatenation, so the expression means `(!true) @ "x"` and yields `"falsex"`. Writing `!(true @ "x")` would apply `!` to a string, a type error.

Comparisons bind more tightly than `&`, which binds more tightly than `|`. Both binary Boolean operators group to the left. Thus, `!a | b & c` means `(!a) | (b & c)`. [Appendix B](#app-precedence) lists the operators introduced so far.

\newpage

## Types across branches {#sec-types-across-branches}

Only one branch runs. What can we say about the result before we choose a branch?

```hulk
if (true) 42 else "42"
```

The program yields the number 42. Now use that conditional in an addition.

```hulk
1 + (if (true) 42 else "42")
```

HULK checks both branches even when the condition is a literal. The right operand must be a number, so the string `"42"` makes the addition invalid.

### Inference and checking {#rule-subsumption}

HULK uses *bidirectional typing*. In the first program we infer a type for the conditional. In the second we check it against the type required by addition.

| Judgment | Reading |
| --- | --- |
| `Γ ⊢ e ⇒ S` | In context Γ, infer type *S* for *e*. |
| `Γ ⊢ e ⇐ T` | In context Γ, check *e* against the expected type *T*. |

A type *S* is a *subtype* of *T*, written `S <: T`, if a value of *S* can be used wherever a value of *T* is required. Every type is a subtype of itself. Subtyping is transitive. If `S <: T` and `T <: U`, then `S <: U`.

For example, `Object` is a common *supertype* of `Number` and `String`. Both `Number <: Object` and `String <: Object` hold. Neither `String <: Number` nor `Number <: String` holds. [Chapter 8](#sec-single-inheritance) introduces the type hierarchy.

The rule **SUB** connects inference to checking. It is called *subsumption*.

```hulk-rule
Γ ⊢ e ⇒ S       S <: T
──────────────────────
Γ ⊢ e ⇐ T
```

We infer `Number` for `42`. Since `Number <: Number`, the literal checks against `Number`. Since `Number <: Object`, the same literal also checks against `Object`. In either case its value is the number 42.

\newpage

### Inferring a result type {#rule-if-infer}

Return to `if (true) 42 else "42"`. The type `Object` would tell us too little. We know that the result must be either a number or a string.

The *union* of two types *A* and *B* contains the values of either type. We write `A ∪ B` in the specification. The symbol ∪ is mathematical notation and cannot appear in a HULK type annotation.

When no expected type is supplied, the rule **IF.INFER** gives the conditional the union of the inferred branch types.

```hulk-rule
Γ ⊢ c ⇐ Boolean     Γ ⊢ a ⇒ A     Γ ⊢ b ⇒ B
───────────────────────────────────────────
Γ ⊢ if (c) a else b ⇒ A ∪ B
```

1. The condition `true` checks against `Boolean`.
2. The branches infer `Number` and `String`, respectively.
3. The conditional has type `Number ∪ String`. Evaluation selects the number 42. No conversion takes place.

When can we use a value of `A ∪ B` where a value of *T* is expected? Precisely when both `A <: T` and `B <: T` hold. Each alternative is itself a subtype of the union. Thus `Number ∪ String` is a subtype of `Object`.

### Simplifying unions

The order and grouping of alternatives do not matter. Repeating an alternative adds no values. We can also omit a type when another alternative already includes all its values.

```hulk-formal
A ∪ B       = B ∪ A
(A ∪ B) ∪ C = A ∪ (B ∪ C)
A ∪ A       = A
A ∪ B       = B              if A <: B
```

For example, `Number ∪ Number` is `Number`, as required by [Section 2.4](#sec-conditions-and-short-circuits). The union `Number ∪ Object` is `Object`. The conditional `if (false) 42 else false` has type `Number ∪ Boolean`. A chain of `elif` clauses gives a finite union by repeated applications of **IF.INFER**.

Forming a union grants no new permissions. For example, if one alternative cannot be copied, a value known only to have the union type cannot be copied either (see [Chapter 13](#chap-memory-ownership-and-lifetime)).

\newpage

### Checking against an expected type {#rule-if-check}

In `1 + (if (true) 42 else "42")`, the addition supplies the expected type `Number`. The rule **IF.CHECK** passes this requirement to both branches.

```hulk-rule
Γ ⊢ c ⇐ Boolean     Γ ⊢ a ⇐ T     Γ ⊢ b ⇐ T
───────────────────────────────────────────
Γ ⊢ if (c) a else b ⇐ T
```

The first branch checks against `Number`. The second infers `String` and `String` is not a subtype of `Number`. The last premise fails. Changing the second branch to `43` makes the program valid and the sum is 43.

An expected type for a `let` applies to its body. In a nonempty block it applies to the last expression. A *type annotation* supplies an expected type for an initializer.

```hulk
let x: Object = if (true) 42 else "42" in x
```

In `let x: T = a in b`, *a* must check against *T*. The name *x* has type *T* in *b*. Here both branches check against `Object`. The body has type `Object` and yields the number 42.

### Which values can we print? {#rule-printable}

Compare these two programs.

```hulk
print(if (true) 42 else "42")
```

```hulk
let x = if (true) 42 else "42" in print(x)
```

Both write `42` followed by a line break and return `()`. In the first, `print` requires each branch to be printable. In the second, HULK infers `Number ∪ String` for `x` independently of its use. A union guarantees printability exactly when every alternative does.

Can we still print `x` if we declare its type to be `Object`?

```hulk
let x: Object = if (true) 42 else "42" in print(x)
```

Here `Object` does not guarantee printability. The call is a static error, even in `let x: Object = 42 in print(x)`. Both `@` and `@@` impose the same static requirement on each operand.

Omit the annotation to keep the union, or use `Printable` to require printability. Both `Number` and `String` are subtypes of `Printable`. [Chapter 9](#sec-structural-protocols) explains how a type satisfies such a requirement.

\newpage

### Which values can we inspect? {#rule-debug-type}

When `print` writes `42`, can we tell whether the argument was a number or a string? Try replacing `print` with `debug`.

```hulk
let x = if (true) 42 else "42" in debug(x)
```

The result has type `Number ∪ String` and value 42. The diagnostic is `x = 42`. Changing the condition to `false` gives `x = "42"`. The quotes identify a string. Neither program writes to standard output.

Write *diagnostic(T)* when *T* guarantees a diagnostic representation. The rule **DEBUG** preserves the type of the argument.

```hulk-rule
Γ ⊢ e ⇒ T     diagnostic(T)
───────────────────────────
Γ ⊢ debug(e) ⇒ T
```

A union qualifies exactly when every alternative qualifies. Both `Number` and `String` do, so we can inspect `x` without knowing which branch will run. Neither `Object` nor `Printable` alone guarantees a diagnostic representation.

An expected type passes through `debug` to its argument. Compare the following bindings.

| Binding | Type of `x` | `print(x)` | `debug(x)` |
| --- | --- | --- | --- |
| `let x = 42` | `Number` | Valid | Valid |
| `let x: Printable = 42` | `Printable` | Valid | Invalid |
| `let x: Object = 42` | `Object` | Invalid | Invalid |

```hulk
let x = 42 in print(debug(x))
```

```hulk
let x: Printable = 42 in print(debug(x))
```

In the first program `x` has type `Number`. The diagnostic is `x = 42` and the output is `42`, each followed by a line break. The program returns `()`.

In the second program `x` has type `Printable`. HULK rejects `debug(x)` before execution. The expected type of an expression does not grant additional operations on its value.

\newpage

### Deriving the type, value and output {#worked-binding}

What are the type, value and output trace of this program?

```hulk
let x = if (2 < 3) 7 else "seven" in {
    print(x);
    x
}
```

We can answer the first question without evaluating the condition. Let Γ be the initial typing context. We will use *U* as an abbreviation for `Number ∪ String`.

**1.** Both `2` and `3` have type `Number`. The comparison therefore has type `Boolean`. By **SUB**, it checks against `Boolean`.

**2.** The two branches have types `Number` and `String`. By **IF.INFER**, the initializer has type *U*.

```hulk-rule
Γ ⊢ 2 < 3 ⇐ Boolean
Γ ⊢ 7 ⇒ Number    Γ ⊢ "seven" ⇒ String
─────────────────────────────────────
Γ ⊢ if (2 < 3) 7 else "seven" ⇒ U
```

**3.** In `Γ[x ↦ U]`, the name `x` has type *U*. Both alternatives are printable, so `print(x)` has type `Unit`. The last expression, `x`, has type *U*, so the block has type *U*.

**4.** Applying **LET** to the initializer and the body gives the entire program type `Number ∪ String`.

Now evaluate the same program in the initial environment ρ.

**1.** The comparison yields `true`. The selected branch yields 7. Neither expression writes anything. The initializer therefore yields 7 with trace ε.

**2.** In `ρ[x ↦ 7]`, the call writes `7` and a line break. Reading `x` again produces no output. Apply **BLOCK.EVAL**.

```hulk-rule
ρ[x ↦ 7] ⊢ print(x) ⇓ (), "7\n"
ρ[x ↦ 7] ⊢ x ⇓ 7, ε
────────────────────────────────────────
ρ[x ↦ 7] ⊢ { print(x); x } ⇓ 7, "7\n"
```

**3.** By **LET.EVAL**, the result is 7 and the trace is `ε · "7\n"`, or simply `"7\n"`. The block returns the number 7. Only the call to `print` writes it.

\newpage

### Exercise {#exercise-binding}

Reverse the comparison in the [preceding program](#worked-binding).

```hulk
let x = if (3 < 2) 7 else "seven" in {
    print(x);
    x
}
```

1. Which of the three answers change when we reverse the comparison?
2. Replace `let x =` with `let x: Printable =`. What is the type of the block now? Does the output change?
3. Replace `Printable` with `Object`. Does the initializer still check against the annotation? Does the program run?

Work out the type first. Then, for each valid program, give its value and output trace. Compare your answers with the [solution](#solution-binding) below.

### Solution {#solution-binding}

**1. Inferred binding.** The comparison still has type `Boolean`, and the branch types are unchanged. The initializer and the block both have type `Number ∪ String`.

This time the comparison yields `false`. The initializer yields the string `"seven"` with trace ε. The call writes the characters of the string followed by a line break. The final `x` yields the same string without writing it again. Both the value and the trace have changed.

**2. Printable binding.** The annotation supplies an expected type. By **IF.CHECK**, each branch must check against `Printable`. Both `Number` and `String` are subtypes of `Printable`, so both checks follow from **SUB**. The block now has type `Printable`. Its value and trace are unchanged.

**3. Object binding.** Both branches check against `Object`. The error occurs in the body. The argument of `print` has static type `Object`, which does not guarantee printability. HULK rejects the program before execution.

| Binding | Program type | Value | Output trace |
| --- | --- | --- | --- |
| Inferred | `Number ∪ String` | `"seven"` | `"seven\n"` |
| `Printable` | `Printable` | `"seven"` | `"seven\n"` |
| `Object` | Rejected | No result | No execution |
