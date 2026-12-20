# Appendices {.unnumbered #appendices}

# A · Notation and judgments {.unnumbered .outline #app-notation-and-judgments}

**Typing.** In context Γ, `Γ ⊢ e ⇒ S` [infers](#rule-let) *S* for *e* and `Γ ⊢ e ⇐ T` [checks](#rule-if-check) *e* against *T*. [Subsumption](#rule-subsumption) permits the check when `S <: T`, meaning *S* is a subtype of *T*. The symbol ∪ denotes a [union](#rule-if-infer) in the specification.

**Evaluation.** The judgment `ρ ⊢ e ⇓ v, τ` records successful evaluation in environment ρ with value *v* and [output trace](#rule-block-eval) τ. Omitting τ asserts that the trace is empty (ε). The dot in `τ₁ · τ₂` concatenates traces in order. The notation `ρ[x ↦ v]` binds *x* to *v*. The symbol ≡ denotes equivalence under the stated premises.

# B · Surface forms {.unnumbered .outline #app-surface-forms}

**Semicolons.** Separate consecutive expressions in a block with `;`. A single trailing `;` is optional after the [entry expression](#sec-hello-hulk) or the last expression of a [nonempty block](#sec-blocks-and-sequencing). It does not discard the result.

**Bindings.** [Local bindings](#sec-local-bindings) use `let x = a in b` or `let x: T = a in b` with an [annotation](#rule-if-check). [LET.SEQ](#sec-sequential-bindings) expands a comma-separated list into nested bindings.

**Choice.** In a [conditional](#sec-conditions-and-short-circuits), zero or more `elif (c) e` clauses may appear between `if (c) a` and `else b`. Each `else` completes the [innermost unfinished conditional](#rule-if-grouping). The final branch extends as far to the right as the enclosing expression permits. Parentheses around a nested conditional are optional.

\newpage

### Operator precedence {#app-precedence}

Higher rows bind more tightly. Operators in a row have the same precedence. The grouping column applies when operators share a precedence level.

| Operators | Operation | Grouping |
| --- | --- | --- |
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
