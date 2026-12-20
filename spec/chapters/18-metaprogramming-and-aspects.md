# Advanced Language Features {.part #part-v}

The course now has several groups. Each group submits its grades independently. The instructor wants one report for the entire course, together with a record of how it was produced.

First consider the record. We might want to inspect a calculation in many places without writing the same instructions at every call. We will return to `debug`, introduced in [Chapter 1](#rule-debug), and ask how a macro can inspect the expression we wrote while arranging for it to run exactly once.

Now consider the order in which the groups finish. If one group submits a correction while another is still computing its result, which grades belong in the report? If one task fails, what may the others have written by then?

These questions lead to the last task of the book. Given a complete program, its inputs and its permissions, we want to say which outcomes an implementation of HULK may produce. For a concurrent program, there can be several. How can we tell whether two implementations that produce different reports both conform to the specification?

[18 · Metaprogramming and aspects](#chap-metaprogramming-and-aspects){.part-chapter}

[19 · Concurrent programs](#chap-concurrent-programs){.part-chapter}

[20 · Whole programs and conformance](#chap-whole-programs-and-conformance){.part-chapter}

\newpage

# Metaprogramming and aspects {#chap-metaprogramming-and-aspects}

## Stages and syntax {#sec-stages-and-syntax .outline}

Definition, expansion and application. Syntax, types and values. Inspecting [documentation blocks](#rule-literate-prose) in the source document.

## Hygienic macros {#sec-hygienic-macros .outline}

Block arguments, symbolic references, introduced names and capture. Expanding [`debug`](#rule-debug) while evaluating its argument once.

## Matching syntax {#sec-matching-syntax .outline}

Tree patterns, expansion order, repeated evaluation and recursion.

## Typed decorators {#sec-typed-decorators .outline}

Input and output signatures, configuration, composition, scope and effects.

## Preserving a contract {#sec-preserving-a-contract .outline}

Final obligations, calls to the wrapped function and resource use.
