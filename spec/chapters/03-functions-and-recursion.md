# Functions and recursion {#chap-functions-and-recursion}

## Declaring a function {#sec-declaring-a-function}

How many times does the following program evaluate the product `x * x`?

```hulk
function square(x: Number): Number => x * x;

print(square(3) + square(4))
```

The product is evaluated twice. The first call to `square` yields 9 and the second yields 16. The call to `print` writes 25 followed by a line break and returns `()`.

The first line is a *function declaration*. It gives the name `square` to a computation that takes a number and produces a number. The expression to the right of `=>` is the *body* of the function.

The name `x` is a *parameter*. In the call `square(3)`, the expression `3` is the *argument*. The call binds the parameter to the value of the argument and evaluates the body. The value of the body is the result of the call.

The first `Number` specifies the type of the parameter. The second specifies the *result type*. The ordered parameter types and the result type form the *signature* of the function. We write the signature of `square` as follows.

```text
square : (Number) → Number
```

The arrow → belongs to the notation of the specification. The symbol `=>` in the program introduces the body.

### When does the body run?

Replace the entry expression with `42`.

```hulk
function square(x: Number): Number => x * x;

42
```

This program yields 42 and prints nothing. The declaration makes `square` available to the program. Evaluating the entry expression never calls it.

HULK checks the body of every function before execution. Replacing `x * x` with `x * "2"` would make this program invalid even though it never calls `square`.

\newpage

### Expression bodies and block bodies {#function-bodies}

Suppose we want to see the argument of each call to `square`.

```hulk
function square(x: Number): Number {
    print(x);
    x * x;
}

print(square(3) + square(4))
```

Running the program writes three lines.

```text
3
4
25
```

