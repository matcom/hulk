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

## Inspect a phase

```bash
printf '%s\n' 'readLine()!' > read.hulk
frontend/target/debug/hulk compile read.hulk --until evaluate > action.json
printf 'one\ntwo\n' | frontend/target/debug/hulk resume action.json --until execute
```

The first command that invokes HULK leaves stdin untouched. The second
reports `one` as the returned string and `one\n` as the consumed input.
Use `run` for direct terminal I/O. Both inspection commands write one
[Appendix C](../spec/appendices/phases.md) document to stdout. A language
failure exits 1 with diagnostics. File and document errors go to stderr.

A successful document can resume at any later phase. Version 1 fixes the
chapter 1 rules and Prelude, including the native bindings. Use documents
from a trusted compiler. A saved continuation is executable code.

| Phase | Result |
| --- | --- |
| `lexer` | Tokens with original spelling, decoded literals and half-open UTF-8 byte ranges |
| `parser` | Postorder nodes indexed from zero, with ordered children, expression span and diagnostic site |
| `resolve` | The same nodes with names bound to immutable global Prelude symbols |
| `typecheck` | Source types and chosen operations. Chapter 1 has no implicit numeric conversions |
| `lower` | Constants and Core terms in postorder. Each term records its source origin |
| `corecheck` | Independently inferred types indexed like the terms. The final type belongs to the entry |
| `evaluate` | Checked code and a pending action with indexed values and environments |
| `execute` | Result type, returned value or failure, consumed input and captured output streams |

Each Core form consumes its immediate subtrees from the end of a stack
and pushes one expression. `Apply(n)` consumes the callee and its n
arguments. `Match` consumes the subject and one body per arm. On import
the compiler checks Core again and compares the recorded types.

Numbers use 16 hexadecimal digits for the binary64 bits, most significant
digit first. The root and field indices select entries in `values`.
A closure references an environment and a code index. Code indices enumerate
functions and their nested lambdas in preorder, then entry lambdas.
The fixed Prelude contributes `pure`, `bind` and its read and write lambdas.
A closure inside a generic function also records the concrete type arguments
in `args`. Before any I/O, `resume` checks the pending action against the
verified entry type, including every captured binding and continuation.
References to the same shared string reuse one index in `values`.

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
The previous compiler
still verifies the numbered chapters independently.

## Tests

```bash
cargo test --locked --manifest-path frontend/Cargo.toml --all-targets
```

The chapter test reads the Markdown and its [expectations](../spec/examples/01-expressions.json).
It checks the type, returned value, streams and failures. Other tests run
the CLI and exercise the rules described in the chapter text.
