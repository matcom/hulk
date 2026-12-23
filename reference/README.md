# Programming HULK · Reference compiler

Run these commands from the repository root with Rust 2024 edition support.
This crate is independent of the legacy compiler course and BANNER.

```bash
cargo build --locked --manifest-path reference/Cargo.toml --bin hulk
printf '%s\n' 'print(debug(readLine()!) @@ 2 ^ 3);' > example.hulk
reference/target/debug/hulk compile example.hulk
printf 'Total\n' | reference/target/debug/hulk run example.hulk
```

The last command writes `Total 8` to stdout and `readLine()! = "Total"` to
stderr, each followed by LF. The program's return value stays silent. The
entire file must pass checking before execution can read or write anything.
A runtime error stops execution and preserves earlier writes. Errors go to
stderr with the path, line, column, phase and code. Run exits 0 on success
and 1 on error. Invalid command usage exits 2. A failed write of an error
message to stderr preserves the corresponding exit status.

## Compile JSON

`hulk compile FILE.hulk` reads only the UTF-8 source file. It writes one JSON
document to stdout, leaves stderr empty and exits 0 for a verified program
or 1 for a compilation failure. It never evaluates expressions. A write or
flush failure on stdout also exits 1. In that case the document can be
incomplete.

For a file named `example.hulk` containing just `2`, the result is

```json
{
  "ok": true,
  "file": "example.hulk",
  "program": {
    "source": "2",
    "root": {
      "span": {
        "start": {"offset": 0, "line": 1, "column": 1},
        "end": {"offset": 1, "line": 1, "column": 2}
      },
      "site": {
        "start": {"offset": 0, "line": 1, "column": 1},
        "end": {"offset": 1, "line": 1, "column": 2}
      },
      "type": "Number",
      "kind": "number",
      "value": 2.0,
      "children": []
    }
  }
}
```

A program with declarations also has a `functions` array in source order.
Each entry records its `name`, full declaration `span`, name `site`,
`parameters`, resolved `result` and verified `body`. Each parameter records
its `name`, name `site`, `type` and zero-based frame `slot`. Local slots
follow those read-only parameter slots. A recursive call refers to an array
index, so even cyclic programs have finite JSON documents.

The runtime walks this same tree. Every expression has a full expression `span`,
the principal token's `site` (for example the postfix `!`), a static `type`,
a resolved `kind` and an array of `children` in source order. Some children are skipped at runtime. Ranges
include the start and exclude the end. UTF-8 byte offsets start at zero.
Lines and Unicode scalar columns start at one. LF starts a new line.

| Kind | Meaning |
| --- | --- |
| `number`, `text`, `boolean` | `value` holds a binary64 number, decoded string or Boolean. Literal overflow is encoded as the string `"Infinity"`. |
| `int` | `value` is a decimal string so a JSON reader can preserve every digit. |
| `unit`, `group`, `block` | The sole Unit value, one parenthesized expression, or a sequence of zero or more expressions. |
| `negate`, `add`, `subtract`, `multiply`, `divide`, `remainder`, `power` | The operand types select Number or exact Int arithmetic. Integer remainder yields a checked result. Negation has one child, the others two. |
| `concat`, `concat_space` | Join two printed forms with zero or one space. |
| `equal`, `not_equal`, `less`, `less_equal`, `greater`, `greater_equal` | Two operands of the same comparable type, returning Boolean. |
| `call` | `builtin.name` is `print`, `debug`, `readLine`, `Number`, `Int`, `div` or `range`. Arguments appear as children in source order. For debug, `builtin.expression` preserves the argument's spelling with comments and whitespace collapsed. |
| `invoke` | A user function. `name` gives the spelling and `function` indexes `program.functions`. The children are the arguments in evaluation order. |
| `extract` | One Option or Result child yields its success value or fails at the operator. `expression` is the normalized source of the extraction. |
| `let` | Sequential `bind` children followed by the body. The body determines the result. |
| `bind` | One initializer. The new `name`, `slot`, `mutable` flag and optional `annotation` apply after the initializer. If present, `replaces` identifies the previous slot hidden in this same binding list. Release it after evaluating the initializer. Outer slots remain live. |
| `variable` | The resolved `name`, lexical `slot` and `mutable` flag. Slots count from zero and can be reused after a scope ends. |
| `assign` | A writable variable and a value. Returns the stored value with the destination type. |
| `not`, `and`, `or` | Boolean negation, short-circuit conjunction and disjunction. |
| `conditional` | Alternating conditions and branch bodies followed by the fallback. Stop at the first true condition. |
| `match` | One subject child, then an `arms` array in source order. Each arm has a `pattern`, an optional Boolean `guard` (null when absent), the `arrow` span and a `body` expression. |
| `while` | A Boolean condition followed by the body. Test before each iteration. |
| `for` | The Range source followed by the body. Evaluate the source once before introducing the read-only Int `name` at `slot`. The `binding` span locates the name. |

