# Functions and recursion {#chap-functions-and-recursion}

## Declaring a function {#sec-declaring-a-function}

A function gives a name to a computation. The following program defines a function called `square` and calls it with the argument `3`.

```hulk
function square(x: Number): Number => x * x;

square(3)
```

The first line is a *function declaration*. The name `x` is a *parameter* of `square`. The expression `x * x` is its *body*. The call `square(3)` binds `x` to 3 and evaluates the body. The program yields 9 and writes nothing.

Now use [`debug`](#rule-debug) to see how often HULK evaluates the argument.

```hulk
function square(x: Number): Number => x * x;

square(debug(2 + 1))
```

The body uses `x` twice. How many times does the diagnostic `2 + 1 = 3` appear?

The argument is evaluated once. It writes one diagnostic and yields 3. Both occurrences of `x` refer to that value. As in a [`let` expression](#sec-local-bindings), using the name a second time does not repeat the computation.

In this chapter you will learn to trace the calls in a program and to determine which type annotations a function needs, even when two functions call each other.

### The signature of a function

The first `Number` in the declaration of `square` specifies the type of `x`. The second specifies the *result type*. The ordered parameter types and the result type form the *signature* of a function.

```hulk-formal
square : (Number) → Number
```

The arrow → belongs to the notation of the specification. In the program, `=>` introduces the body.

\newpage

### Expression bodies and block bodies {#function-bodies}

Move `debug` into the body of `square` to see the value of the parameter on each call.

```hulk
function square(x: Number): Number {
    debug(x);
    x * x;
}

square(3)
```

The program reports `x = 3` and yields 9. Now use `let y = square(3) in y + y` as the entry expression. The diagnostic appears once and the result is 18. Replacing it with `square(3) + square(3)` gives the same result but reports `x = 3` twice.

Each call evaluates the body. If the entry expression is simply `42`, the program yields 42 and prints nothing. HULK still checks the body before execution. Replacing `x * x` with `x * "2"` would make even this last program invalid.

By the [rule for blocks](#sec-blocks-and-sequencing), the value of the body is the value of its last expression. Notice that the semicolon after `x * x` preserves the product.

In `function f(x: A): B => e;` the final semicolon is required. A line break cannot replace it. In the block form, write the block directly after the signature. Its closing brace ends the declaration. The entry expression still permits a final semicolon.

A function with no parameters has an empty parameter list. For example, the declaration `function answer(): Number => 42;` introduces a function we call by writing `answer()`.

### Names and scope

Function declarations precede the entry expression. Each name identifies a single function, regardless of the parameter list. A function declaration cannot replace `print` or the predefined macro `debug`.

Parameter names must be distinct within a declaration. A parameter is in scope throughout the body. A local binding can shadow it. Two functions may both have a parameter named `x`.

A body can call any function declared in the program, including itself and functions declared later. We will use this property in [Section 3.5](#sec-mutually-recursive-definitions).

\newpage

## Calling a function {#sec-calling-a-function}

The body of `square` uses its parameter twice. What happens to an argument whose parameter the body never uses?

```hulk
function first(x: Number, y: Number): Number => debug(x);

let x = 3 in print(first(debug(2), debug(x)))
```

The body of `first` ignores `y`. Notice also that `debug(x)` occurs twice, once in the entry expression and once in the body. Will the two diagnostics agree?

Running the program writes the following lines to standard error.

```text
2 = 2
x = 3
x = 2
```

Standard output receives just the line `2`.

HULK evaluates the arguments once each, from left to right, before entering the body. This order applies even when the body ignores an argument or uses a parameter more than once.

1. The first argument reports `2 = 2` and yields 2.
2. The second reads the caller’s `x`, reports `x = 3` and yields 3.
3. The call to `first` binds `x` to 2 and `y` to 3. Its body reports `x = 2` and yields 2.
4. The outer call writes 2 and returns `()`. The program has type `Unit`.

If an argument fails or does not terminate, HULK never evaluates the remaining arguments or the body. A failure in the body propagates to the call. Output already written by the arguments or the body remains observable.

### Arity

The number of parameters is the *arity* of the function. A call must supply exactly one argument for each parameter, in order. For example, `first(debug(2))` is a static error. The program writes nothing to either channel.

\newpage

### Checking a call {#rule-call}

Let Σ give the signature of each function in the program. The rule **CALL** looks up the signature of `f` and checks each argument against the corresponding parameter type. Here is the rule for two arguments.

```hulk-rule
Σ(f) = (A, B) → R     Γ ⊢ a ⇐ A     Γ ⊢ b ⇐ B
────────────────────────────────────────────────
Γ ⊢ f(a, b) ⇒ R
```

In the call to `first`, both arguments must check against `Number`. The literal `2` and the caller’s `x` have type `Number`. By [DEBUG](#rule-debug-type), both arguments retain that type. The result of `first` also has type `Number`. At any arity there is one checking premise per argument.

### Evaluating a call {#rule-call-eval}

The two occurrences of `debug(x)` have the same type. To explain why they yield different values we need to know where each occurrence of `x` is bound.

Let ρ₀ contain all the function declarations. Suppose the declaration of `f` in ρ₀ has parameters `x` and `y` and body *e*. The rule **CALL.EVAL** evaluates both arguments in the caller’s environment ρ. It evaluates the body in ρ₀ extended with the two parameter bindings.

```hulk-rule
ρ ⊢ a ⇓ u, α         ρ ⊢ b ⇓ v, β
ρ₀[x ↦ u, y ↦ v] ⊢ e ⇓ w, γ
─────────────────────────────────
ρ ⊢ f(a, b) ⇓ w, α · β · γ
```

For the call to `first`, let ρ = ρ₀[`x` ↦ 3]. The first two premises use that environment. Only the third uses the parameter bindings.

```hulk-rule
ρ ⊢ debug(2) ⇓ 2, D("2 = 2\n")
ρ ⊢ debug(x) ⇓ 3, D("x = 3\n")
ρ₀[x ↦ 2, y ↦ 3] ⊢ debug(x) ⇓ 2, D("x = 2\n")
─────────────────────────────────────────────────────────
ρ ⊢ first(debug(2), debug(x)) ⇓ 2, D("2 = 2\nx = 3\nx = 2\n")
```

The outer `print` appends the output trace `"2\n"`. A name local to the caller cannot supply a missing binding in the body.

\newpage

## Optional annotations {#sec-optional-annotations}

To check `square(3)`, we used the signature `(Number) → Number`. Can HULK recover that signature if we leave both types out of the declaration?

```hulk
function square(x) => x * x;

square(3)
```

Multiplication requires two numbers and produces a number. The body alone tells us that `x` and the result have type `Number`. The program still yields 9. We would obtain the same signature if the entry expression never called `square`.

A parameter annotation and a result annotation can be omitted independently. Each line below is an alternative declaration of the same function.

```hulk
function square(x: Number): Number => x * x;
function square(x: Number) => x * x;
function square(x): Number => x * x;
function square(x) => x * x;
```

### Inferring and checking the result {#rule-function-result}

When the result annotation is absent, HULK infers the type of the body with the parameters in scope. When the result annotation is present, HULK checks the body against that type. In either case, callers use the resulting signature.

```hulk
function label(n: Number) =>
    if (n == 0) "zero" else n;

print(label(2))
```

The two branches have types `String` and `Number`. By [IF.INFER](#rule-if-infer), the inferred signature is

```hulk-formal
label : (Number) → String ∪ Number
```

Both alternatives are printable, so the program prints 2. What happens if we add `: Object` after the parameter list?

Both branches check against `Object`. The declaration is valid, but the call to `print` is now a static error. The signature guarantees only `Object`. Use `: Printable` to guarantee printability. Leave the annotation out to preserve the two alternatives. The union notation above cannot be written in a declaration.

\newpage

### Inferring a parameter type {#rule-parameter-inference}

What can we infer about `x` from the body of this function?

```hulk
function showNext(x) {
    print(x);
    x + 1
}

showNext(4)
```

The first use requires a printable value. The second requires a number. Every number is printable, so `Number` satisfies both requirements. The program writes 4 followed by a line break and yields 5.

For an unannotated parameter, collect the expected types at its uses in the body. An operator supplies its operand requirements. A call supplies the corresponding parameter type. An expected result type also supplies a requirement. For example, `function copy(x): String => x;` requires `x` to have type `String`.

In the subset described here, if one required type is a subtype of every other required type, infer that type. A single requirement suffices. Thus `function show(x) => print(x);` infers `Printable` for `x`. Inconsistent requirements, such as using the same parameter as a condition and as a number, are a type error.

### When is an annotation necessary?

```hulk
function identity(x) => x;

identity(42)
```

The body gives no independent requirement for `x`. HULK cannot infer the signature. An annotation is required even though the only call supplies a number.

```hulk
function identity(x: Number) => x;

identity(42)
```

This program yields 42. A call outside a definition cannot change its signature. Adding `identity("text")` as another call would introduce a type error. [Chapter 7](#sec-type-parameters) introduces functions that work uniformly at several types.

Only uses of the parameter itself count. In `function f(x) => let x = 1 in x + 2;` the addition uses the local `x`. The unused parameter needs an annotation. No annotation can repair conflicting requirements.

\newpage

### When a local binding changes inference {#function-extraction}

Compare two declarations of `next`. In each case the entry expression is `next(4)`.

```hulk
function next(x) => x + 1;
```

As in `square`, the operator determines the type of the parameter. Now give the left operand a local name. Does HULK still infer the same signature?

```hulk
function next(x) => let y = x in y + 1;
```

HULK rejects the second declaration. The addition requires a number, but its operand is now `y`. By [LET](#rule-let), HULK infers the type of the initializer `x` independently of the body.

We can determine a local name’s type without examining its uses. The cost is that neither `y + 1` nor `next(4)` supplies a type for `x`. Either of these annotations restores the signature.

```hulk
function next(x: Number) => let y = x in y + 1;
function next(x) => let y: Number = x in y + 1;
```

The first gives `x` a type directly. In the second, the annotation on `y` supplies the expected type `Number` to its initializer `x`. In both cases `next(4)` yields 5 and writes nothing.

An expected type reaches both branches of a conditional and the last expression of a nonempty block. Here the result annotation requires `x` to be a number.

```hulk
function orZero(keep: Boolean, x): Number =>
    if (keep) { print("kept"); x } else 0;
```

### Which annotation is missing?

Can you make `bit(true)` valid without annotating the parameter?

```hulk
function bit(x) => let flag = x in if (flag) 1 else 0;
```

HULK rejects the declaration. The condition requires a `Boolean` for `flag`, but that requirement does not reach `x`. Writing `let flag: Boolean = x` gives `x` the expected type. HULK infers `(Boolean) → Number` for `bit`. The call yields 1 and writes nothing.

\newpage

## Recursion and divergence {#sec-recursion-and-divergence}

So far we have used the signature of one function to check a call in another. Can we use a function’s own signature to check its body? Consider a countdown from 3 to 0.

```hulk
function count(n: Number): Number {
    print(n);
    if (n > 0) count(n - 1) else n
}

count(3)
```

A function that calls itself is *recursive*. In the body of `count`, the call `count(n - 1)` is the *recursive call*. When `n > 0` is false, the body yields `n` without making another call. This is the *base case*.

What is the result of the program? Which of the four calls returns first?

| Call | First line written by this call | Last expression evaluated in the body |
| --- | --- | --- |
| `count(3)` | `3` | `count(2)` |
| `count(2)` | `2` | `count(1)` |
| `count(1)` | `1` | `count(0)` |
| `count(0)` | `0` | `n` |

The call `count(0)` returns first. Its value is 0. Each preceding call returns the value of its own recursive call, so the entire program yields 0.

Each body writes its line before it makes the next call. The trace of the program is `"3\n2\n1\n0\n"`. If we replace the entry expression with `print(count(3))`, a fifth line appears. It contains another zero.

### Checking the recursive call

Within the body, `count` has signature `(Number) → Number`. With `n` of type `Number`, the argument `n - 1` checks against `Number`. By [CALL](#rule-call), the recursive call has type `Number`. Both branches therefore satisfy the declared result type.

The signature suffices to check a recursive call. In turn, the body must satisfy that signature. We can check the declaration without knowing how many times the function will be called.

\newpage

### A call that never returns {#rule-divergence}

Change the recursive argument from `n - 1` to `n`.

```hulk
function count(n: Number): Number {
    print(n);
    if (n > 0) count(n) else n
}

count(3)
```

The signature still checks. The first call writes 3. Its condition is true, so the next call receives 3, writes 3 and evaluates the same condition. No call reaches the base case.

An evaluation that continues indefinitely *diverges*. A result type specifies the type of a value **if the call returns normally**. It makes no promise that a call will return. In this example, `count(0)` returns 0 and `count(3)` diverges.

We write `ρ ⊢ e ⇑ τ` when evaluation of *e* in environment ρ diverges with trace τ. The trace can be finite or infinite. Consider the following program.

```hulk
function wait(): Number => wait();

{
    print("A");
    print(wait());
    print("B")
}
```

Does the program write an infinite number of lines?

1. The first call writes `A` followed by a line break.
2. The second call to `print` begins by evaluating its argument. Each call to `wait` makes another call without producing output.
3. The second call to `print` never receives a value. The program never reaches the third call.

The entry expression has type `Unit`. Its evaluation diverges with the finite trace `"A\n"`. Replacing `print(wait())` with `debug(wait())` gives the same trace. No value ever reaches `debug`. The modified `count(3)` produces the infinite trace `"3\n3\n3\n…"`. The ellipsis indicates repetition and is not part of the output.

\newpage

### What can we observe before a call returns? {#rule-trace-prefix}

Compare the modified `count(3)` with `{ print(3); print(3) }`. After two lines both have written `"3\n3\n"`. The block returns. The call continues writing.

A *prefix* of a trace consists of its first zero or more characters with their channels. The two runs share a prefix. Observing that prefix alone cannot establish divergence.

Every finite stage of an execution has produced a finite prefix. Later output extends this prefix. For a divergent execution, its trace is determined by all the prefixes it produces. If the program eventually stops writing, the longest such prefix is the whole trace.

Let *a* and *b* be well-typed expressions in a block. What can we conclude if *a* returns but *b* diverges?

```hulk-rule
ρ ⊢ a ⇓ u, α         ρ ⊢ b ⇑ β
──────────────────────────────
ρ ⊢ { a; b } ⇑ α · β
```

The result of *a* is discarded. Its finite trace α precedes the trace β of *b*. If *a* itself diverges, `{ a; b }` has the trace of *a* alone. The same order applies to arguments of a function call and then to its body.

In the first two expressions of the previous block, `print("A")` returns with trace α = `"A\n"` and `print(wait())` diverges with trace β = `""`. Their combined trace α · β is `"A\n"`.

### Failure and divergence

A static error prevents execution. A failure during evaluation stops the failing computation. A divergent computation continues indefinitely. Only the last two can occur after the program has written output.

For example, consider `{ print("A"); e }`, where *e* stands for a well-typed expression. If *e* fails after writing `B`, the trace up to the failure is `"A\nB"`. If *e* diverges silently, the trace is `"A\n"` and the block never returns.

[Chapter 12](#sec-failure-and-recovery) specifies failure and recovery. Silence alone cannot distinguish failure, divergence and a computation that will return later.

These rules describe evaluation without a resource limit. This chapter specifies neither a maximum recursion depth nor a guarantee that a recursive call in the final position uses constant space.

\newpage

## Mutually recursive definitions {#sec-mutually-recursive-definitions}

In `count(3)`, each recursive call reduced the argument by one. We can use the same countdown to decide whether 4 is even. If 3 is odd, then 4 is even. If 2 is even, then 3 is odd. This time each call passes the smaller number to a different function.

```hulk
function even(n: Number): Boolean =>
    if (n == 0) true else odd(n - 1);

> Zero is even. Each step changes the parity.
function odd(n: Number): Boolean =>
    if (n == 0) false else even(n - 1);

print(even(4))
```

The [documentation line](#rule-literate-prose) between the declarations is part of the source document. Removing it leaves the calls unchanged.

In the declaration of `even`, the call to `odd` is a *forward reference*. The declaration of `odd` appears later in the program. Both names are visible in both bodies, so reversing the order of the declarations leaves the program unchanged.

Here are the calls made while evaluating `even(4)`.

```hulk-formal
1.  even(4)  calls  odd(3)
2.  odd(3)   calls  even(2)
3.  even(2)  calls  odd(1)
4.  odd(1)   calls  even(0)
5.  even(0)  yields true
```

Each waiting call returns the value of the next. The entry expression writes `true` followed by a line break and returns `()`. The base case is essential. For instance, `even(-1)` would start by calling `odd(-2)`. The test for zero alone gives us no reason to expect that call to return.

### Which functions belong together?

Two functions are *mutually recursive* when each can call the other, directly or through other functions. A *recursive group* consists of all functions connected in both directions by such calls. A self-recursive function belongs to a group of one if no other function is mutually recursive with it.

For this purpose we consider calls written in the bodies, including those in branches that an execution may skip. A third function that calls `even` belongs to this group only if a sequence of calls also leads back to it.

\newpage

### Inferring a recursive signature {#rule-recursive-group}

In [Section 3.3](#sec-optional-annotations) we inferred the signature of `square` from its body. The body of `even` calls `odd`, whose body calls `even`. Where can we start if we omit the annotations?

```hulk
function even(n) =>
    if (n == 0) true else odd(n - 1);

function odd(n) =>
    if (n == 0) false else even(n - 1);

print(even(4))
```

HULK checks the declarations in a recursive group together. Each function has one signature throughout the group. Calls from outside the group supply no information about omitted annotations. In particular, `print` cannot determine the result type of `even`.

First apply the [parameter rule](#rule-parameter-inference) to the uses of each parameter throughout the group. Both subtractions require `n` to have type `Number`. A requirement can also pass from one function to another. If `odd` requires a number, a call `odd(n)` in `even` requires its parameter `n` to be a number too.

Next write *E* for the unknown result type of `even` and *O* for that of `odd`. Start with the body of `even`.

1. The condition `n == 0` checks against `Boolean`. The first branch, `true`, has type `Boolean`.
2. The argument `n - 1` checks against `Number`. By [CALL](#rule-call), the second branch, `odd(n - 1)`, has the result type *O* of `odd`.
3. By [IF.INFER](#rule-if-infer), the whole body has type `Boolean` ∪ *O*. Since `even` has no result annotation, its result type *E* is the type of this body.

Derive the equation for `odd` before reading the second row.

| Body | Type at zero | Type of the recursive call | Result |
| --- | --- | --- | --- |
| `even` | `true` has type `Boolean` | `odd(n - 1)` has type *O* | E = Boolean ∪ O |
| `odd` | `false` has type `Boolean` | `even(n - 1)` has type *E* | O = Boolean ∪ E |

Both equations hold if we take *E* and *O* to be `Boolean`. They also hold if we take both to be `Boolean ∪ String`. Try substituting the second choice in the first equation.

```hulk-formal
Boolean ∪ (Boolean ∪ String) = Boolean ∪ String
```

Neither function returns a string in its base case. How did `String` get into the answer?

\newpage

### Why the least solution?

If we include `String` in the result of `odd`, it appears in the result of `even`, which in turn puts it back into the result of `odd`. We could do the same with any type.

For each omitted result, write an equation by inferring the type of the body. Use the declared result type at calls to an annotated function and an unknown for each omitted result. All calls to the same function share that unknown.

Consider equations whose right sides are unions of known types and unknown results, including a single term. For each unknown, follow the other results on its right side. Collect the known types reached, counting each once. They come from annotations or expressions of determined type. If none are reachable, the result needs an annotation.

Here both results reach `Boolean` through the literal branches. No branch introduces `String`. This argument applies to the union equations in this section.

HULK requires a *least solution*. Each function’s result type must be a subtype of its result type in every other solution. If these rules leave a result undetermined, it needs an annotation. Inconsistent requirements are a static error.

We can now prove that `Boolean` is the least result for both functions.

1. In every solution, *E* = `Boolean` ∪ *O*. Each alternative is a [subtype of the union](#rule-if-infer), so `Boolean` `<:` *E*. The second equation gives `Boolean` `<:` *O* for the same reason.
2. Set *E* and *O* to `Boolean`. Both equations reduce to `Boolean = Boolean ∪ Boolean`, which holds because repeated alternatives count once.
3. We have a solution, and step 1 shows that neither result can be any smaller. Both signatures are `(Number) → Boolean`. The program prints `true` followed by a line break and returns `()`.

### How many base cases does inference need?

Remove the base case of `odd`. Leave `even` and the entry expression unchanged.

```hulk
function odd(n) => even(n - 1);
```

Now *O* = *E*. Substituting *E* for *O* in the first equation gives *E* = `Boolean` ∪ *E*. Every solution must still include `Boolean` in *E*, and therefore in *O*. Choosing `Boolean` for both still works.

What happens to `odd(0)`? The original call returned `false`. The new call goes to `even(-1)` and then `odd(-2)`. The signature has stayed the same even though we have lost the case that answered the question for zero.

\newpage

### Breaking a cycle with an annotation

Now remove the base case of `even` as well.

```hulk
function even(n) => odd(n - 1);
function odd(n) => even(n - 1);

print(even(4))
```

The subtractions still determine both parameter types. For the results we have only *E* = *O* and *O* = *E*. We know the results must have the same type. Nothing in either body tells us which type.

Following either result around the cycle leads only to the other call. Neither has a source for even one alternative, so HULK rejects the program before execution. Add a result annotation to `even`.

```hulk
function even(n): Boolean => odd(n - 1);
function odd(n) => even(n - 1);

print(even(4))
```

The call to `even` in the body of `odd` has type `Boolean`, so HULK infers that result for `odd`. The call to `odd` in the body of `even` now checks against `Boolean`. The program is well typed. Neither body can return without making another call. If every subtraction succeeds, evaluation diverges. In any case, `print` never receives a value.

A type annotation can answer the question of what type a call has. It cannot make a recursive call return.

### Exercise on result types {#exercise-recursive-types}

```hulk
function up(n: Number) => if (n == 0) debug("done") else down(n - 1);
function down(n: Number) => if (n == 0) 0 else up(n - 1);

print(up(2))
```

Derive the two result equations and prove that your solution is least. Predict the trace on both channels. What changes if the body of `down` becomes just `up(n - 1)`? Check your [solution](#solution-recursive-types).

\newpage

### Solution for the result types {#solution-recursive-types}

Let *U* and *D* be the result types of `up` and `down`. By **DEBUG**, `debug("done")` retains the type `String`.

```hulk-formal
U = String ∪ D
D = Number ∪ U
```

1. Every solution includes `String` in *U* and `Number` in *D*.
2. The first equation includes all of *D* in *U*, so *U* also includes `Number`. The second includes all of *U* in *D*, so *D* also includes `String`.
3. Substituting `String ∪ Number` for both unknowns satisfies both equations. Step 2 shows that every solution includes both alternatives in each result. This solution is least.

Both alternatives are printable. Only `up(0)` reports `"done" = "done"` on standard error. Its value returns through `down(1)` and `up(2)`. The outer `print` writes `done` on standard output and returns `()`. Both lines end in a line break.

If `down` simply calls `up`, the second equation becomes *D* = *U*. Only `String` is required, and choosing it for both results satisfies both equations. The trace is unchanged. The original run never used the base case of `down`, but HULK used it to infer both result types.

### Exercise on calls {#exercise-recursive-calls}

In `square`, two uses of a parameter shared one argument value. In the following program each function binds a new local variable with the same name as its parameter. Which value reaches the other function?

Predict the result and the exact diagnostic trace. How many times does each body run?

```hulk
function ping(n: Number): Boolean {
    debug(n);
    let n = n + 1 in n < 3 & pong(n)
}

function pong(n: Number): Boolean {
    debug(n);
    let n = n + 1 in n == 3 | ping(n)
}

ping(0)
```

Change only the entry expression to `pong(0)`. Which call is skipped now? Work through both runs before reading the [solution](#solution-recursive-calls).

\newpage

### Solution for the calls {#solution-recursive-calls}

In each body the parameter `n` has type `Number`. The initializer `n + 1` uses the parameter. The new `n` shadows the parameter in the comparison and in the argument of the recursive call. Both comparisons yield Boolean values. Each call checks against the expected type `Boolean`, so the two Boolean operations are well typed.

For the entry expression `ping(0)`, the calls proceed as follows.

| Call | Diagnostic | Local `n` | Next step |
| --- | --- | --- | --- |
| `ping(0)` | `n = 0` | 1 | `1 < 3` holds. Call `pong(1)`. |
| `pong(1)` | `n = 1` | 2 | `2 == 3` is false. Call `ping(2)`. |
| `ping(2)` | `n = 2` | 3 | `3 < 3` is false. Skip `pong(3)`. |

The last conjunction yields `false`. The preceding disjunction therefore yields `false`, and so does the first conjunction. The body of `ping` runs twice and the body of `pong` runs once.

For the entry expression `pong(0)`, the same arguments reach different functions.

| Call | Diagnostic | Local `n` | Next step |
| --- | --- | --- | --- |
| `pong(0)` | `n = 0` | 1 | `1 == 3` is false. Call `ping(1)`. |
| `ping(1)` | `n = 1` | 2 | `2 < 3` holds. Call `pong(2)`. |
| `pong(2)` | `n = 2` | 3 | `3 == 3` holds. Skip `ping(3)`. |

The last disjunction yields `true`. Both waiting calls return `true`. The body of `pong` runs twice and the body of `ping` runs once.

Both entry expressions have type `Boolean`. The first yields `false` and the second yields `true`. Both leave standard output empty and have the same diagnostic trace, `"n = 0\nn = 1\nn = 2\n"`. As in [Section 1.1](#sec-hello-hulk), HULK never prints the result of the program automatically.

Notice how the two exercises differ. To infer the result types of `up` and `down`, we needed both base cases, including the one the program skipped. To trace `ping` and `pong`, we followed only the calls the program made.
