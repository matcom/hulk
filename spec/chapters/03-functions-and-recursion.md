# Functions and recursion {#chap-functions-and-recursion}

## Declaring a function {#sec-declaring-a-function}

The following program gives the calculation of an average a name.

```hulk
function average(a: Number, b: Number): Number =>
    (a + b) / 2;

print("Average" @@ average(80, 90))
```

The call binds `a` to 80 and `b` to 90 and evaluates the expression after `=>`. The program writes `Average 85` and returns `()`.

The ordered parameter types and the result type form the *signature*. Here both parameters and the result have type `Number`. [Section 3.3](#sec-optional-annotations) explains when annotations are optional.

### Expression bodies and block bodies {#function-bodies}

An expression body begins with `=>` and ends with a required semicolon. A line break cannot replace it. To perform several operations, write a block directly after the signature. Its closing brace ends the declaration.

```hulk
function average(a: Number, b: Number): Number {
    debug(a + b);
    (a + b) / 2;
}

average(80, 90)
```

This version reports `a + b = 170` and returns 85. The [trailing semicolon](#sec-blocks-and-sequencing) preserves the result. To compute the sum only once, replace both expressions with `debug(a + b) / 2`.

Each call evaluates the body. HULK checks even unused bodies before execution. A function without parameters still requires parentheses, as in `function answer(): Number => 42;` and `answer()`.

### Names and scope

Declarations precede the entry expression. Each function name must be unique, regardless of its signature. Declarations cannot replace `print` or `debug`. A body can call any function in the program, including itself and [functions declared later](#sec-mutually-recursive-definitions).

Parameter names must be distinct within a declaration. Each parameter is visible throughout the body unless a local binding shadows it.

\newpage

## Calling a function {#sec-calling-a-function}

The function `first` uses only its first parameter. We can inspect both arguments to see whether the second one runs.

```hulk
function first(x: Number, y: Number): Number => debug(x);

let x = 3 in print(first(debug(2), debug(x)))
```

Standard error receives three lines.

```text
2 = 2
x = 3
x = 2
```

Standard output receives just the line `2`. Notice that the same expression, `debug(x)`, reports two different values.

### Checking a call {#rule-call}

A call must supply exactly one argument per parameter, in order. HULK checks each argument against the corresponding parameter type. The type of the call is the result type in the function’s signature.

For example, `first(debug(2))` is missing an argument. HULK rejects the program before `debug` can write anything. Passing a string as the second argument is also an error, even though the body ignores it.

### Evaluating a call {#rule-call-eval}

HULK evaluates the arguments once each, from left to right, in the caller’s scope. The second argument reads the caller’s `x`, which is 3. Only after both arguments have returned does the body run with the parameter `x` bound to 2 and `y` bound to 3.

The body sees the names in scope at the declaration and its own parameters. A local binding in the caller cannot supply a missing name in the body. Using a parameter twice never repeats the argument’s effects.

If an argument fails or never returns, the remaining arguments and the body never run. A failure in the body propagates to the call. Output already written remains observable.

\newpage

## Optional annotations {#sec-optional-annotations}

HULK can infer the signature of `average` from its body alone.

```hulk
function average(a, b) => (a + b) / 2;

average(80, 90)
```

Addition requires numbers and division produces a number. The inferred signature is the same as in [Section 3.1](#sec-declaring-a-function), even if we remove the call. Each parameter annotation and the result annotation can be omitted independently when the remaining information determines the signature.

### Inferring and checking the result {#rule-function-result}

When the result annotation is absent, HULK infers the type of the body with the parameters in scope. When the result annotation is present, HULK checks the body against that type. In either case, callers use the resulting signature.

```hulk
function label(n: Number) =>
    if (n == 0) "zero" else n;

print(label(2))
```

HULK infers the [union](#rule-if-infer) `String ∪ Number`. Both alternatives are printable, so this program writes `2`.

Adding `: Object` after the parameter list leaves the declaration valid but makes `print(label(2))` a static error. Callers now know only that the result is an `Object`. Use `: Printable` to guarantee printability or omit the annotation to keep the two alternatives.

### Inferring a parameter type {#rule-parameter-inference}

For an unannotated parameter, HULK collects the types required at its uses in the body. An operator requires its operand types, a call requires its parameter types and an annotated result requires its declared type. For example, `function copy(x): String => x;` requires `String`.

```hulk
function showNext(x) {
    print(x);
    x + 1
}
```

The first use requires `Printable` and the second `Number`. HULK infers the required type that is a subtype of all the others, here `Number`. A single requirement suffices. Conflicting requirements are a static error.

\newpage

### When a parameter needs an annotation

In `function identity(x) => x;` the body supplies no requirement for `x`. Even if the only call is `identity(42)`, the declaration needs an annotation. Writing `x: Number` permits that call and rules out `identity("text")`. [Chapter 7](#sec-type-parameters) will cover generic functions.

Only uses of the parameter itself count. In `function f(x) => let x = 1 in x + 2;` the addition uses the local `x`. The unused parameter needs an annotation.

### When a local binding changes inference {#function-extraction}

These are alternative declarations of `next`.

```hulk
function next(x) => x + 1;
function next(x) => let y = x in y + 1;
```

The first declaration infers `Number` for `x`. The second is invalid. The addition constrains `y`, but HULK infers a [local initializer](#rule-let) independently of the body. Neither the use of `y` nor a call like `next(4)` supplies a type for `x`.

Annotate the parameter or give its occurrence in the initializer an expected type. Either declaration makes `next(4)` yield 5.

```hulk
function next(x: Number) => let y = x in y + 1;
function next(x) => let y: Number = x in y + 1;
```

### Requirements from a result annotation

An expected type reaches both branches of a conditional and the last expression of a nonempty block. Here the result annotation requires `x` to be a number.

```hulk
function orZero(keep: Boolean, x): Number =>
    if (keep) { print("kept"); x } else 0;

orZero(true, 85)
```

The program writes `kept` and returns 85. With `false` as the first argument it returns 0 silently.

\newpage

## Recursion and divergence {#sec-recursion-and-divergence}

A function’s own signature is available when HULK checks its body. In the following countdown, the result of the recursive call supplies the result of the entire function.

```hulk
function count(n: Number): Number {
    print(n);
    if (n > 0) count(n - 1) else n
}

count(3)
```

The program writes 3, 2, 1 and 0 on separate lines. The call `count(0)` returns 0 and each waiting call returns the same value. With `print(count(3))` as the entry expression, the program writes a fifth line containing another zero.

HULK checks `n - 1` against the parameter type `Number`. The call has the declared result type `Number`, so both branches satisfy the result annotation.

### A call that never returns {#rule-divergence}

Change `count(n - 1)` to `count(n)`. Both branches still have type `Number`. Now `count(3)` keeps writing `3` because the argument never reaches zero. This computation *diverges*. The result type tells us what a call can return if it finishes normally.

A program can also run forever after writing just one line.

```hulk
function wait(): Number => wait();

{
    print("A");
    print(wait());
    print("B")
}
```

The program writes `A`. The second `print` waits for a value that `wait()` never produces, so the third call never runs. Replacing `print(wait())` with `debug(wait())` adds no diagnostic for the same reason.

### Failure and divergence {#rule-trace-prefix}

A static error prevents execution. A failure during evaluation stops the failing computation. A divergent computation continues indefinitely. Only the last two can occur after output has been written. Silence alone cannot distinguish failure, divergence and a computation that will return later.

These examples assume no resource limit. HULK makes no guarantee here about maximum recursion depth or constant space for a call in the final position. [Chapter 12](#sec-failure-and-recovery) will cover failure and recovery.

\newpage

## Mutually recursive definitions {#sec-mutually-recursive-definitions}

The same countdown can alternate between two functions. For a positive integer `n`, `n` is even exactly when `n - 1` is odd.

```hulk
function even(n: Number): Boolean =>
    if (n == 0) true else odd(n - 1);

> Zero is even. Each step changes the parity.
function odd(n: Number): Boolean =>
    if (n == 0) false else even(n - 1);

print(even(4))
```

The calls alternate from `even(4)` through `odd(3)`, `even(2)` and `odd(1)` to `even(0)`. The last call returns `true`. Each waiting call returns that value, so the program prints `true`.

The call to `odd` in `even` is a *forward reference*. Reversing the declarations or removing the [documentation line](#rule-literate-prose) leaves the result unchanged.

### Recursive groups

Two functions are *mutually recursive* when each can call the other, directly or through other functions. A *recursive group* consists of all functions connected in both directions by such calls. A self-recursive function belongs to a group of one when no other function is mutually recursive with it.

HULK considers calls in every branch, including branches an execution may skip. A third function that calls `even` belongs to this group only if a sequence of calls also leads back to it.

\newpage

### Inferring a recursive signature {#rule-recursive-group}

Remove the annotations from both declarations.

```hulk
function even(n) =>
    if (n == 0) true else odd(n - 1);

function odd(n) =>
    if (n == 0) false else even(n - 1);

print(even(4))
```

HULK checks the group together, with one signature per function. Calls from outside the group supply no information about omitted types. Here both subtractions require numeric parameters. [Parameter requirements](#rule-parameter-inference) also pass through calls within the group. For example, if `odd` requires a number, calling `odd(n)` requires `n` to be a number.

For the result, `even` can return `true` or the result of `odd`. In turn, `odd` can return `false` or the result of `even`. Both literal branches supply `Boolean`. Neither body introduces another alternative, so HULK infers `Boolean` for both results.

HULK chooses the *least* result types consistent with the bodies. Each inferred result must be a subtype of the corresponding result in every other solution. For a result that is a union of known types and other functions’ results, follow those result dependencies and take the union of the known types reached. An explicit result annotation supplies a known type. If none can be reached, an annotation is required. Inconsistent requirements are a static error.

### When the calls alone determine too little

Replace just the second declaration with `function odd(n) => even(n - 1);`. Both results are still Boolean because `even` still returns `true` at zero. But `odd(0)` now calls `even(-1)` and the countdown moves away from zero.

Remove the other base case as well.

```hulk
function even(n) => odd(n - 1);
function odd(n) => even(n - 1);

print(even(4))
```

Now the bodies tell us only that the results have the same type. HULK rejects the program. Adding `: Boolean` after the parameter list of `even` supplies the missing type for both functions. The calls then type-check, but neither can return a value to `print`.