Patterns have a full `span`, token `site`, matched `type` and `kind`.
A `constructor` has a `name` and an `argument` pattern (null for `None`).
A `wildcard` ignores its value. A `binding` records the read-only local
`name`, name span `binding` and frame `slot`. Literal kinds use the expression
encodings, including decimal strings for exact integers. Signed numeric
patterns include the sign in the span. Negative overflow is `"-Infinity"`.

The checker visits every branch. Inferred unions are flat, with duplicates
removed. The JSON type string lists their members in the order Number,
Int, String, Boolean, Unit, Option<String>, Range, then checked results for
conversion, division and stepped ranges, then ConversionError, DivisionByZero
and ZeroStep, separated by ` | `. A variable can
receive a value only if its type admits every possible source type.
A comparison requires a valid comparison for every possible operand pair.

The original source includes comments and whitespace. For `1+` at EOF
the response contains diagnostics and omits the program entirely.

```json
{
  "ok": false,
  "file": "example.hulk",
  "diagnostics": [{
    "phase": "parse",
    "code": "expected_expression",
    "message": "expected expression",
    "span": {
      "start": {"offset": 2, "line": 1, "column": 3},
      "end": {"offset": 2, "line": 1, "column": 3}
    }
  }]
}
```

The compiler reports the first error. Match the stable phase and code
instead of parsing message text.

For a concrete `operand_type` error, the main `span` locates the operator or function in a
call or operator expression. For an incompatible initializer it locates
the binding name, and `actual[0].span` covers the initializer. For a
non-Boolean condition both spans cover the condition expression.
`expected.types` lists the allowed types for each operand and
`expected.same_type` says whether the operands must agree. The `actual`
array gives each operand's `type` and full `span` in source order.
For a mismatched user argument, the diagnostic singles out the first
incompatible argument and its expected parameter type. A result mismatch
locates the body. For
`print(1) / 2`, the expected types are `["Number"]`. The two actual types
are `Unit` at byte range [0, 8) and `Number` at [11, 12).

| Phase | Codes |
| --- | --- |
| `file` | `read_file` for inaccessible or invalid UTF-8 files, located at the start |
| `lex` | `invalid_number`, `invalid_escape`, `unterminated_string`, `unexpected_character` |
| `parse` | `expected_token`, `expected_name`, `expected_expression`, `expected_pattern`, `chained_comparison`, `nesting_limit` |
| `check` | `unknown_function`, `unknown_variable`, `unknown_type`, `arity`, `operand_type`, `read_only`, `invalid_target`, `duplicate_function`, `duplicate_parameter`, `ambiguous_parameter`, `ambiguous_literal`, `ambiguous_result`, `inference_limit`, `unknown_result`, `unknown_constructor`, `pattern_type`, `non_exhaustive_match`, `unreachable_arm` |

## Scope and verification

The Pratt parser accepts top-level named functions followed by one entry
expression with an optional final semicolon. An expression declaration
requires `=>` and a semicolon. A block declaration ends with its closing
brace. The checker collects all declarations before checking the bodies,
including unused ones. Names within the file are unique among functions,
and `print` and `debug` are reserved. Each parameter list has distinct names.

Every call shares the same monomorphic signature. The checker solves
constraints from declarations, annotations, calls and local uses together.
For `function next(x) => x + 1;`, the entry expression determines which
signatures survive.

| Entry | Outcome |
| --- | --- |
| `next(5)` | `ambiguous_parameter`, both Number and Int |
| `next(5.0)` | Number → Number |
| `let n=5,r:Int=next(n) in r` | Int → Int |
| `{next(5.0); let r:Int=next(5) in r}` | `operand_type`, incompatible calls |

A parameter chooses one concrete type. A branch union retains every
alternative supplied by its branches. A worklist forwards each source
and payload projection once per node. Recursive unions start empty and
grow only from grounded sources. The checker traces arguments through
inferred parameters separately from their type choices. In
`function id(x)=>x; function f()=>id(f());`, the only source of `x` is
the result under inference. An expectation on a use of `f` cannot supply
that result. A parameter annotation or an independent call can supply it.

An operator relation within the cycle can establish a unique type.
For `function f()=>f()%f();`, only Number gives the same type for both
operands and the result. Integer remainder returns a checked result.
In `f()+f()` either numeric type fits. Both this sum and a body consisting
only of `f()` need a result annotation. Typing does not prove termination.

Match arms require a useful supplier, guards require Boolean
and only unguarded arms contribute to coverage.

The solver intersects relations on identical variables, removes unsupported
values, then eliminates variables in minimum-degree order with ties by index.
A reverse pass recovers every globally supported choice, including all
members of interchangeable classes. Ambiguity lists the supported types
at the parameter. Once parameters are unique, free digits default jointly
to Number. If those defaults cannot coexist, `ambiguous_literal` requests
an annotation. Contradictions produce a concrete diagnostic when available,
or `operand_type` with declaration and call locations for a conflicting
signature. A rejected solution never reaches execution.

