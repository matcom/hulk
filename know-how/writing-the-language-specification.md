---
when: outlining, writing, editing or publishing The HULK Programming Language, the guide and reference in spec/
---

# Writing the HULK guide and reference

Use the [chapter workflow](developing-a-hulk-chapter.md) for the order of
decisions, drafts, implementation, execution, review and publication. Start
writing only after agreement on the chapter's core and necessary rules.

## Scope and audience

Write *The HULK Programming Language* in English. Its subtitle is *A Guide
and Reference*. Assume a programmer coming from another language, including
a third-year CS student familiar with Python and JavaScript. Readers should
learn to read and write idiomatic HULK and explain its distinctive choices.
A compiler author consulting one section should be able to predict what a
program does and identify any decisions still open.

Use the original HULK appendix in `pages/appendix-hulk-syntax.qmd` as a
model for economy and the [archived first chapter](https://github.com/matcom/hulk/blob/guide-draft-ad8aea0/spec/chapters/01-a-program-is-an-expression.md) for voice.
Current language decisions take precedence over the original examples.
Keep one book with two ways in.
Develop programs in reading order. Give rules descriptive headings and
link to them from the reference appendices so they also work in isolation.

Use precise English for syntax, types, evaluation and observable memory
behavior. Reserve the formal specification for later work based on the
reference compiler. Leave out grammar productions, inference judgments,
metatheory, proof exercises, worked solutions and implementation algorithms.
Teach proofs programmers can write in HULK when the language supports them.
Keep the compiler construction course separate.

## Follow the canonical outline

Use the [book sources and chapter program list](../spec/README.md) for
the agreed order and the outcome each chapter adds. Name chapters and
sections for the features a reader will look up. Let the program motivate
the progression within each chapter. Section headings are provisional.
Spend space where readers have a new decision to make. Keep early uses
of input, loops, vectors and files independent of the later treatment of
generic types, protocols, effects and ownership.

## Grow the language one decision at a time

1. Start with a useful program or a clearly identified fragment. Assume
   familiarity with programming. Explain what is particular to HULK.
   Change one detail when contrasting plausible readings. Removing
   `print` while retaining its argument isolates output from the result.
2. Introduce a feature when it first appears. Give its full definition once
   the prerequisites are available. Summarize it in the appropriate appendix
   and link to that definition. For example, connect the result of a block
   in a loop to the evaluation appendix. Keep a single authoritative rule.
3. Preserve the meaning of programs in the earlier subset. Choose elementary
   rules that extend to the general case. A reader can use printable values
   before learning protocols. Name the exact question postponed and link to
   its destination. Keep undecided proposals separate from settled rules.
4. Keep advanced guarantees opt-in. State what is inferred, what must be
   proved, what is explicitly checked at runtime and what is only sampled.
   A failed proof cannot silently become a runtime check. A successful test
   gives evidence about the cases exercised.

## Write the rule beside the example

Use direct, semi-formal sentences. Define a term at first use. Use questions
sparingly, when a familiar assumption would change the answer. State
ordinary consequences directly. Use “notice” to point to a specific detail. Avoid sales
language, generic praise, long feature inventories and unexplained analogies.
Keep prose free of semicolons and explanatory colons. Preserve punctuation
in code.

Make three functions of the text easy to distinguish. A rule states the behavior every implementation must provide. An example works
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

Use the least prose that serves both readers. Delete a sentence if a
programmer can still understand, write and predict the program and a
compiler author can still find the intended behavior. Keep the conditions
that decide outcomes. Prefer a shorter rewrite over a second explanation.
Spend space in proportion to the decisions readers face. A compact
table comparing annotations or a pair of similar programs can do more
than a long trace. Use ordinary mathematical notation only when it helps
apply a rule. Distinguish it from writable syntax. Explain inference and
checking by showing which expression supplies an expected type. Teach
the branch requirements before using conditionals to explain Boolean
operators. Leave bottom until the language needs it.

Keep an explanation if it helps a reader write idiomatic HULK, distinguishes
plausible outcomes or resolves a real implementation question. Remove
repeated narrations, arithmetic walkthroughs and quizzes. If a reader
cannot decide an outcome, first look for a missing condition or a misplaced
rule. Adding a second example cannot repair a missing rule.

State the premises of an equivalence before using it. Identify what it
preserves, including typing, values and effects. The conditional form of
`a & b` describes evaluation for Boolean operands. It cannot be used to
admit `false & 42` just because `if (false) 42 else false` is well typed.

Maintain the cumulative precedence table in Appendix A. When adding an
operator, place it relative to every existing level. Show a mixed expression
whose meaning depends on that choice.

## Prepare both editions

Use the ordered Markdown sources in `spec/scriptorium.yaml` for both editions.
Each chapter has one file. Its chapter heading carries the chapter anchor.
Open each part on a separate page before its first chapter. Use the
preface and part openings for orientation. Link chapters in reading order.
Keep the preface clear about which chapters are complete. Preserve existing
anchors, fill in the relevant sections and remove `.outline` from completed
headings. Keep the contents links in reading order.

Use [identified HULK fences and checked transcripts](../spec/README.md#checking-chapter-examples).
Keep the expected behavior independent of the interpreter.
Use `debug(e)` when observing an intermediate value. Keep `print` when
standard output is part of the task. Identify the channel of each trace
and check that adding a diagnostic preserves the expression’s type and value.
Keep `>` documentation lines inside the HULK fence.
Label independent snippets, intentional errors and metavariables. Keep exact
operator spellings, quotes, spaces and escapes copyable. Code ligatures can
corrupt extracted text even when the page looks right.

An interactive HTML example can let readers change a program and compare
outcomes. Include everything needed to understand each case on paper.

## Review and close a chapter

Check that a programmer can adapt a complete example and a compiler author
can find the rule that determines the outcome of an unfamiliar case.
Check that a shorter presentation would preserve the behavior described.
Run `make chapter N=1` from the repository root with the current chapter
number. A plain `make spec` can also publish unfinished outlines.
Check the spelling of operators in extracted PDF text as well as on screen.
Check token colors in the PDF and offline HTML. Extend the shared syntax
rules for new constructs and keep plain output blocks unhighlighted.
When an example changes, verify that the extraction checks still cover it.

Check the rendered pages on a phone and desktop and inspect the PDF. Follow
the links in both directions. Keep a question, its program and the answer
close enough to compare. Verify output and diagnostics against the stated
rules. Distinguish manually derived examples from programs actually run.

End every chapter draft with the [Elephant Goldfish review](reviewing-the-language-specification.md).
Use the shared prompt and one role prompt per reader. Check each reader’s
chapter-level writing verdict against the cited passages separately from
their assessment of teaching, developer experience or language design.
Resolve concerns about the progression of the chapter before closing it.

Return to the [chapter workflow](developing-a-hulk-chapter.md) to close
the guide, reference implementation and conformance cases together.
