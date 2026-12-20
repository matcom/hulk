# Appendices {.unnumbered #appendices}

# A · Notation and judgments {.unnumbered .outline #app-notation-and-judgments}

**Typing.** In context Γ, `Γ ⊢ e ⇒ S` [infers](#rule-let) *S* for *e* and `Γ ⊢ e ⇐ T` [checks](#rule-if-check) *e* against *T*. [Subsumption](#rule-subsumption) permits the check when `S <: T`, meaning *S* is a subtype of *T*. The symbol ∪ denotes a [union](#rule-if-infer) in the specification.

**Evaluation.** The judgment `ρ ⊢ e ⇓ v, τ` records successful evaluation in environment ρ with value *v* and [trace](#rule-debug-trace) τ. Write `"s"` for standard output and `D("s")` for standard error. Omitting τ asserts that both channels are silent (ε). The dot in `τ₁ · τ₂` concatenates traces in order. The notation `ρ[x ↦ v]` binds *x* to *v*. The symbol ≡ denotes equivalence under the stated premises.

**Functions.** The [signature](#sec-declaring-a-function) `f : (A, B) → R` gives the ordered parameter types and the result type. [CALL](#rule-call) checks each argument against its parameter type.

**Divergence.** The judgment [`ρ ⊢ e ⇑ τ`](#rule-divergence) records a divergent evaluation. Its trace can be finite or infinite.

# B · Surface forms {.unnumbered .outline #app-surface-forms}

**Documentation.** Before a declaration or the entry expression, start each [Markdown line](#rule-literate-prose) with `>` followed by whitespace or the end of the line. Inside an expression `>` remains a comparison.

**Diagnostics.** [`debug(e)`](#rule-debug) evaluates *e* once, reports its syntax and value to standard error and returns that value. See [DEBUG](#rule-debug-type) and [DEBUG.EVAL](#rule-debug-trace).

**Semicolons.** Separate consecutive expressions in a block with `;`. A single trailing `;` is optional after the [entry expression](#sec-hello-hulk) or the last expression of a [nonempty block](#sec-blocks-and-sequencing). It does not discard the result.

**Bindings.** [Local bindings](#sec-local-bindings) use `let x = a in b` or `let x: T = a in b` with an [annotation](#rule-if-check). [LET.SEQ](#sec-sequential-bindings) expands a comma-separated list into nested bindings.

**Choice.** In a [conditional](#sec-conditions-and-short-circuits), zero or more `elif (c) e` clauses may appear between `if (c) a` and `else b`. Each `else` completes the [innermost unfinished conditional](#rule-if-grouping). The final branch extends as far to the right as the enclosing expression permits. Parentheses around a nested conditional are optional.

\newpage

**Declarations and calls.** The [arrow form](#function-bodies) ends with a semicolon. In the block form the closing brace ends the declaration. [Annotations](#sec-optional-annotations) may be omitted when the signature can be inferred. A call such as `f(a, b)` evaluates the arguments once, from left to right, before entering the body.

### Diagnostic text {#app-diagnostic-text}

In [`debug(e)`](#rule-diagnostic-text), render *e* as HULK source before macro expansion. Preserve token spellings, including names, literals and grouping parentheses. Omit leading and trailing whitespace and comments. Replace each intervening run of whitespace and comments by one space. Keep adjacent tokens together. Thus `debug(2*3)` reports `2*3 = 6`.

Append a space, `=` and a space. For numbers, Boolean values and `()`, use the representation of `print`. Enclose strings in double quotes. Escape a double quote as `\"`, a backslash as `\\`, a line break as `\n` and a tab as `\t`. End the diagnostic with a line break.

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

# D · Type and effect relations {.unnumbered .outline #app-type-and-effect-relations}

# E · Evaluation and memory {.unnumbered .outline #app-evaluation-and-memory}

# F · Guarantees and evidence {.unnumbered .outline #app-guarantees-and-evidence}

# G · Compatibility and open decisions {.unnumbered .outline #app-compatibility-and-open-decisions}

# H · Conformance cases and glossary {.unnumbered .outline #app-conformance-cases-and-glossary}
