---
when: discussing, drafting, implementing, testing or closing a chapter of the HULK guide and reference
---

# Developing a HULK chapter

Work on `language-spec`. One chapter advances the guide, the Rust reference
implementation and a cumulative set of independently specified examples.
Keep the [canonical chapter order and program goals](../spec/README.md).
The separate compiler construction course has its own teaching sequence.

## 1. Agree on the language first

Start with the practical ability this chapter adds. Name the smallest
complete program that needs it and a change to the input or program that
distinguishes two plausible behaviors. Check earlier decisions and the
[archived draft](https://github.com/matcom/hulk/tree/guide-draft-ad8aea0/spec).
An old example is evidence of prior intent. Confirm any conflict with the
current design.

Discuss the chapter's core with the maintainer. Bring one open question
at a time, most consequential first. Show the competing predictions,
recommend a choice and explain its cost. Cover syntax, static semantics,
evaluation order, results, observable effects and failure where relevant.
Keep decisions that belong to later chapters out of the first use.

Wait for agreement on the decisions needed by the program before drafting.
Record the decisions and representative expected outcomes independently
of the implementation. If implementation or review reveals a new language
choice, reopen that question. Never let a Rust default or observed output
silently decide HULK behavior.

## 2. Draft the chapter and its cases

Follow [Writing the guide](writing-the-language-specification.md). Write
the reader's examples once in the chapter. Give every complete program a
stable ID, including programs rejected before execution and those that
fail at runtime. Use a labeled fragment for an incomplete illustration.
Write the expected results before implementing the feature. Include an
ordinary case, relevant boundaries and an example that would catch a
plausible wrong implementation. State which inputs and files are assumed.

Use the [example check contract](../spec/README.md#checking-chapter-examples).
Start with a failing check for a new behavior. Establish that the failure
is about the feature, or explicitly identify missing infrastructure on
the first chapter. Never generate the expected result from a run.

## 3. Implement the agreed behavior in Rust

Keep the reference crate in `reference/`. Parse the program, resolve names,
check it statically, then evaluate the checked tree directly. Reject an
invalid program before any program effects. Distinguish an evaluation
failure after writes from static rejection. Model HULK's bindings, numeric
operations and ownership rules explicitly where Rust would differ.

Implement only the slice the chapter needs. Avoid transpilation, bytecode,
an optimizing IR, native code generation and a custom collector during
this phase. Keep the frontend separable from evaluation. The course's
`make tangle` regenerates `src/hulk` and `src/banner`. Never store the
reference implementation there or use that target to build the guide.

Write focused Rust tests for new rules and interactions with the existing
language. Correct the implementation when it disagrees with settled behavior.
Revise an incorrect expectation only after identifying the agreed rule
that contradicts it. Keep the reason in the change history.

## 4. Execute the book and inspect both editions

Run `make chapter N=1` for Chapter 1, substituting the current chapter number.
The command requires runnable examples in that chapter, runs the reference
tests and checks the cumulative corpus through Scriptorium before publication.
A successful outline build with zero cases cannot close a chapter.

Check the HTML and PDF readers will receive. Verify the input, displayed
transcript, result, diagnostics and failure classification against the
program at the relevant heading. Verify links, numbering and highlighting.
Keep expectations for static rejection, runtime failure and successful
execution distinct. A process crash or timeout is a broken check. Do not
take a timeout as proof of nontermination. Before teaching effects the
current checker cannot observe, extend its fixtures and checks for them.

## 5. Review and reconcile

Run the [three independent Elephant Goldfish reviews](reviewing-the-language-specification.md)
on the same rendered revision. Each reader predicts from the book alone.
After their reviews, compare the predictions with the agreed rules and
exercise new discriminating cases. Resolve findings about the writing,
developer experience and language design. Discuss any new language
decisions before changing the semantics.

Repeat execution and publication after changes. Recheck affected reviews
when the behavior or teaching sequence changes. Keep the review record
with the revision and the disposition of findings.

## 6. Close one consistent revision

A chapter is done only after agreement, writing, implementation, cumulative
execution, inspection and review. A green build covers the mechanical checks.
The author still checks the reader's understanding and resolves disagreements.
Commit the chapter, relevant reference code, tests and expected results
together. Push directly to `origin/language-spec` and share the HTML and
PDF built from that revision. Keep generated editions out of Git.
