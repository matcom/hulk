# Functions

A function is a named computation with zero or more parameters. A call supplies an argument for each parameter. Once all the arguments have produced values, HULK binds those values to the parameters and evaluates the body. The value of the body is the result of the call.

## Declarations and calls

A function declaration begins with `function`, followed by the name and a parameter list in parentheses. Declarations precede the program’s final expression.

The function `gcd` implements Euclid’s algorithm from Chapter 3.

```hulk {id=three-terms}
function gcd(a: Number, b: Number): Number {
    let mut x = a, mut y = b in {
        while (y != 0) {
            let r = x % y in {
                x := y;
                y := r;
            }
        };
        x
    }
}

print(gcd(gcd(150, 100), 75))
```

In `gcd(a: Number, b: Number): Number`, the first two annotations give the parameter types. The annotation after the closing parenthesis gives the result type. Each argument must fit its parameter. The algorithm also requires positive integers. A `Number` annotation alone cannot enforce that precondition.

Parameters are read-only. Each call creates fresh bindings for its parameters and local variables. The loop changes the local copies `x` and `y`. The block returns `x` even when the loop runs zero times.

The inner call `gcd(150, 100)` returns `50`. The outer call `gcd(50, 75)` returns `{{case.three-terms.1.stdout}}`, which `print` displays. Dividing the three terms of 150:100:75 by 25 gives the ratio 6:4:3.

## Expression bodies

An expression body begins with `=>` and ends with a semicolon. A block body ends at its closing brace.

```hulk {id=average-function}
function average(a: Number, b: Number) => (a + b) / 2;

average(80, 91)
```

This returns `{{case.average-function.1.value}}`. Without a result annotation, HULK infers the result type from the body. Here division gives `Number`.

A result annotation gives the body an expected type.

```hulk {id=exact-limit}
function limit(): Number => 9007199254740992 + 1;

limit()
```

The result is `{{case.exact-limit.1.value}}`. Removing the annotation leaves the sum unchanged. HULK represents both operands and their sum exactly.

## Argument order

HULK evaluates the arguments once each, from left to right, before entering the body. Here the body uses the two names in reverse order.

```hulk {id=reverse-names}
function line(): String => readLine()!;
function bySurname(first: String, last: String) =>
    last @ "," @@ first;

print(bySurname(line(), line()))
```

**Input**

```text {id=reverse-names-1-stdin}
{{case.reverse-names.1.stdin}}
```

**Output**

```text {id=reverse-names-1-stdout}
{{case.reverse-names.1.stdout}}
```

The parentheses in `line()` enclose an empty argument list. Each call reads one line. If the input ends after `Ada`, the second extraction fails. The `!` inside `line` permits execution to stop there, even when another function calls it. Earlier reads and writes stand. Neither `bySurname` nor `print` runs.

Even an unused parameter receives its argument.

```hulk {id=unused-argument}
function twice(x: Number, ignored: Unit) => x + x;

print(twice(debug(3), print("ready")))
```

The first argument writes `{{case.unused-argument.1.stderr}}` to standard error once. The second prints `ready`. The body uses the value `3` twice, and the outer call prints `6`.

## Scope and checking

A function sees its parameters and its own local bindings. A binding around a call is outside the function’s scope.

```hulk {id=caller-scope}
function scale(x: Number) => x * factor;

let factor = 2 in scale(3)
```

The binding of `factor` is visible at the call to `scale`. Inside the declaration of `scale`, the name is undefined. A second parameter named `factor` would give the body its own binding.

A function cannot replace `print` or `debug`. Function names must be unique in a file, and parameter names must be distinct within a declaration. Each call must supply exactly one argument per parameter. HULK checks every body before execution, including those the program never calls.

```hulk {id=unused-body}
function increment(n: Number) => n := n + 1;

print("start")
```

The assignment to the parameter is invalid, so nothing prints. The body `n + 1` would return the incremented value directly.

Supplying too few arguments also prevents execution.

```hulk {id=missing-argument}
function pair(a: String, b: String) => a @@ b;

pair(readLine()!)
```

The call supplies one argument for two parameters. HULK rejects it before reading any input.

## Inferring parameter types

HULK combines the requirements of every use of a parameter in the body with those of the declared result. Each unannotated parameter must have a unique type before HULK checks any calls to the function.

```hulk {id=infer-half}
function half(x) => x / 2;

half(5)
```

Division requires two `Number` operands. This determines the type of `x` and the result type. The call returns `{{case.infer-half.1.value}}`.

Addition also determines both operand types, even when the only other operand is an integer literal.

