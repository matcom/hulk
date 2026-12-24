# Appendix D. Numbers and ranges {.unnumbered}

This appendix is normative. The numbered chapters and current compilers still use the earlier numeric rules. The observations here specify the behavior required of an implementation of this appendix.

## One numeric type

Every numeral has type `Number`. The spelling determines its value independently of the surrounding expression. Naming a numeric operand in a `let` preserves its type and value. For example, `range(0, 2 + 2)` and `let n = 2 + 2 in range(0, n)` both yield 0, 1, 2 and 3.

Unary minus maps a number to a number. The binary operators `+`, `-`, `*`, `/`, `%` and `^` take two numbers and return a number. Numeric comparisons take two numbers and return a `Boolean`. Every possible pair of alternatives of union operands must satisfy the operator rule. Required operands evaluate once, left to right.

In `function next(x) => x + 1;` addition constrains the parameter and result to `Number`. Both `next(9007199254740992)` and `next(9007199254740992.0)` give `9007199254740993`. No annotation changes how a numeral is read. There is no separate `Int` type, numeric conversion call or integer-only `div` builtin.

## Values and rounding

The finite values are all mathematical integers and all nonintegral IEEE 754 binary64 values, including subnormals. Zero has two signs. There are also two infinities and one NaN. Each finite operand denotes the exact mathematical value it stores.

Let R(x) be the nearest representable value to a finite real x. For magnitudes below 2⁵², round to binary64 with ties to an even significand. At and above 2⁵², round to the nearest integer with ties to an even integer. At this boundary the gap to the next larger positive binary64 value reaches one. Every integer remains available beyond it.

**Zero.** R(0) is +0 unless an operation specifies a sign. A nonzero value that rounds to zero retains its sign. Read a numeral as an exact decimal coefficient times a power of ten and apply R once. A zero coefficient gives +0 for every exponent. Unary minus is a separate operation. Thus `1 / 0.0` gives `Infinity` and `1 / (-0e400)` gives `-Infinity`.

The numerals `9007199254740993`, `9007199254740993.0` and `9.007199254740993e15` denote the same integer. The numeral `1e400` is finite. Resource exhaustion is an implementation failure. It cannot change an exact result into an approximation, infinity or a HULK execution failure.

## Arithmetic and exceptional values

For finite operands, apply R once to each exact sum, difference, product or quotient with nonzero divisor. Round each source operation separately. The stored values of `0.1` and `0.2` already differ from one tenth and one fifth. Their sum prints as `0.30000000000000004`. Equal nonzero finite operands always divide to give 1, even in `1e400 / 1e400`.

For finite x and finite nonzero y, let q be the exact quotient x/y truncated toward zero. The remainder is R(x − qy). In `1 / 0.1` the stored divisor slightly exceeds one tenth. The exact quotient falls just below ten. Division rounds it to 10, but remainder uses q = 9, so `1 % 0.1` gives `0.09999999999999995`. Similarly, `18014398509481985 % 3` gives 2. Computing q from the rounded division would give a remainder of −1.

The following rules take precedence over ordinary arithmetic. Except for the power identities below, a NaN operand gives NaN. A sign product is negative exactly when the two signs differ.

- Negation reverses the sign, including for zero and infinity.
- Opposite infinities sum to NaN. Otherwise an infinite addend determines the sum. Exact cancellation gives +0, except that −0 plus −0 gives −0. Subtraction adds the negated right operand.
- Zero times infinity gives NaN. Every other product with infinity gives infinity. Products and quotients use the sign product, even for zero and infinity.
- Zero divided by zero and infinity divided by infinity give NaN. A remaining zero divisor or infinite dividend gives infinity. A remaining infinite divisor or zero dividend gives zero.
- An infinite dividend or zero divisor gives NaN for remainder. With a finite dividend and infinite divisor, return the dividend. A zero remainder has the dividend’s sign. Thus `1 / (-6 % 3)` gives `-Infinity`.

