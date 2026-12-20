# Appendices {.unnumbered #appendices}

# A · Quick reference {.unnumbered .outline #app-notation-and-judgments}

| To look up | Start here |
| --- | --- |
| Entry point and program result | [Hello, HULK](#sec-hello-hulk) |
| Names, comments and string escapes | [Reading a program](#sec-reading-a-program) |
| Semicolons and block results | [Blocks and sequencing](#sec-blocks-and-sequencing) |
| Order of writes to each channel | [Blocks](#rule-debug-trace), [operands](#sec-arithmetic-and-comparison) and [calls](#rule-call-eval) |
| Operator grouping | [Precedence table](#app-precedence) |
| Skipped operands | [Short circuits](#rule-short-circuit) |
| Scope and shadowing | [Scope](#rule-let) and [sequential bindings](#sec-sequential-bindings) |
| Which values can `debug` inspect? | [Diagnostic requirements](#rule-debug-type) |
| Expression types | [Inference and checking](#rule-subsumption) |
| Mixed branches | [Union types](#rule-if-infer) and [expected types](#rule-if-check) |
| Permitted argument types | [Checking a call](#rule-call) |
| Argument order and scope | [Evaluating a call](#rule-call-eval) |
| Function signature inference | [Parameters](#rule-parameter-inference) and [results](#rule-function-result) |
| Refactoring a parameter into a local | [Local bindings and inference](#function-extraction) |
| Calls that never return | [Divergence](#rule-divergence) |
| Forward references and cycles | [Recursive groups](#sec-mutually-recursive-definitions) and [inference](#rule-recursive-group) |
| Decisions still open | [Draft coverage](#app-compatibility-and-open-decisions) |

\newpage

# B · Surface forms {.unnumbered .outline #app-surface-forms}

**Documentation.** Before a declaration or the entry expression, start each [Markdown line](#rule-literate-prose) with `>` followed by a space, tab or end of line. Inside an expression `>` remains a comparison.

**Diagnostics.** [`debug(e)`](#rule-debug) evaluates *e* once, reports its syntax and value to standard error and returns that value. See [diagnostic requirements](#rule-debug-type) and [formatting](#app-diagnostic-text).

**Semicolons.** Separate consecutive expressions in a block with `;`. A single trailing `;` is optional after the [entry expression](#sec-hello-hulk) or the last expression of a [nonempty block](#sec-blocks-and-sequencing). It does not discard the result.

**Bindings.** [Local bindings](#sec-local-bindings) use `let x = a in b` or `let x: T = a in b` with an [annotation](#rule-if-check). A [comma-separated list](#sec-sequential-bindings) has the same meaning as nested bindings.

**Choice.** In a [conditional](#sec-conditions-and-short-circuits), zero or more `elif (c) e` clauses may appear between `if (c) a` and `else b`. Each `else` completes the [innermost unfinished conditional](#rule-if-grouping). The final branch extends as far to the right as the enclosing expression permits. Parentheses around a nested conditional are optional.

**Declarations and calls.** The [arrow form](#function-bodies) ends with a semicolon. In the block form the closing brace ends the declaration. [Annotations](#sec-optional-annotations) may be omitted when the signature can be inferred. A [call](#rule-call-eval) such as `f(a, b)` evaluates the arguments once, from left to right, before entering the body.

### Diagnostic text {#app-diagnostic-text}

In [`debug(e)`](#rule-diagnostic-text), render *e* as HULK source before macro expansion. Preserve token spellings, including names, literals and grouping parentheses. Omit leading and trailing whitespace and comments. Replace each intervening run of whitespace and comments by one space. Keep adjacent tokens together. Thus `debug(2*3)` reports `2*3 = 6`.

Append a space, `=` and a space. For numbers, Boolean values and `()`, use the representation of `print`. Enclose strings in double quotes. Escape a double quote as `\"`, a backslash as `\\`, a line break as `\n` and a tab as `\t`. End the diagnostic with a line break.

\newpage

### Operator precedence {#app-precedence}

Higher rows bind more tightly. Operators in a row have the same precedence. The grouping column applies when operators share a precedence level.

| Operators | Operation | Grouping |
| --- | --- | --- |
| `f(…)` | Function call | Parenthesized arguments |
| `^` | Exponentiation | Right |
| `-` (unary) and `!` | Numeric and Boolean negation | Right |
| `* / %` | Multiplication, division, remainder | Left |
| `+ -` | Addition, subtraction | Left |
| `@ @@` | Concatenation | Left |
| `< <= > >=` | Order comparisons | No chaining |
| `== !=` | Equality, inequality | No chaining |
| `&` | Conjunction | Left |
| `\|` | Disjunction | Left |

See [arithmetic and comparison](#sec-arithmetic-and-comparison), [concatenation](#sec-text-and-observable-output) and [Boolean operators](#rule-boolean-operators) for operand types and evaluation. The [short-circuit rules](#rule-short-circuit) specify when an operand is skipped.

# C · Predefined environment {.unnumbered .outline #app-predefined-environment}

| Name | Use |
| --- | --- |
| `Number`, `Boolean`, `String`, `Unit` | [Values and types](#sec-values-and-types) |
| `Object`, `Printable` | [Choosing an annotation](#rule-printable) |
| `print(e)` | [Write a value and a line break and return `()`](#sec-text-and-observable-output) |
| `debug(e)` | [Inspect a value and return it unchanged](#rule-debug) |

\newpage

# D · Type and effect relations {.unnumbered .outline #app-type-and-effect-relations}

# E · Evaluation and memory {.unnumbered .outline #app-evaluation-and-memory}

# F · Guarantees and evidence {.unnumbered .outline #app-guarantees-and-evidence}

# G · Compatibility and open decisions {.unnumbered .outline #app-compatibility-and-open-decisions}

The following decisions remain open in the current draft. Compiler authors should keep them distinct from cases explicitly rejected in the chapters.

| Topic | What remains open |
| --- | --- |
| [Identifiers](#sec-reading-a-program) | Exact Unicode character classes and equivalent spellings |
| [Arithmetic](#sec-arithmetic-and-comparison) | Rounding, division by zero, exceptional values and signed remainder |
| [Numeric output](#sec-text-and-observable-output) | Scientific notation, signed zero and rounding |
| [Equality](#sec-arithmetic-and-comparison) | Comparison across types |
| [Subtyping](#rule-printable) | Whether `Printable` itself is a subtype of `Object` |
| [Parameter inference](#rule-parameter-inference) | Whether `debug(x)` alone supplies a type for an unannotated parameter, as in `function inspect(x) => debug(x);` |

# H · Conformance cases and glossary {.unnumbered .outline #app-conformance-cases-and-glossary}
