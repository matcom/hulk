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

Consider the following program.

```hulk
let x = 6 in x * 7
```

To determine the type of `x * 7`, we need the type of `x`. To evaluate the product, we need its value. We record these two kinds of information separately.

A *typing context* Γ associates names with types. We read `Γ ⊢ a : A` as “in the context Γ, the expression *a* has type *A*.” We write `Γ[x ↦ A]` for the context in which *x* has type *A* and all other names retain their previous types.

The rule **LET** gives the type of the entire expression.

```text
Γ ⊢ a : A       Γ[x ↦ A] ⊢ b : B
────────────────────────────────
      Γ ⊢ let x = a in b : B
```

First type the initializer in the original context. Then use its type for *x* when typing the body. In the example, `6` has type `Number`. With `x` of type `Number`, the product has type `Number`, and so does the entire expression.

An *environment* ρ associates names with values in the programs of this chapter. The judgment `ρ ⊢ e ⇓ v` means that *e* evaluates to *v* in ρ. We omit ρ for a literal. As with Γ, the notation `ρ[x ↦ 6]` gives *x* a new binding.

```text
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

```text
let x = a, y = b in c  ≡  let x = a in (let y = b in c)
```

The symbol ≡ means that the two forms are equivalent. The names *x* and *y* may coincide. For a longer list, apply the rule repeatedly, starting with the first binding.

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

## Conditions and short circuits {#sec-conditions-and-short-circuits}

What does the following program print?

```hulk
let n = 7 in
    print(if (n % 2 == 0) "even" else "odd")
```

The expression `n % 2 == 0` evaluates to `false`. The argument of `print` is therefore the string `"odd"`, and the program writes `odd` followed by a line break.

In `if (c) a else b`, *c* is the *condition* and *a* and *b* are the *branches*. The parentheses around the condition and the `else` branch are required. Each branch is a single expression. As usual, that expression can be a block.

The condition must have type `Boolean`. The program `if (1) 2 else 3` has a type error. HULK provides no implicit conversion from a number to a Boolean value.

HULK evaluates the condition once. If the result is `true`, HULK evaluates *a*. If it is `false`, HULK evaluates *b*. The conditional yields the value of the selected branch. A failure in that branch propagates to the enclosing expression. If the condition fails or does not terminate, neither branch runs.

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

### Boolean operators {#rule-boolean-operators}

The expression `1 < x < 10` is invalid, as we saw in [Section 1.4](#sec-arithmetic-and-comparison). How can we test whether `x` lies strictly between 1 and 10?

```hulk
let x = 7 in print(1 < x & x < 10)
```

The operator `&` denotes *conjunction*. The two comparisons yield `true`, so the program prints `true`. The operator `|` denotes *disjunction* and `!` denotes *negation*. Each operand must have type `Boolean`. The result also has type `Boolean`.

The following equivalences specify the result, the order of evaluation and which operands HULK evaluates.

```text
!a       ≡   if (a) false else true
a & b    ≡   if (a) b else false
a | b    ≡   if (a) true else b
```

The binary operators *short-circuit*. If the left operand determines the result, HULK skips the right operand, including any effects it would have produced.

What is the output of the following program?

```hulk
{
    print(false & { print("A"); true });
    print(false | { print("B"); true })
}
```

1. The conjunction yields `false` without entering the first inner block.
2. The disjunction needs its right operand. The second inner block writes `B` and yields `true`.
3. The second outer call writes the value of the disjunction.

```text
false
B
true
```

Negation binds more tightly than comparisons. Comparisons bind more tightly than `&`, and `&` binds more tightly than `|`. Both binary operators group to the left. Thus, `!a | b & c` means `(!a) | (b & c)`.

Short-circuiting affects evaluation. Both operands must still be well typed. In `false & print("A")` the right operand has type `Unit`, so the program is rejected.

\newpage

## Types across branches {#sec-types-across-branches}

Consider the following program.

```hulk
let n = 7 in
    1 + (if (n < 10) 2 else 3)
```

The result is 3. What happens if we put quotes around the last `3`?

```hulk
let n = 7 in
    1 + (if (n < 10) 2 else "3")
```

The condition still holds, so the second branch would never be selected. Nevertheless, the addition requires a number as its right operand. The expression `"3"` has type `String`. HULK rejects the program before execution.

### Checking against an expected type {#rule-if-check}

An *expected type* is a type required by the surrounding expression. When a conditional is expected to produce a value of type *T*, each branch must be acceptable at type *T*. The condition must have type `Boolean`.

We write `Γ ⊢ e ⇐ T` to mean that the expression *e* checks against the expected type *T* in context Γ. The rule **IF.CHECK** applies the same requirement to both branches.

```text
Γ ⊢ c ⇐ Boolean     Γ ⊢ a ⇐ T     Γ ⊢ b ⇐ T
───────────────────────────────────────────
          Γ ⊢ if (c) a else b ⇐ T
```

In the first program, *T* is `Number`. Both `2` and `3` meet this requirement. In the second program, the last premise fails.

A type annotation can supply the expected type directly.

```hulk
let n = 7,
    bonus: Number = if (n < 10) 2 else 3
in 1 + bonus
```

In `let x: T = a in b`, the initializer *a* must check against *T*. The name *x* then has type *T* in the body. An expected type for a `let` applies to its body. In a nonempty block it applies to the last expression.

\newpage

### Inferring a result type {#rule-if-infer}

Remove the annotation from `bonus`. With no expected type, HULK infers the type of the conditional from its branches. When both have the same type, that type is the result. Here, both `2` and `3` have type `Number`.

What is the type of the following program?

```hulk
let flag = true in
    if (flag) 42 else "42"
```

The value is the number 42. The static type is `Object`, the most specific type that includes both numbers and strings. The conditional performs no conversion between them.

For classes, HULK chooses the most specific common ancestor (see [Chapter 8](#sec-single-inheritance)). When the result is ambiguous, HULK requires an annotation. [Chapter 9](#sec-inference-with-subtyping) explains why two types can satisfy several unrelated protocols.

### A branch that never returns

Suppose `ready` is a Boolean. What happens when its value is `false`?

```hulk
if (ready) print("Ready") else {}
```

The empty block yields `()`. Both branches return a value of type `Unit`, although only one writes a line.

A recursive call may run forever (see [Section 3.4](#sec-recursion-and-divergence)).

We write ⊥ for the type with no values. An expression of type ⊥ can be used at any expected type because it can never return a value of the wrong type.

| Types of the branches | Inferred type |
| --- | --- |
| *T* and ⊥, in either order | *T* |
| ⊥ and ⊥ | ⊥ |

A call of type `Number` still contributes `Number` to the result type even if it runs forever on a particular input.