**Power.** Apply the first matching rule to `x ^ y`.

1. An exponent of either zero or a base of +1 gives 1. Any remaining NaN gives NaN.
2. For an infinite exponent and absolute base 1, return 1. For positive infinity return +∞ if the absolute base exceeds 1 and +0 otherwise. For negative infinity exchange these results.
3. For finite nonzero y, a zero base gives zero for positive y and infinity for negative y. An infinite base exchanges these results. In both cases the result is negative exactly when the base sign is negative and y is an odd integer.
4. A negative finite base with a nonintegral exponent gives NaN. Otherwise apply R to the exact real power.

An integer raised to a nonnegative integer power stays exact. The expression `81129638414606699710187514626049 ^ 0.5` gives `9007199254740993`. Converting the base to binary64 first can lose one unit in the answer.

## Numeric comparison and display

Compare finite numbers by mathematical order. Both zeros compare equal. Negative infinity precedes all finite values and positive infinity follows them. Each infinity equals itself. A comparison involving NaN gives false except for `!=`, which gives true. In particular, `x % 1 == 0` tests whether a number is a finite integer. This is a useful precondition for Euclid’s algorithm. The type `Number` alone does not guarantee it.

Write `0`, `-0`, `Infinity`, `-Infinity` and `NaN` as shown. For a finite nonzero magnitude, choose the shortest significant decimal digit sequence that reads back to the same value under R. Prefer the closest decimal and then an even final digit. Integers must retain their exact value. Omit redundant zeros and the decimal point when possible.

Use fixed notation for leading decimal exponents −6 through 20. Otherwise use one digit before the point, lowercase `e` and an exponent without a plus sign or leading zeros. Prefix negative numbers with `-`. These rules govern `print`, `debug`, `@` and `@@`.

## Range construction and traversal

Both `range(a, b)` and `range(a, b, s)` take numeric arguments and return an immutable `Range`. The default step is +1. Evaluate arguments once in source order. A failure during evaluation stops the call immediately. Once all arguments return, check them even for an empty range. The first nonfinite argument in source order causes `nonfinite_range`. Otherwise a step of either zero causes `zero_step`. Both execution failures point to the offending argument.

For example, `range(debug(3), debug(3), debug(0))` emits all three traces before failing at the third argument. In `range(0, 1 / 0, 0)` the second argument takes precedence. Display a valid range as `Range(a, b, s)` using the three numeric displays without traversing it.

Each traversal starts at exact integer index k = 0. Its first candidate is a itself, preserving the sign of zero. For k > 0 its candidate is R(a + k·s). Form the product and sum exactly before this single rounding. For positive s yield candidates strictly below b. For negative s yield candidates strictly above b. Stop at the first failed test. Advance k by one after each yield, even if consecutive candidates compare equal.

**Termination.** Let N = max(0, ⌈(b − a) / s⌉), computed exactly on the stored values. For positive s the exact candidate at N is at least b. Since R is monotone and R(b) = b, the rounded candidate is also at least b. For negative s reverse both inequalities. Thus a traversal yields at most N elements. Rounding can reach the endpoint early. A loop body may itself fail or diverge.

**Observations.** The following cases distinguish this rule from repeated addition or separately rounded multiplication.

- `range(1, 0, -0.25)` yields 1, 0.75, 0.5 and 0.25.
- `range(0, 1, 0.1)` yields ten elements. A `while` loop starting at zero and adding `0.1` while the value is below 1 runs eleven times. After ten additions its value is `0.9999999999999999`.
- `range(0, 0.9, 0.3)` yields 0, 0.3, 0.6 and `0.8999999999999999`.
- For a = 2⁵³, `range(a, a + 2, 0.5)` yields a, a and a + 1. The next tie rounds to the excluded endpoint.
- `range(-0.3, 4e-17, 0.1)` yields four elements. At index 3 the candidate is `2.7755575615628914e-17`. Rounding the product first would give `5.551115123125783e-17` and skip the fourth iteration.