A function can have a block as its body. The [rule for blocks](#sec-blocks-and-sequencing) gives the body the value of its last expression. Notice that the semicolon after `x * x` preserves the product. No separate instruction is needed to return it.

In `function f(x: A): B => e;` the final semicolon is required. A line break cannot replace it. In the block form, write the block directly after the signature. Its closing brace ends the declaration. The entry expression still permits a final semicolon.

A function with no parameters has an empty parameter list. A call to it still requires parentheses.

```hulk
function answer(): Number => 42;

print(answer())
```

### Names and scope

Function declarations precede the entry expression. Each function has a unique name in the program. Two declarations of `square` are invalid even if their parameter lists differ. A declaration cannot replace a built-in function such as `print`.

Parameter names must be distinct within a declaration. Each parameter is in scope throughout its body. Two functions may both use a parameter named `x`. A local binding in a body can shadow a parameter, just as it can shadow another local binding.

A body can call any function declared in the program, including itself and functions declared later. We will use this property in [Section 3.5](#sec-mutually-recursive-definitions).

\newpage

## Calling a function {#sec-calling-a-function}

In what order does this program write the letters `A`, `B` and `C`?

```hulk
function mark(label: String, n: Number): Number {
    print(label);
    n
}

function first(x: Number, y: Number): Number {
    print("C");
    x
}

print(first(mark("A", 2), mark("B", 3)))
```

The function `first` never uses its second parameter. Does the second call to `mark` run?

```text
A
B
C
2
```

HULK evaluates the arguments once each, from left to right, before entering the body. This order applies even when the body ignores an argument or uses a parameter more than once.

1. The first call to `mark` writes `A` and yields 2.
2. The second call writes `B` and yields 3.
3. The call to `first` binds `x` to 2 and `y` to 3. Its body writes `C` and yields 2.
4. The outer call writes 2 and returns `()`. The entire program has type `Unit`.

If an argument fails or does not terminate, HULK never evaluates the remaining arguments or the body. A failure in the body propagates to the call. Output already written by the arguments or the body remains observable.

### Arity

The number of parameters is the *arity* of the function. A call must supply exactly one argument for each parameter, in order. With the declarations above, `first(mark("A", 2))` is a static error. The program writes nothing, including the letter `A`.

\newpage

### Checking a call {#rule-call}

Suppose `f` has signature `(A, B) → R`. The rule **CALL** checks each argument against the corresponding parameter type. The result type of the call is *R*.

```text
Γ ⊢ a ⇐ A         Γ ⊢ b ⇐ B
────────────────────────────
      Γ ⊢ f(a, b) ⇒ R
```

In `mark("A", 2)`, the arguments check against `String` and `Number`, respectively. The call has type `Number`. Reversing the arguments gives a type error. At any arity there is one premise per argument.

### Evaluating a call {#rule-call-eval}

Where does HULK look up the name `x` in the second argument of `difference`?

```hulk
function difference(x: Number, y: Number): Number =>
    x - y;

let x = 4 in difference(10, x)
```

The caller binds `x` to 4. Both arguments are evaluated in that environment, before either parameter is bound. The arguments therefore yield 10 and 4.

Let ρ₀ be the global environment. It contains all the program's function declarations, including recursive definitions. The rule **CALL.EVAL** assumes that looking up *f* in ρ₀ gives a declaration with parameters *x* and *y* and body *e*.

```text
ρ ⊢ a ⇓ u, α         ρ ⊢ b ⇓ v, β
ρ₀[x ↦ u, y ↦ v] ⊢ e ⇓ w, γ
─────────────────────────────────
ρ ⊢ f(a, b) ⇓ w, α · β · γ
```

The argument traces α and β precede the body trace γ. In our example all three are empty. We can now write out the evaluation of `difference(10, x)`.

```text
ρ₀[x ↦ 4] ⊢ 10 ⇓ 10
ρ₀[x ↦ 4] ⊢ x ⇓ 4
ρ₀[x ↦ 10, y ↦ 4] ⊢ x - y ⇓ 6
─────────────────────────────────
ρ₀[x ↦ 4] ⊢ difference(10, x) ⇓ 6
```

Notice that the body extends ρ₀ with the parameter bindings. A name local to the caller cannot supply a missing binding in the body.

\newpage

## Optional annotations {#sec-optional-annotations}

How much of the declaration of `square` can we omit?

```hulk
function square(x) => x * x;

print(square(5))
```

This program prints 25. Multiplication requires two numbers and produces a number. The body supplies enough information to infer the types of both the parameter and the result.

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

```text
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

### Extracting a helper function {#function-extraction}

Consider the following program.

```hulk
let y = 4 in y + 1
```

We want to name this computation so we can use it with other numbers. Does the following declaration supply enough information to infer the type of `x`?

```hulk
function next(x) => let y = x in y + 1;

next(4)
```

The addition requires `y` to have type `Number`. The parameter `x` occurs only in the initializer of `y`. By [LET](#rule-let), HULK must infer the type of that initializer independently of the body. The use of `y` in the addition supplies no expected type to `x`. The call `next(4)` cannot supply it either. The program requires an annotation.

Here are three alternative declarations that work.

```hulk
function next(x: Number) => let y = x in y + 1;
function next(x) => let y: Number = x in y + 1;
function next(x) => x + 1;
```

1. The first declaration gives `x` a type directly. The initializer of `y` now has type `Number`.
2. In the second, the annotation on `y` supplies the expected type `Number` to its initializer `x`.
3. In the third, `x` is an operand of addition. The operator supplies the requirement directly.

In each case the signature is `(Number) → Number`. With any one of these declarations, `next(4)` yields 5 and writes nothing.

An expected type also reaches both branches of a conditional and the last expression of a nonempty block. For example, in the declaration below, the result annotation requires `x` to be a number in the first branch. The other branch checks against the same type.

```hulk
function orZero(keep: Boolean, x): Number =>
    if (keep) { print("kept"); x } else 0;
```

\newpage

## Recursion and divergence {#sec-recursion-and-divergence}

How can we count down from 3 to 0 with a single occurrence of `print`?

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

We write `ρ ⊢ e ⇑ τ` when evaluation of *e* in environment ρ diverges with output trace τ. The trace can be finite or infinite. Consider the following program.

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

The entry expression has type `Unit`. Its evaluation diverges with the finite trace `"A\n"`. In contrast, the modified `count(3)` produces the infinite trace `"3\n3\n3\n…"`. Here the ellipsis indicates repetition. It is not part of the output.

\newpage

### What can we observe before a call returns? {#rule-trace-prefix}

Suppose the first two lines of a run are `3` and `3`. Can we conclude from these two lines alone that the program diverges?

A *prefix* of an output trace consists of its first zero or more characters. The finite trace `"3\n3\n"` is a prefix of the infinite trace in the previous example. A program that prints exactly two lines and returns could have the same prefix.

Every finite stage of an execution has produced a finite prefix. Later output extends this prefix. For a divergent execution, its trace is determined by all the prefixes it produces. If the program eventually stops writing, the longest such prefix is the whole trace.

Let *a* and *b* be well-typed expressions in a block. What can we conclude if *a* returns but *b* diverges?

```text
ρ ⊢ a ⇓ u, α         ρ ⊢ b ⇑ β
──────────────────────────────
    ρ ⊢ { a; b } ⇑ α · β
```

The result of *a* is discarded. Its finite trace α precedes the trace β of *b*. If *a* itself diverges, `{ a; b }` has the trace of *a* alone. The same order applies to arguments of a function call and then to its body.

### Failure and divergence

A static error prevents execution. A failure during evaluation stops the failing computation. A divergent computation continues indefinitely. Only the last two can occur after the program has written output.

For example, consider `{ print("A"); e }`, where *e* stands for a well-typed expression. If *e* fails after writing `B`, the trace up to the failure is `"A\nB"`. If *e* diverges silently, the trace is `"A\n"` and the block never returns.

[Chapter 12](#sec-failure-and-recovery) specifies failure and recovery. Silence alone cannot distinguish failure, divergence and a computation that will return later.

These rules describe evaluation without a resource limit. This chapter specifies neither a maximum recursion depth nor a guarantee that a recursive call in the final position uses constant space.

\newpage

## Mutually recursive definitions {#sec-mutually-recursive-definitions}

Can we define `even` in terms of `odd` and `odd` in terms of `even`?

```hulk
function even(n: Number): Boolean =>
    if (n == 0) true else odd(n - 1);

function odd(n: Number): Boolean =>
    if (n == 0) false else even(n - 1);

print(even(4))
```

In the declaration of `even`, the call to `odd` is a *forward reference*. The declaration of `odd` appears later in the program. Both names are visible in both bodies, so reversing the order of the declarations leaves the program unchanged.

For a small positive integer, subtracting 1 changes its parity. To find out whether 4 is even, we can ask whether 3 is odd. Continue until the argument is zero.

```text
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

Which annotations can we remove from the parity example?

```hulk
function even(n) =>
    if (n == 0) true else odd(n - 1);

function odd(n) =>
    if (n == 0) false else even(n - 1);

even(4)
```

HULK checks the declarations in a recursive group together. Each function has one signature throughout the group. Calls from the entry expression or from other groups supply no information about omitted annotations.

1. In each body, the subtraction requires `n` to have type `Number`. Both calls supply a number.
2. The base cases contribute `Boolean` to the results of both functions.
3. The other branches return each other’s results. Neither adds a new type.

Write *E* and *O* for the result types of `even` and `odd`. Apply [IF.INFER](#rule-if-infer) to each body.

```text
E = Boolean ∪ O
O = Boolean ∪ E
```

Try `Boolean` for *O*. The first equation gives *E* = `Boolean ∪ Boolean`, which simplifies to `Boolean`. Substituting this result for *E* in the second equation gives `Boolean` for *O* as well.

Adding `String` to both results also satisfies the equations. Where would a string come from? Neither body supplies one.

For omitted results, use the *least solution*. Each inferred result must be a subtype of the corresponding result in every other solution. Its alternatives must come from an expression with a determined type or an annotation. A cycle of calls alone supplies no alternative.

Apply the [parameter rule](#rule-parameter-inference) throughout the group. For example, if `odd` requires a number, passing a parameter of `even` directly to `odd` requires that parameter to be a number too. If no unique type follows, supply an annotation. Inconsistent requirements are a static error.

\newpage

### Breaking a cycle with an annotation

Consider the following program.

```hulk
function left() => right();
function right() => left();

left()
```

Neither declaration supplies a result type. Each body simply passes on the result of the other call. The equations say only that the types are equal. HULK rejects the program because the result type is undetermined.

Now add one annotation.

```hulk
function left(): Number => right();
function right() => left();

left()
```

The call to `left` in the second declaration has type `Number`, so the inferred result of `right` is `Number`. The body of `left` now checks against its annotation. The program is well typed. It diverges without producing output.

A type annotation can answer the question of what type a call has. It cannot make a recursive call return.

### Exercise {#exercise-recursive-calls}

Predict the result and the exact output trace. How many times does each body run? Pay particular attention to which `n` is visible in each argument.

```hulk
function ping(n: Number): Boolean {
    print(n);
    let n = n + 1 in n < 3 & pong(n)
}

function pong(n: Number): Boolean {
    print(n);
    let n = n + 1 in n == 3 | ping(n)
}

ping(0)
```

Change only the entry expression to `pong(0)`. Which call is skipped now? Work through both runs before reading the [solution](#solution-recursive-calls).

\newpage

### Solution {#solution-recursive-calls}

In each body the parameter `n` has type `Number`. The initializer `n + 1` uses the parameter. The new `n` shadows the parameter in the comparison and in the argument of the recursive call. Both comparisons yield Boolean values. Each call checks against the expected type `Boolean`, so the two Boolean operations are well typed.

For the entry expression `ping(0)`, the calls proceed as follows.

| Call | Line written | Local `n` | Next step |
| --- | --- | --- | --- |
| `ping(0)` | `0` | 1 | `1 < 3` holds. Call `pong(1)`. |
| `pong(1)` | `1` | 2 | `2 == 3` is false. Call `ping(2)`. |
| `ping(2)` | `2` | 3 | `3 < 3` is false. Skip `pong(3)`. |

The last conjunction yields `false`. The preceding disjunction therefore yields `false`, and so does the first conjunction. The body of `ping` runs twice and the body of `pong` runs once.

For the entry expression `pong(0)`, the same arguments reach different functions.

| Call | Line written | Local `n` | Next step |
| --- | --- | --- | --- |
| `pong(0)` | `0` | 1 | `1 == 3` is false. Call `ping(1)`. |
| `ping(1)` | `1` | 2 | `2 < 3` holds. Call `pong(2)`. |
| `pong(2)` | `2` | 3 | `3 == 3` holds. Skip `ping(3)`. |

The last disjunction yields `true`. Both waiting calls return `true`. The body of `pong` runs twice and the body of `ping` runs once.

Both entry expressions have type `Boolean`. The first yields `false` and the second yields `true`. Both have the same trace, `"0\n1\n2\n"`. As in [Section 1.1](#sec-hello-hulk), HULK never prints the result of the program automatically.
