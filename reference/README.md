# Programming HULK · Expressions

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
and 1 on error. Invalid command usage exits 2.

## Compile JSON

`hulk compile FILE.hulk` reads only the UTF-8 source file. It writes one JSON
document to stdout, leaves stderr empty and exits 0 for a verified program
or 1 for a compilation failure. It never evaluates expressions.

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

The runtime walks this same tree. Every node has a full expression `span`,
the principal token's `site` (for example the postfix `!`), a static `type`,
a resolved `kind` and an array of `children` in evaluation order. Ranges
include the start and exclude the end. UTF-8 byte offsets start at zero.
Lines and Unicode scalar columns start at one. LF starts a new line.

| Kind | Meaning |
| --- | --- |
| `number`, `text`, `boolean` | `value` holds a binary64 number, decoded string or Boolean. Literal overflow is encoded as the string `"Infinity"`. |
| `unit`, `group`, `block` | The sole Unit value, one parenthesized expression, or a sequence of zero or more expressions. |
| `negate`, `add`, `subtract`, `multiply`, `divide`, `remainder`, `power` | Number operations. Negation has one child, the others two. |
| `concat`, `concat_space` | Join two printed forms with zero or one space. |
| `equal`, `not_equal`, `less`, `less_equal`, `greater`, `greater_equal` | Two operands of the same comparable type, returning Boolean. |
| `call` | `builtin.name` is `print`, `debug` or `readLine`. The first two take one child. For debug, `builtin.expression` preserves the argument's spelling with comments and whitespace collapsed. |
| `extract` | One `Option<String>` child yields a String or fails at the operator. `expression` is the normalized source of the extraction. |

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

| Phase | Codes |
| --- | --- |
| `file` | `read_file` for inaccessible or invalid UTF-8 files, located at the start |
| `lex` | `invalid_number`, `invalid_escape`, `unterminated_string`, `unexpected_character` |
| `parse` | `expected_token`, `expected_expression`, `chained_comparison`, `nesting_limit` |
| `check` | `unknown_function`, `arity`, `operand_type` |

## Scope and verification

The Pratt parser accepts a single entry expression with an optional final
semicolon. Expression height is limited to 96 nodes. Use parentheses around
nested comparisons. The slice supports Number, String, Boolean, Unit and
the concrete line option. Extract the line before printing or debugging it.
The evaluator uses Rust Option directly. Declarations, general generics,
patterns, other builtins and code generation are outside chapter 1.

```bash
cargo test --locked --manifest-path reference/Cargo.toml
make -C spec book
```

The second command needs Scriptorium on PATH and its Python environment
(set PYTHON if necessary). It runs the checker tests and builds the private
Cargo example adapter. Each case in `spec/examples/01-expressions.json`
runs in a fresh process against the corresponding Markdown fence. The
adapter records the return value, type, both program streams and any
failure separately. The build writes `spec/build/expressions.html` and
`spec/build/expressions.pdf`. Use `make -C spec check` to skip rendering.
