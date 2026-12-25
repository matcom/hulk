# HULK Number and Range

This crate implements [Appendix D](../spec/appendices/numbers.md) for both
compilers. Parse the unsigned source token with `str::parse::<Number>()`.
Apply unary minus separately. Use `Display` for language output and Serde
for the numeric payload inside a versioned phase document. The enclosing
compiler owns the version check and retains the original token spelling.

## Why this rounds once

Rug stores each value exactly in an MPFR float. For a finite nonzero
magnitude in [2^(e−1), 2^e), a precision of p bits gives spacing 2^(e−p).
A two-bit evaluation toward zero finds e without rounding up to the next
interval. We discard its significand and evaluate the original expression
at max(53, e) bits with nearest-even rounding. This gives binary64 spacing
below 2^52 and unit spacing above it. At a carry into the next interval
the new value is a power of two, still exact. For subnormals Rug passes
MPFR's rounding direction to subnormalization so it can distinguish a
true tie from a value that rounded onto a midpoint.

The [MPFR manual](https://www.mpfr.org/mpfr-current/mpfr.html) specifies
the rounding contracts used here. Decimal input uses `mpfr_strtofr`.
Rug's `%` uses `mpfr_fmod`, which truncates the exact quotient. Its
`Pow` uses `mpfr_pow`, including the zero and unit identities, odd integer
signs and correctly rounded real powers. Neither operand passes through
a host double. MPFR comparisons preserve integer order and leave NaN
unordered. Only the codec and display use binary64, where every stored
nonintegral finite value is already exact. Ryū JS supplies shortest
decimals for those values. Integers use all their decimal digits before
we adjust the notation.

## Range traversal

Evaluate all arguments in source order before calling `Range::validate`.
Pass `None` for the default step. Map `BadStart`, `BadEnd` and `BadStep` to
`nonfinite_range` at the corresponding argument and `ZeroStep` to
`zero_step` at the step. Display uses the validated triple directly.
Each `range.iter()` owns a fresh index. Core can instead store
`Index::first()`, call `range.at(&index)` and use `index.advance()` after
each yield. Serde restores a validated triple and a canonical natural
index independently.

Index zero returns the original start when in bounds. Later candidates
use MPFR fused multiply-add with an exact copy of the integer index.
The product can exceed the Number budget and still cancel against the
start. Only the final rounded candidate matters. If that value exceeds
the budget, it has passed every possible endpoint in the direction of
travel. A span is below 2^(1,048,576 + 1) and the minimum step magnitude
is 2^-1074, so indices of 2^(1,048,576 + 1075) or more also imply end.
Indices below that threshold can require more bits than a Number.

## Tool limits

The implementation budgets 1,048,576 bits per integer magnitude. Larger
results return `Error::ResourceLimit`, including a rounding carry past
the budget. Overflow in the directed probe saturates at MPFR's maximum
finite exponent, which exceeds the budget. MPFR underflow is far below
half a binary64 subnormal and preserves the sign of zero. Genuine
infinities still follow Appendix D. Extremely small inputs and zero
coefficients therefore need no allocation proportional to their exponent.

Propagate resource exhaustion as a tool failure. Never emit a HULK
diagnostic, an IO failure value or an approximate number for it.
Serde reports over-budget integers as document import errors. The budget
does not bound source length, native scratch space or total live values.
Allocator exhaustion can still terminate the process.

## Build and test

Use Rust 2024 with Cargo, rustfmt and Clippy. On Linux the bundled GMP
and MPFR build needs a C compiler, make, m4 and diffutils. The Ubuntu
CI runner provides these. Cargo builds the pinned native sources and
reuses their per-user cache across target directories. The
`c-no-tests` feature skips the upstream C test suites during compilation.
The HULK job runs the following checks from this directory.

```bash
# Verify shared numeric semantics
cargo fmt --check &&
cargo clippy --locked --all-targets -- -D warnings -D clippy::unwrap_used -D clippy::expect_used &&
cargo test --locked --all-targets
```
