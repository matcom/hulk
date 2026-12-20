# Appendices {.unnumbered #appendices}

# A · Syntax {.unnumbered .outline #app-syntax}

[Program entry](#sec-program-results-and-printed-output) ·
[Function declarations](#sec-functions-and-type-inference) ·
[Local bindings](#rule-let) · [Conditionals](#rule-if)

### Operators in Chapter 1 {#rule-precedence}

Higher rows bind more tightly. Parentheses override grouping.

| Operators | Meaning | Grouping |
|---|---|---|
| `f(…)`, `.method(…)`, postfix `!` | Call, method, extraction | Left |
| `*`, `/` | Multiply, divide | Left |
| `+`, `-` | Add, subtract | Left |
| `@`, `@@` | Join directly or with a space | Left |
| `<`, `<=`, `>`, `>=` | Order | No chaining |
| `==`, `!=` | Equality, inequality | No chaining |

# B · Types {.unnumbered .outline #app-types}

[Numbers and Booleans](#sec-numbers-and-operators) ·
[String equality](#rule-reversal) · [Unit](#rule-print) ·
[Optional input](#rule-read-line) · [Inferred signatures](#rule-inference)

# C · Evaluation {.unnumbered .outline #app-evaluation}

[Type errors](#rule-checking) prevent all execution. Evaluate operands
and arguments once, left to right, before applying the operation or
calling the function. An [if](#rule-if) evaluates only the chosen branch.
A [runtime failure](#rule-expect) stops evaluation. Earlier writes remain.

\newpage

# D · Library {.unnumbered .outline #app-library}

[print](#rule-print) writes a value and a newline (LF) to standard output.
[debug](#rule-debug) writes a diagnostic to standard error and returns the
inspected value. A failure during evaluation of its argument prevents that
diagnostic.

[readLine](#rule-read-line) · [expect and postfix !](#rule-expect) ·
[lower and reversed](#rule-reversal)

### Diagnostic text {#app-debug-text}

For `debug(e)`, preserve the spelling of tokens in `e`, including
parentheses. Omit surrounding whitespace and comments. Replace each
intervening run of whitespace and comments with one space. Keep adjacent
tokens together. Append a space, `=`, a space, the value and LF.

Use the printed form for numbers, Booleans and `()`. Enclose strings in
double quotes. Escape double quotes as `\"`, backslashes as `\\`,
line feeds as `\n` and tabs as `\t`.

# E · Guarantees {.unnumbered .outline #app-guarantees}

# F · Draft status {.unnumbered .outline #app-draft-status}

Chapter 1 is an editorial draft. Its examples await execution with the
Rust reference interpreter. Chapters 2–21 are outlines.