## Translation to Core

Numerals translate to references to `Number` constants. Arithmetic and comparison translate to pure Prelude bindings with the signatures above. The native `div` of Appendix B implements `/`. The translator sequences effectful operands with `bind`. The following private bindings make validation and traversal total on their declared domains.

```hulk-core
native data Range
native data Index
data Validation = Valid(Range) | BadStart | BadEnd
                | BadStep | ZeroStep
data Candidate = End | Yield(Number)

native def validate(a: Number, b: Number,
                    s: Number): Validation
native def first(): Index
native def advance(k: Index): Index
native def at(r: Range, k: Index): Candidate
```

`Range` contains precisely the valid triples. `Index` contains the natural numbers. The operations `first` and `advance` return zero and the exact successor. The operation `validate` applies the checks in the specified order. After sequencing the arguments, match its result. Translate `Valid(r)` to `Done[Range](r)`. Translate each remaining constructor to `Fail[Range](message)` using the code and argument location above. For every index, `at` applies the single-rounding rule and returns `Yield` with the candidate if it passes the bound test, otherwise `End`.

For `for (x in source) body` evaluate the source once before binding x. Each iteration binds a fresh read-only `Number`. Let S represent the threaded outer state, T the Core representation of the body type and U the representation of its normalized union with `Unit`. The translator supplies `inject` from T to U and `empty` representing `()` in U. Use identity for an unchanged type and map each member to its corresponding injection when widening a union. If T is Unit, U is Unit too.

```hulk-core
data Step[A, S] = Pack(A, S)

def walk[T, U, S](r: Range, k: Index, last: U, state: S,
    body: (Number, S) → IO[Step[T, S]],
    inject: (T) → U): IO[Step[U, S]] =
    match at(r, k) {
        End ⇒ Done[Step[U, S]](Pack[U, S](last, state))
        Yield(x) ⇒ bind[Step[T, S], Step[U, S]](
            body(x, state),
            λ(p: Step[T, S]): IO[Step[U, S]] ⇒
                match p {
                    Pack(v, next) ⇒ walk[T, U, S](
                        r, advance(k), inject(v), next,
                        body, inject)
                })
    }
```

Given the source action `sourceIO` of type `IO[Step[Range, S]]`, use the state it returns, including any updates from constructing the range.

```hulk-core
bind[Step[Range, S], Step[U, S]](
    sourceIO,
    λ(p: Step[Range, S]): IO[Step[U, S]] ⇒
        match p {
            Pack(r, s) ⇒ walk[T, U, S](
                r, first(), empty, s, body, inject)
        })
```

An empty traversal preserves that state and returns Unit through `empty`. A failed body stops the traversal. Earlier writes remain visible. At exit the enclosing translation unpacks the result and updated state.

## Numeric phase documents

A document implementing these rules must use a version distinct from version 5 of Appendix C. Preserve each numeral’s spelling through lexing and its value in constants, captures, pending actions and observations. Use one of these canonical payloads for a number.

```json
{"integer":"9007199254740993"}
{"binary64":"3fe0000000000000"}
{"binary64":"8000000000000000"}
```

The examples encode an integer, 0.5 and −0 respectively. Encode integers including +0 in decimal without a plus sign, leading zeros or negative zero. Use 16 lowercase hexadecimal digits, most significant first, for nonintegral binary64 values, −0, infinities and the sole NaN encoding `7ff8000000000000`. Reject alternative encodings and incompatible versions.

Store a range as its three canonical numeric payloads in argument order, including the default step. Store an index as an integer payload for a nonnegative value. Restore only valid triples and indices. A suspended traversal must preserve its index, last result, state and continuations. For example, a body that increments a counter and prints `readLine()!` on each of three iterations with only two input lines must retain both writes before `empty_option` at the third extraction. Direct and resumed execution must agree on consumed input, output channels and the failure location.
