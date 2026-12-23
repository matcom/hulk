# Functions

A function is a named computation with zero or more parameters. A call supplies an argument for each parameter. Once all the arguments have produced values, HULK binds those values to the parameters and evaluates the body. The value of the body is the result of the call.

## Declarations and calls

A function declaration begins with `function`, followed by the name and a parameter list in parentheses. Declarations precede the program’s final expression.

The function `gcd` implements Euclid’s algorithm from Chapter 3.

```hulk {id=three-terms}
function gcd(a: Int, b: Int): Int {
    let mut x = a, mut y = b in {
        while (y != 0) {
            let r = (x % y)! in {
                x := y;
                y := r;
            }
        };
        x
    }
}

print(gcd(gcd(150, 100), 75))
```

In `gcd(a: Int, b: Int): Int`, the first two annotations give the parameter types. The annotation after the closing parenthesis gives the result type. Each argument must fit its parameter, so the three integer literals have type `Int`.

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
function limit(): Int => 9007199254740992 + 1;

limit()
```

The expected type reaches both operands of the addition. The result is `{{case.exact-limit.1.value}}`. Without the annotation, both literals default to `Number` and the sum rounds to `9007199254740992`.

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
function increment(n: Int) => n := n + 1;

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

Each function has one signature throughout the program. HULK combines the constraints from its body, annotations and every call, including calls in unused functions. Each parameter must have a unique type before an otherwise unconstrained integer literal defaults to `Number`.

```hulk {id=infer-half}
function half(x) => x / 2;

half(5)
```

Division requires two `Number` operands. This determines the type of `x` and the result type. The call returns `{{case.infer-half.1.value}}`.

```hulk {id=ambiguous-next}
function next(x) => x + 1;

next(5)
```

Both `Int` and `Number` support addition. The literals `1` and `5` fit either type. HULK reports `ambiguous_parameter` because both signatures satisfy the whole program.

```hulk {id=decimal-next}
function next(x) => x + 1;

next(5.0)
```

The decimal point fixes the argument at `Number`. The parameter and both operands of the addition have that type. The result is `{{case.decimal-next.1.value}}`.

```hulk {id=context-next}
function next(x) => x + 1;

let n = 5, result: Int = next(n) in result
```

The annotation on `result` requires integer addition in `next`. That fixes `x` at `Int`, so `n` and its initializer also have type `Int`. The program returns the integer `{{case.context-next.1.value}}`.

```hulk {id=conflicting-next}
function next(x) => x + 1;

{ next(5.0); let result: Int = next(5) in result }
```

The first call requires a `Number` parameter. The second requires an `Int` result and therefore an `Int` parameter. No signature satisfies both calls. HULK reports `operand_type` before either call runs.

```hulk {id=exact-next}
function next(x: Int) => x + 1;

next(9007199254740992)
```

The parameter gives the argument type `Int`, and `x` gives the same type to `1`. The result is exactly `{{case.exact-next.1.value}}`. With `x: Number`, the sum rounds back to `9007199254740992`.

A result annotation can settle the same ambiguity.

```hulk {id=result-constraint}
function next(x): Int => x + 1;

next(5)
```

The expected result type reaches both operands of the addition, so `x` has type `Int`. The call returns `{{case.result-constraint.1.value}}`.

A later use can also determine the type of an earlier expression.

```hulk {id=whole-body}
function half(x) => { x + 1; x / 2 };

half(5)
```

Division requires `Number`, so both the addition and the division operate on numbers of that type. The block returns `{{case.whole-body.1.value}}`.

## Passing a value with a known type

A parameter can determine the type of a literal through a binding.

```hulk {id=bound-number}
function next(x: Int) => x + 1;

let n = 5 in next(n)
```

The parameter requires `Int`, so the initializer supplies the integer `5`. The call returns `{{case.bound-number.1.value}}`.

An explicit conversion produces an integer argument while `n` retains its type.

```hulk {id=converted-argument}
function next(x: Int) => x + 1;