```hulk {id=exact-next}
function next(x) => x + 1;

next(9007199254740992)
```

The result is exactly `{{case.exact-next.1.value}}`. Writing the argument as `9007199254740992.0` gives the same result.

When the body simply returns a parameter, it gives us no way to choose the parameter’s type.

```hulk {id=ambiguous-parameter}
function identity(x) => x;

identity(5)
```

HULK rejects the declaration. The argument in the call cannot supply the missing information. A result annotation can.

```hulk {id=result-constraint}
function identity(x): Number => x;

identity(5)
```

The body must produce a `Number`, so `x` must have that type. The call returns `{{case.result-constraint.1.value}}`.

A later use can also determine the type of an earlier expression.

```hulk {id=whole-body}
function half(x) => { x == x; x / 2 };

half(5)
```

Several types support equality. Division requires `Number`, so the comparison uses numeric equality. The block returns `{{case.whole-body.1.value}}`.

## Passing a value with a known type

A parameter specifies which values the function accepts. Giving an argument a name preserves its type and value.

```hulk {id=bound-number}
function next(x: Number) => x + 1;

let n = 5.0 in next(n)
```

The initializer gives `n` type `Number`. The call returns `{{case.bound-number.1.value}}`, just as `next(5)` does.

A string of digits still has type `String`.

```hulk {id=wrong-argument}
function next(x: Number) => x + 1;

let n = "5" in next(n)
```

HULK rejects the call before entering the body.

The signature of a function is fixed at its declaration. Neither the arguments nor the expected type of a call change that signature.

```hulk {id=fixed-result}
function one() => 1;

let n: String = one() in n
```

The literal in the body has type `Number`. The binding requires `String`, so HULK rejects the program.

## Recursion

A function can call itself. Each step of Euclid’s algorithm replaces the pair `(a, b)` with `(b, a % b)` when `b` is nonzero. A recursive call can pass the new pair directly.

```hulk {id=recursive-gcd}
function gcd(a: Number, b: Number): Number =>
    if (b == 0) a
    else gcd(b, a % b);

gcd(150, 100)
```

The calls receive `(150, 100)`, `(100, 50)` and `(50, 0)` in order. The last call returns `50` without evaluating the remainder. Each waiting call returns the value it receives, so the entire expression returns `{{case.recursive-gcd.1.value}}`.

For nonnegative integer inputs, each nonzero divisor gives a smaller nonnegative remainder. This is why the calls eventually reach the base case.

A recursive call can also leave work pending in its caller. The following function sums the integers from 1 through a nonnegative integer `n`.

```hulk {id=recursive-sum}
function sum(n: Number): Number =>
    if (n == 0) 0 else n + sum(n - 1);

sum(3)
```

Each call retains its own `n`. Once `sum(0)` returns `0`, the pending additions give `1 + 0`, then `2 + 1` and finally `3 + 3`. The result is `{{case.recursive-sum.1.value}}`.

## Mutual recursion

Functions can call functions declared later in the file. Two functions that call each other are mutually recursive.

```hulk {id=parity}
function even(n: Number) =>
    if (n == 0) true else odd(n - 1);

function odd(n: Number) =>
    if (n == 0) false else even(n - 1);

even(3)
```

The calls proceed from `even(3)` to `odd(2)`, `even(1)` and finally `odd(0)`. The result is `{{case.parity.1.value}}`. These definitions work for nonnegative integers. Starting at a negative integer, subtracting one moves farther from zero.

HULK checks the two declarations together. Both base cases return a `Boolean`, and each recursive branch returns the other function’s result. Both result types are therefore `Boolean`.

The base cases can also supply different types.

```hulk {id=recursive-union}
function left(n: Number) =>
    if (n == 0) true else right(n - 1);

function right(n: Number) =>
    if (n == 0) "stop" else left(n - 1);

left(1)
```

The base case of `left` supplies `Boolean`. The base case of `right` supplies `String`. Each call adds the other function’s alternative to its own result type. Both functions therefore return `Boolean | String`. The value of `left(1)` is `"{{case.recursive-union.1.value}}"`.

HULK starts with the known results of the group and propagates alternatives through recursive calls until the types stop changing. Each function receives the smallest finite union consistent with its body. If the cycle provides too little information to establish such a type, a result annotation is necessary.

```hulk {id=unknown-result}
function repeat() => repeat();

42
```

Here the only information about the result is that it has the same type as itself. HULK rejects the declaration. In `function repeat(): Number => repeat();`, the annotation supplies the missing type. The program then returns `42`. Calling `repeat()` would never produce a value.
