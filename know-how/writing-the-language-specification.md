---
when: outlining, writing, editing, reviewing or publishing the HULK language specification in spec/, including examples, notation and interactive activities
---

# Writing the HULK language specification

## Scope and audience

Write in English for a CS student familiar with Python or JavaScript who
has never used HULK. An experienced developer should be able to consult one
rule, and a coding agent should be able to derive test expectations from it.
Use the opening section of Chapter 1 as the model for tone and depth.

Specify what a HULK program means. Cover surface forms, static semantics,
evaluation and observable memory behavior. Leave full grammar productions
for a later pass. Parsing algorithms, storage layouts, collectors, compiler
internals, backends, bootstrapping and command manuals belong elsewhere.
A reader should be able to apply a rule without choosing an implementation.

## Grow the language one decision at a time

1. Start with a small complete program or a clearly identified fragment.
   Give the reader a question whose answer distinguishes two plausible
   interpretations. Change one thing at a time. Removing `print` while
   retaining its argument isolates output from the result.
2. Introduce a feature when it first appears. Give its full definition once
   the prerequisites are available. Summarize it in the appropriate appendix
   and link to that definition. For example, follow the final semicolon from
   §1.1 through §1.2 to §2.3 and Appendix B. Keep a single authoritative rule.
3. Preserve the meaning of programs in the earlier subset. Choose elementary
   rules that extend to the general case. A reader can use printable values
   before learning protocols. Name the exact question postponed and link to
   its destination. Keep undecided proposals out of normative prose.
4. Keep advanced guarantees opt-in. State what is inferred, what must be
   proved, what is explicitly checked at runtime and what is only sampled.
   A failed proof cannot silently become a runtime check. A successful test
   gives evidence about the cases exercised.

## Write the rule beside the example

Use direct, semi-formal sentences. Define a term at first use. Ask a short
question at a genuine choice, let the reader predict, then give the answer
and explain why. Use “notice” to point to a specific detail. Avoid sales
language, generic praise, long feature inventories and unexplained analogies.
Keep prose free of semicolons and explanatory colons. Preserve punctuation
in code and formal notation.

Make three functions of the text easy to distinguish. A normative statement
specifies the behavior every implementation must provide. An example works
out one consequence. A rationale explains the decision without introducing
another requirement. For example, state the operand domain and result of
`@`, derive `1 @ 2` as `"12"`, then explain why addition remains independent
of textual conversion.

For each operation, answer these questions in prose or a compact table.

- How is it written? Include delimiters, scope, grouping and precedence
  where they affect the reading.
- Which inputs are accepted? Cover boundary cases, mixed types and any
  permitted conversions. A positive example alone cannot establish a domain.
- What is the static result type? State the necessary premises, inference
  and effects, including what happens if a type is ambiguous.
- What is evaluated, in what order and how often? Account for skipped
  operands, failure and divergence where relevant.
- What value and observable effects result? Distinguish the return value
  from output, including whitespace and final line breaks. When state is
  involved, explain identity, aliasing, lifetime, ownership and permissions.
- What is invalid? Show the smallest useful counterexample. Distinguish
  rejection before execution from a failure after effects have occurred.

Introduce formal notation only when it clarifies a rule. Explain every
symbol, read the premises and conclusion aloud in prose, and apply them to
the same example. Extend the judgments as new concepts become necessary,
showing how the previous cases still follow. Give rules stable names and
linkable anchors so later chapters can cite them independently of pagination.

Use names such as `LET.SEQ` for rules that later chapters cite. Begin with
`e ⇓ v` for a pure expression that evaluates to a value and `Γ ⊢ e : T` for
a typing judgment in context. A local statement such as `a : Number` can
omit the context when it plays no role. Introduce the environment `ρ`,
store `σ` and trace `τ` as state and effects become relevant. For concurrent
programs, describe the possible transitions and distinguish a single trace
from a guarantee that holds for every execution.

## Prepare both editions

Use the ordered Markdown sources in `spec/scriptorium.yaml` for both editions.
Each chapter has one file. Its first heading carries the chapter anchor.
A part heading precedes the first chapter of that part. Preserve existing
anchors, replace the relevant scope lines and remove `.outline` from completed
headings. Keep the contents links in reading order.

Use fenced `hulk` for source and `text` for output or a plain-text derivation.
Label independent snippets, intentional errors and metavariables. Keep exact
operator spellings, quotes, spaces and escapes copyable. Code ligatures can
corrupt extracted text even when the page looks right.

Make activities work on paper. Put the prediction before the answer, then
number the steps of the derivation or trace. An HTML reader can reveal
steps or compare variants. A PDF reader must have the complete rule and
solution. Keep normative material accessible as text.

## Review and close a chapter

Check that the chapter includes a worked derivation, a boundary case and a
rejected program with its reason. Run `make spec` from the repository root.
Check the spelling of operators in extracted PDF text as well as on screen.
When an example changes, verify that the extraction checks still cover it.


Check the rendered pages on a phone and desktop and inspect the PDF. Follow
the links in both directions. Keep a question, its program and the answer
close enough to compare. Verify output and diagnostics against the stated
rules. Distinguish manually derived examples from programs actually run.

For an Elephant Goldfish review, provide the same edition to independent readers
without the design discussion. Ask a student, a seasoned developer and a
coding agent to predict the behavior of small variations before critiquing
the prose. Separate missing rules from assumptions imported from other
languages and from defects in the published files. Resolve design choices
with the maintainer before changing a promise.

Commit the agreed chapter and push directly to `origin/language-spec`.
Keep the branch open between chapters. Share the HTML and PDF from the same
revision. Keep generated files out of version control.