The reference compiler allows 65,536 tokens including EOF, 65,536 variables,
250,000 propagated flow facts and 65,536 tuples per table. The cumulative
budgets are one million table cells and eight million work units across
construction, propagation and elimination. Work includes source visits,
relation checks and projected tuple widths. The bounds apply per compilation.
An incomplete search reports `inference_limit`. Adding annotations can shrink
the domains and the tables they require.

Arguments run once from left to right in the caller. Only after all succeed
does the evaluator install a fresh frame. An extraction can fail at its
own `!` inside any function, preserving earlier effects. The interpreter
uses `stacker` to grow the native stack and reports `stack_limit` beyond
16,384 active expression evaluations, including pending non-tail work.
This resource limit is independent of the static tree height.

Expression height and pattern depth each have a separate limit of 96 nodes.
Use parentheses around
nested comparisons. The call `readLine()` returns the concrete `Option<String>`. Two options compare
equal with `==` if both are EOF or both contain the same string. An empty
line differs from EOF. `!=` negates equality. Only Number, Int and String
support ordering. Extract the line with `!` before printing, debugging or
concatenating it. Extraction uses Rust Option directly and reports
`empty_option` at EOF.

Local, parameter and result annotations support Number, Int, String,
Boolean, Unit, Range, Option<String>, the three concrete Result types
below and their error types. The compiler infers unions. It resolves integer
literal contexts before checking the tree. It reads exact digits from the
source token. All uses of a binding constrain its initializer.
Postfix extraction requires one concrete Option or Result type for its
operand. When a branch fixes that type, every other branch must have the
same type. For example, in `match(b){true=>x;false=>readLine();}!`,
`x` must be `Option<String>` and the extraction yields a String. An Err
stops execution with `failed_result`.

The exact integer operations use arbitrary precision. A range stores three
integers and each traversal keeps its own current value. The evaluator
discards the preceding iteration's result before running the next body.
Both loops return Unit if the body never runs. The supported result types
are `Result<Int, ConversionError>`, `Result<Int, DivisionByZero>` and
`Result<Range, ZeroStep>`. See [Loops](../spec/chapters/03-loops.md)
for the operator, conversion and display rules.

The Rust library shares immutable text in `Value::Text` and `Value::Line`
using `Arc<String>`. Reads share the payload, and reassignment replaces only
the destination slot. Moving an input line or concatenation result into
shared storage retains its existing string buffer.

[Pattern matching](../spec/chapters/05-pattern-matching.md) evaluates
the subject once. Each arm ends with a semicolon. Only a successful
pattern introduces its bindings, which last through the guard and body.
A false guard discards those bindings and preserves other effects. The
first successful arm supplies the value. The expected type reaches every
body. Without one, the result joins all body types.

Only unguarded arms contribute to coverage. The checker requires coverage
of each union member, both constructors of each sum and their payloads,
both Booleans and the single Unit value. Other types require a wildcard
or binding for complete coverage. A fully covered pattern is unreachable
even with a guard. A digit pattern uses Int for an Int subject and
defaults to Number when both numeric types occur in the subject.
Error payloads can be bound and displayed by name. Their individual
error names are outside the four supported constructor patterns.

The [functions chapter](../spec/chapters/04-functions.md) covers the supported
declarations. Documentation lines beginning with `>`, other declarations,
closures, first-class functions, general generics, user-defined sums,
constructor expressions, propagation syntax, other builtins and code generation
are outside this slice. The proposed `@safe` check is future work.

Each nested expression adds a JSON object and a children array. With the
locked `serde_json`, the default recursion guard accepts a chain of height
62 and rejects valid reports at 63 and 96. Choose a reader with sufficient
depth. For these bounded test inputs, `tests/cli.rs` enables the
`unbounded_depth` development feature, calls `disable_recursion_limit()`
on the deserializer and checks `end()` after the document. Keep a depth
guard for untrusted JSON. Height 97 produces a `nesting_limit` diagnostic.

The parser emits only expression tokens as syntax nodes. Closing delimiters,
separators and the end marker never reach the verifier as operators. This
is the verifier's remaining `unreachable!` invariant. Only the verifier
builds the executable tree. The evaluator checks child shapes and reports
`invalid_tree` for inconsistent internal operands.

```bash
cargo clippy --locked --manifest-path reference/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path reference/Cargo.toml
make -C spec book
```

The book command needs Scriptorium on PATH and its Python environment
(set PYTHON if necessary). It runs the checker tests and builds the private
Cargo example adapter. Each case in `spec/examples/*.json`
runs in a fresh process against the corresponding Markdown fence. The
adapter records the return value, type, both program streams and any
failure separately. The build writes `spec/build/expressions.html` and
`spec/build/expressions.pdf`. Use `make -C spec check` to skip rendering.
