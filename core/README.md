# HULK Core

This Rust library checks and evaluates the explicit trees of
[Appendix A](../spec/appendices/core.md). A translator builds a `Program`
in memory. The library has no source parser or dependency on the reference
compiler. Install the [numeric build prerequisites](../number/README.md#build-and-test).
Run these commands from the repository root.

```bash
cargo test --locked --manifest-path core/Cargo.toml --all-targets
cargo run --locked --manifest-path core/Cargo.toml --example echo
```

The [echo program](examples/echo.rs) asks `Name?` and echoes one line.
End of input after the prompt prints `Unexpected end of input` on standard
error and exits with status 1. A blank line succeeds.

Use `Program::new(entry)` for the bare calculus. Add data and functions
to the two declaration lists. `check()` returns the entry type or a static
error. `evaluate()` checks the program and returns a value without I/O.
See [the calculus tests](tests/calculus.rs) for identity, higher-order
functions and recursive addition.

`Program::with_prelude(entry, constants)` links the environment of
[Appendix B](../spec/appendices/prelude.md). Use fresh global names for
numeric and string constants and refer to them with `Expr::name`.
The Prelude reserves its names, including `add`. The natural-number
example in Appendix A runs in the bare calculus.

`execute(input, out, err)` checks for a linked `IO[A]` entry before touching
any stream. The returned value has type `A`. Static errors, explicit
`Fail` requests and host device errors have distinct variants.
The Prelude uses [Appendix D](../spec/appendices/numbers.md) arithmetic.
`Constant::Number` and `Value::Number` hold a `hulk_number::Number`.
`evaluate`, `Verified::pending`, `execute` and `Verified::resume` propagate
integer budget errors as `ExecutionError::Numeric`.
The [interaction tests](tests/prelude.rs) use in-memory streams.

The evaluator keeps pending calls on an explicit stack. The checker
grows the stack on demand when traversing generated continuations.
Very deep type signatures and destruction of deeply nested values remain
subject to the host stack limit.

The [Expressions frontend](../frontend/README.md) compiles programs
from chapters 1 through 3 to these trees. Its pure bindings include subtraction, multiplication,
remainder, negation, numeric and string comparisons and string quoting.
`showNumber` uses fixed notation for decimal exponents from −6 to 20
inclusive and preserves signed zero. The Prelude links `validate`, `first`,
`advance`, `at` and `showRange`. A Core match handles validation failures
and selects between `Yield` and `End`. The shared number crate checks
range triples and natural indices when a saved action is decoded.
