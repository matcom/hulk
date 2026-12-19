# Appendices {.unnumbered #appendices}

# A · Notation and judgments {.unnumbered .outline #app-notation-and-judgments}

**Typing.** [LET](#rule-let) uses `Γ ⊢ e : T` for the type of an expression in context Γ. [IF.CHECK](#rule-if-check) uses `Γ ⊢ e ⇐ T` to check against an expected type. The symbol [⊥](#rule-if-infer) denotes the type with no values.

**Evaluation.** In [Section 2.1](#rule-let), `ρ ⊢ e ⇓ v` means that *e* evaluates to *v* in environment ρ. The notation `ρ[x ↦ v]` binds *x* to *v*. The symbol ≡ denotes equivalence.

# B · Surface forms {.unnumbered .outline #app-surface-forms}

**Semicolons.** Separate consecutive expressions in a block with `;`. A single trailing `;` is optional after the [entry expression](#sec-hello-hulk) or the last expression of a [nonempty block](#sec-blocks-and-sequencing). It does not discard the result.

**Bindings.** [Local bindings](#sec-local-bindings) use `let x = a in b` or `let x: T = a in b` with an [annotation](#rule-if-check). [LET.SEQ](#sec-sequential-bindings) expands a comma-separated list into nested bindings.

**Choice.** In a [conditional](#sec-conditions-and-short-circuits), zero or more `elif (c) e` clauses may appear between `if (c) a` and `else b`. The [Boolean operators](#rule-boolean-operators) in decreasing order of precedence are `!`, `&` and `|`.

# C · Predefined environment {.unnumbered .outline #app-predefined-environment}

# D · Type and effect relations {.unnumbered .outline #app-type-and-effect-relations}

# E · Evaluation and memory {.unnumbered .outline #app-evaluation-and-memory}

# F · Guarantees and evidence {.unnumbered .outline #app-guarantees-and-evidence}

# G · Compatibility and open decisions {.unnumbered .outline #app-compatibility-and-open-decisions}

# H · Conformance cases and glossary {.unnumbered .outline #app-conformance-cases-and-glossary}
