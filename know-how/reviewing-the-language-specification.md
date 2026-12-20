---
when: finishing any HULK specification chapter draft or reviewing the written language as a whole with the three Elephant Goldfish roles
---

# Reviewing the HULK language specification

End every chapter draft with three independent Elephant Goldfish reviews.
The author knows the design history. Each reviewer starts fresh and must
recover the rules from the book. Keep the three verdicts distinct.

## Prepare one edition

Follow the [writing guide](writing-the-language-specification.md) to render
and inspect both editions. Identify the exact revision or draft, chapter
and page range. Give all three readers the same PDF and HTML, with the
preceding chapters and relevant appendix entries. A general review covers
all written sections together. Treat outline entries as plans.

Use one fresh, read-only reviewer per role. Send each the common brief and
only their own role. Withhold the design discussion, implementation, change
list, intended answers, previous findings and other readers' reports. Collect
the independent answers before discussing them.

## Common brief

Read in order. Use the published text as evidence of what HULK promises.
Before critiquing it, write two small variations of your own. Combine the
new material with an earlier rule where possible. Predict acceptance, type,
value and observable effects. For a rejection, identify the violated rule
and when it applies. If two readings are possible, show where they diverge.

Answer the question for your role. Identify a strength worth preserving.
Rank the concerns that matter, citing a section or page, a small example,
the consequence for the reader or program, and a remedy with its trade-off.
Distinguish a missing rule, contradiction, design trade-off, presentation
defect and assumption imported from another language. Finish with your
verdict and highest-priority recommendation. A clean review is valid.

## Three roles

1. **Teacher.** Can a third-year CS student familiar with Python and
   JavaScript, new to HULK and formal semantics, follow the chapter and
   solve a fresh problem? Trace which examples, terms and symbols each
   explanation relies on. Identify the first point where the instructor
   would have to supply a missing step. Suggest the smallest useful change
   to pacing, order or example.
2. **Developer.** Is the language useful and comfortable for the work
   expressible so far? Write a small realistic program and refactor it.
   Assess how easily a developer can read, compose, change and debug it.
   Show where a reasonable change alters acceptance or observable behavior.
   Distinguish unfamiliar syntax from lasting friction.
3. **Programming language expert.** Is the design coherent, modern,
   expressive and extensible? Test interacting rules with a derivation or
   counterexample. Evaluate what the abstractions make possible, their
   costs and which commitments constrain future features. Distinguish an
   incomplete account from a demonstrated violation of a stated guarantee.

## Close the review

Check each prediction and citation against the reviewed edition. Distinguish
errors in the source from rendering defects. Report the three verdicts,
shared findings and disagreements. Prioritize by consequence, even if only
one reader found the problem. Keep proposed changes separate from agreed
language rules. Take unresolved design decisions to the maintainer one at
a time, starting with the most consequential.

Record the reviewed revision, the examples that revealed problems and the
disposition of each finding. Recheck those examples in both editions after
an edit. Return to the [chapter closing procedure](writing-the-language-specification.md#review-and-close-a-chapter).
