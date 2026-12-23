# HULK expressions

This crate translates the [Expressions chapter](../spec/chapters/01-expressions.md)
to [HULK Core](../core/README.md). Run from the repository root with Rust 2024.

```bash
cargo build --locked --manifest-path frontend/Cargo.toml
printf '%s\n' 'print(readLine()! @@ debug(80 + 91) / 2 @ "%");' > average.hulk
frontend/target/debug/hulk check average.hulk
printf 'Midterm:\n' | frontend/target/debug/hulk run average.hulk
```

The check succeeds silently. The run writes `Midterm: 85.5%` to stdout and
`80 + 91 = 171` to stderr. Each line ends with LF. A program's final value
stays silent. Both commands exit 0 on success, 1 on error and 2 for invalid
command usage. Diagnostics include the file and, for source errors, the
one-based line and Unicode scalar column.

## Translation

`hulk_frontend::compile(source)` returns a checked `hulk_core::Program`.
The parser records operator locations and retains the original tokens
for `debug` and postfix `!`. It accepts a single expression with an optional
final semicolon. Blocks may contain multiple expressions. The parser limits
expression height and recursive nesting to 96. Block length is independent
of these limits. Declarations and later chapters remain outside this subset.

Each subtree produces an explicit `IO[A]`. For example, the translator
binds the left and right sides of `readLine()! > readLine()!` in that order.
Only after both reads succeed does it apply `ltString` to the second value
and the first. `!` selects between `Some` and `None` with a Core match.
A failed selection yields `Fail`. The executor stops before the next read.

`Program::check` gives the entry type, `evaluate` returns the pending action
without touching a device, and `execute` runs it on the supplied streams.
The frontend uses only the Core library at runtime. The previous compiler
still verifies the numbered chapters independently.

## Tests

```bash
cargo test --locked --manifest-path frontend/Cargo.toml --all-targets
```

The chapter test reads the Markdown and its [expectations](../spec/examples/01-expressions.json).
It checks the type, returned value, streams and failures. Other tests run
the CLI and exercise the rules described in the chapter text.