let n = 5.0 in next(Int(n)!)
```

The conversion returns `Ok(5)`. Extraction supplies the integer `5` and the call returns `{{case.converted-argument.1.value}}`. With `5.5`, the conversion returns `Err(Fractional)` and the extraction stops execution before the body runs.

A requirement on a call can reach a literal in the function body.

```hulk {id=fixed-result}
function one() => 1;

let n: Int = one() in n
```

The annotation on `n` requires an `Int` result from `one`. Its body supplies the integer `{{case.fixed-result.1.value}}`.

## Recursion

A function can call itself. Each step of Euclid’s algorithm replaces the pair `(a, b)` with `(b, a % b)` when `b` is nonzero. A recursive call can pass the new pair directly.

```hulk {id=recursive-gcd}
function gcd(a: Int, b: Int): Int =>
    if (b == 0) a
    else gcd(b, (a % b)!);

gcd(150, 100)
```

The calls receive `(150, 100)`, `(100, 50)` and `(50, 0)` in order. The last call returns `50` without evaluating the remainder. Each waiting call returns the value it receives, so the entire expression returns `{{case.recursive-gcd.1.value}}`.

For nonnegative inputs, each nonzero divisor gives a smaller nonnegative remainder. This is why the calls eventually reach the base case.

A recursive call can also leave work pending in its caller.

```hulk {id=recursive-sum}
function sum(n: Int): Int =>
    if (n == 0) 0 else n + sum(n - 1);

sum(3)
```

Each call retains its own `n`. Once `sum(0)` returns `0`, the pending additions give `1 + 0`, then `2 + 1` and finally `3 + 3`. The result is `{{case.recursive-sum.1.value}}`.

## Mutual recursion

Functions can call functions declared later in the file. Two functions that call each other are mutually recursive.

```hulk {id=parity}
function even(n: Int) =>
    if (n == 0) true else odd(n - 1);

function odd(n: Int) =>
    if (n == 0) false else even(n - 1);

even(3)
```

The calls proceed from `even(3)` to `odd(2)`, `even(1)` and finally `odd(0)`. The result is `{{case.parity.1.value}}`. These definitions work for nonnegative integers. Starting at a negative integer, subtracting one moves farther from zero.

HULK checks the two declarations together. Both base cases return a `Boolean`, and each recursive branch returns the other function’s result. Both result types are therefore `Boolean`.

The base cases can also supply different types.

```hulk {id=recursive-union}
function left(n: Int) =>
    if (n == 0) true else right(n - 1);

function right(n: Int) =>
    if (n == 0) "stop" else left(n - 1);

left(1)
```

The base case of `left` supplies `Boolean`. The base case of `right` supplies `String`. Each call adds the other function’s alternative to its own result type. Both functions therefore return `Boolean | String`. The value of `left(1)` is `"{{case.recursive-union.1.value}}"`.

HULK starts with the known results of the group and propagates alternatives through recursive calls until the types stop changing. Each function receives the smallest finite union consistent with its body. If the cycle provides too little information to establish such a type, a result annotation is necessary.

```hulk {id=unknown-result}
function repeat() => repeat();

42
```

Here the only information about the result is that it has the same type as itself. HULK rejects the declaration. In `function repeat(): Int => repeat();`, the annotation supplies the missing type. The program then returns `42`. Calling `repeat()` would never produce an integer.

An operator can provide enough information to determine a recursive result even when the function has no base case.

```hulk {id=recursive-remainder}
function f() => f() % f();

0
```

The two operands and the result of `%` must all have the same type because all three are results of `f`. With `Int` operands, the remainder has type `Result<Int, DivisionByZero>`. Only `Number` satisfies all three requirements. With `+` in place of `%`, both numeric types would fit and the declaration would need an annotation.

The program returns `{{case.recursive-remainder.1.value}}`. The entry expression never calls `f`. A unique result type gives no guarantee that a call will terminate.
