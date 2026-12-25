# HULK expressions

This crate translates [Expressions](../spec/chapters/01-expressions.md),
[Variables and Conditionals](../spec/chapters/02-variables-and-conditionals.md)
and [Loops](../spec/chapters/03-loops.md)
to [HULK Core](../core/README.md). Install Rust 2024 and the [native build prerequisites](../number/README.md#build-and-test).
Run from the repository root.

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

A successful document can resume at any later phase. Version 8 includes generated functions and preserves
[Appendix D](../spec/appendices/numbers.md) numbers, ranges and indices. Regenerate earlier documents
from source before resuming. Use documents from a trusted compiler. A saved continuation is executable code.

| Phase | Result |
| --- | --- |
| `lexer` | Tokens with original spelling, decoded literals and half-open UTF-8 byte ranges |
| `parser` | Postorder nodes indexed from zero, with ordered children, expression span and diagnostic site |
| `resolve` | Local declaration IDs and references, plus global Prelude symbols |
| `typecheck` | Source types and chosen operations. Chapter 1 has no implicit numeric conversions |
| `lower` | Source type, data and function declarations, constants and Core terms in postorder. Each term records its source origin |
| `corecheck` | Independently inferred types indexed like the terms. The final type belongs to the entry |
| `evaluate` | Checked code and a pending action with indexed values and environments |
| `execute` | Source and concrete types, returned value or failure, consumed input and captured output streams |

Each Core form consumes its immediate subtrees from the end of a stack
and pushes one expression. `Apply(n)` consumes the callee and its n
arguments. `Match` consumes the subject and one body per arm. On import
the compiler checks Core again and compares the recorded types.

Through resolution, `digits` preserves the source spelling, including
the exponent. Type checking rounds once and sets the type to `Number`.
For example, `9007199254740993.0` becomes `{"Number":{"integer":"9007199254740993"}}`.
Integers including +0 use canonical decimal strings. Fractions, −0,
infinities and NaN use 16 lowercase hexadecimal digits under `binary64`,
most significant first. Only `7ff8000000000000` represents NaN. Constants,
captured bindings and observations use this same encoding. Imports reject
alternative encodings and earlier versions. Exceeding the integer bit budget
reports `tool resource_limit` on stderr and exits 1 without a phase document.

The root and field indices select entries in `values`.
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
of these limits. A `Let` contributes one level per binding above its
tallest child, since the continuations nest. A list of literal bindings with
a simple body can contain up to 94 declarations.

In `let x = 2, x = x + 3 in x * x`, the parser emits a `Let` with two
`Bind` children and a body. Each binding spans the declaration through the
initializer, with the name as its diagnostic site. The optional annotation
has its own name and span. The checker accepts `Number`, `String`, `Boolean`,
`Range` and `Unit` annotations without conversion. It can also infer `Option[String]`
from `readLine()`.

Resolution numbers declarations from zero in postorder as their initializers
finish. Each `Local` names the nearest visible declaration by ID. The addition
uses ID 0, the product uses ID 1 twice, and both IDs leave scope after the
body. Calls look up Prelude functions separately. Translation nests
`bind` continuations with fresh parameters `$local0` and `$local1`. Each
initializer runs once in order, even when its parameter goes unused.

A binding starts at the optional `mut`. Its declaration carries `name` and
`mutable` from the parser onward. For `let mut x = 1, y = 2 in x := y`,
only `x` is writable. The parser groups `x := y := a | b` as
`x := (y := (a | b))`. The destination must be a bare local name. Grouping the
whole assignment as `(x := 2)` is valid. Grouping the destination as
`(x) := 2` produces `invalid_target`. The checker reports a read-only
local as `read_only` and an incompatible
right side as `operand_type`. The latter points at `:=`. Every possible
right-side type must belong to the destination type. The assignment
itself retains that full type.

Prefix `!` negates a Boolean and has the precedence of unary minus.
Comparisons bind more tightly than `&`, which binds more tightly than `|`.
Each `Conditional` has three children in order, the condition, the true
branch and the false branch. Each `elif` starts another `Conditional` in
the false branch and counts toward the nesting limit. The final `else`
is required. The checker visits every child. It flattens nested unions,
eliminates duplicates and orders the alternatives as `Number`, `String`,
`Boolean`, `Unit`, `Option[String]`, `Range`. A single alternative keeps its own type.
An annotation must accept every alternative. Arithmetic requires numbers,
and comparisons require a single common comparable type. Printing, debugging
and concatenation work when every alternative is printable.

For `if (true) 1 else "error"`, the translator emits one data declaration
named `Number | String` with a unary constructor per member. The selected
action injects its result into this type. Widening a smaller union uses
a match to inject each payload into the larger union. Printing also matches
on the constructor to choose the representation. A saved action retains the
tags in its environment. Execution reports `source_type` as `Number | String`,
`concrete_type` as `Number` and the payload as the value. On failure the
last two fields are null. The `type` field holds the Core result type.

For `a & b`, the translator binds the result of `a` once and matches it
against `True` and `False`. The true arm contains the action for `b`.
The false arm returns `pure(False)`. For `a | b`, the true arm returns
`pure(True)` and only the false arm evaluates `b`. A conditional selects
between two translated actions in the same way.

A subtree that updates locals returns an IO action carrying its result
and the new values in a generated product. For example, after `x := 3`
with a numeric destination, `$Pack1(3, 3)` carries the expression value
and the next value of `x`. A match in the continuation binds both fields.
An unsuccessful right side never reaches the constructor. An arm without
a write forwards the incoming value. Both arms share the continuation.
At the end of a scope, the translator drops the fields for its own locals.

Each `while` becomes a recursive Core function. It takes the previous result
(initially `()` widened to the loop type) and all in-scope bindings. The
condition's continuation either returns the result with updated locals or
runs the body. The body's continuation calls the function in tail position.
Only the next iteration needs to stay live, even when a read suspends it.
Each generated function has its own postorder `terms` array. The checked
`types` array covers the functions in declaration order followed by the entry.

The `range` call evaluates its two or three operands in order, then matches
the result of `validate`. A failure points to the first nonfinite argument
or the zero step. A `for` evaluates its source once. Its generated `$walk`
function takes the range, an exact index, the previous result and the
enclosing locals. A `Yield` arm binds the fresh read-only number and
passes the body's updated state and widened result to the next call.
An `End` arm returns the previous result, initially `()`, and the current
state. Saved ranges include all three numbers. An index uses a canonical
nonnegative integer payload.

Each subtree without updates produces an explicit `IO[A]`. For example, the translator
binds the left and right sides of `readLine()! > readLine()!` in that order.
Only after both reads succeed does it apply `ltString` to the second value
and the first. Postfix `!` selects between `Some` and `None` with a Core match.
A failed selection yields `Fail`. The executor stops before the next read.

`Program::check` gives the entry type, `evaluate` returns the pending action
without touching a device, and `execute` runs it on the supplied streams.
The [reference compiler](../reference/README.md) verifies the numbered chapters independently.

## Tests

```bash
cargo test --locked --manifest-path frontend/Cargo.toml --all-targets
```

The chapter tests compare the Markdown examples with the expectations for
[chapter 1](../spec/examples/01-expressions.json), [chapter 2](../spec/examples/02-variables-and-conditionals.json)
and [chapter 3](../spec/examples/03-loops.json).
They check the type, returned value, streams and failures. The phase tests
compare fresh-process resumption with direct compilation on all 28 forward
pairs for each accepted program and through the first failing phase for
each rejection. Chapter 3 exercises 376 pairs across 12 successes, two
type errors and one runtime failure. Other tests run
the CLI and exercise the rules described in the chapter text.
