---
when: finishing any HULK guide and reference chapter draft or reviewing the written language as a whole with the three Elephant Goldfish roles
---

# Reviewing the HULK guide and reference

End every chapter draft with three independent Elephant Goldfish reviews.
The author knows the design history. Each reviewer starts fresh and must
recover the rules from the book. Keep the three verdicts distinct.

## Prepare one edition

Start the independent readings after the [chapter workflow](developing-a-hulk-chapter.md)
has verified the implementation and cumulative examples. Keep the reference
code, case files and execution logs out of the review prompts.

Follow the [writing guide](writing-the-language-specification.md) to render
and inspect both editions. Identify the exact revision or draft, chapter
and page range. Give all three readers the same PDF and HTML, with the
preceding chapters and relevant appendix entries. A general review covers
all written sections together. Treat outline entries as plans.

Use one fresh, read-only reviewer per role. Build each prompt from the
edition line, the common brief and exactly one role block below. Substitute
the bracketed fields. Send the blocks verbatim. Give each reader enough
space for both verdicts. Do not compress the brief into a request to check
correctness or impose a shared short word limit.

Withhold the design discussion, implementation, change list, intended
answers, previous findings and other readers’ reports. Do not suggest a
defect to look for or tell reviewers how a chapter was received. Collect
the independent answers before discussing them.

## Edition line

```text
Review [chapter or written scope] of The HULK Programming Language, A Guide and Reference at [revision or draft ID]. Read [PDF path and pages] and consult [HTML path] for the same edition. Include [preceding chapters and relevant appendices].
```

## Common brief

```text
Work independently and read in order. Use the rendered book as your only
evidence of HULK semantics. Treat outlines as plans. Do not edit files,
execute HULK, consult the implementation or seek other reviews.

Before criticism, devise two small variations that combine the new material
with earlier rules where possible. Predict acceptance, type, value and
observable effects. For a rejection, give the violated rule and when it
applies. If the text permits different answers, pinpoint the ambiguity.

Give a writing verdict and a separate verdict for your assigned role.
Judge the book as a guide for programmers new to HULK and a reference
for compiler authors. A formal specification and compiler course will
follow separately. Do not require judgments, mathematical proofs of the
rules, exercises, a grammar or implementation techniques.

Writing and exposition
For each written chapter, assess the voice and the progression across
sections. Compare two specific passages with similar work elsewhere in
the book, using §1.1 for voice when available. Identify what the reader
can now write or recognize as distinctive HULK. Trace a transition from
one program to the next. Does each step earn its space for someone who
already programs? Check for both unnecessary lessons and missing steps.
Aim for the least prose sufficient for both readers. Test a cut or
shorter rewrite in each written chapter. Say precisely which behavior or useful
insight would be lost, if any. Preserve the strongest passage. Recommend
keeping, revising locally or restructuring, and explain why.

Role assessment
Try to find an answer starting at a heading or appendix, without relying
on having just read the preceding pages. Cite the path and say whether
the answer holds in isolation. Rank substantive findings by consequence,
with a page or section, example, impact and smallest adequate remedy.
Separate writing problems, missing rules, open decisions, contradictions,
design costs, publishing defects and assumptions imported from elsewhere.
A clean verdict is valid. Do not pad the review with extra lessons.
```

## Teacher

```text
Read as a third-year CS student familiar with Python and JavaScript.
Apply Steven Pinker’s classic style and curse of knowledge criteria.
Quote a sentence about the hardest unfamiliar HULK choice. Can the reader
see who does what under which conditions in the code? Identify any step
you supplied as an expert. Try a more direct sentence while preserving
every condition, or justify keeping the original.

Apply Patrick Henry Winston’s promise, story and delivery criteria.
What practical ability does the opening demonstrate or promise? Follow
a program through a change that exposes a HULK decision. Can you recover
the progression from the headings and opening sentences? Test delivery
by adapting an example to a different task yourself. Explain what the
reader can transfer, where the book assumes too much and where it
reteaches familiar programming. Judge whether the reader can write
idiomatic HULK independently and explain its distinctive features.
```

## Developer

```text
Write and refactor a small realistic program using only the features
introduced. Can a developer discover the idiom, predict the effects
and debug a mistake? Try looking up a subtle case after the refactor.
Judge usefulness, comfort and predictability. Separate friction caused
by the language from poor discoverability, explanation and taste.
```

## Programming language expert

```text
Read as a language designer implementing a compiler from this guide.
Test an interaction between two features with a small program. Could
two implementers reasonably disagree on acceptance, inferred type,
result, effects or observable memory behavior? Identify the sentence
that settles it or the smallest missing condition. Respect explicitly
deferred decisions. Assess coherence, expressiveness and extensibility.
Explain one design trade-off and distinguish the book’s stated reason
from your own interpretation. Prefer a precise English rule or minimal
counterexample when a clarification is needed.
```

## Close the review

Check both predictions and each citation against the rendered edition.
Only after the independent readings, compare predictions to agreed outcomes
and the reference implementation. Add tests for uncovered distinctions.
A disagreement calls for diagnosis before changing any expectation.
Require a passage comparison, a concrete test of shortening and an
independent lookup. Check the teacher’s proposed rewrite for lost
conditions and verify the link between the promise and a new program.
Ask for missing evidence without disclosing other readers’ reports.

Report the writing verdicts separately from the teacher, developer and
language-design verdicts. Preserve disagreements. A favorable technical
assessment cannot settle an editorial concern. Even when all three readers
recommend local edits, check whether their findings share a cause across
sections. Explain whether a local edit would address that cause.
Prioritize by consequence, even when only one reader found a problem.

Keep proposed changes separate from agreed language rules. Take unresolved
design decisions to the maintainer one at a time, starting with the most
consequential. Record the revision, examples and disposition of findings.
Recheck affected passages and examples in both editions after editing.
Repeat the chapter check and follow the [closing procedure](developing-a-hulk-chapter.md#6-close-one-consistent-revision).
