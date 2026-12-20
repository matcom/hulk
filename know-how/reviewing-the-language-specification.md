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
Review [chapter or written scope] of The HULK Language Specification at [revision or draft ID]. Read [PDF path and pages] and consult [HTML path] for the same edition. Include [preceding chapters and relevant appendices].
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

Now give two independent judgments. Correct predictions establish what you
could reconstruct. Evaluate separately how well the author taught it.

Writing and exposition
Read as a third-year CS student who knows Python and JavaScript but is new
to HULK and formal semantics. Use brief, concrete evidence for each test.
Do not assume the chapter succeeds or fails.

1. Opening. What problem can this reader see before the author gives a
   solution? Test the first question and the least useful later question,
   if present. First give the answer a student with this background would
   expect. For any competing prediction, point to a prior rule, familiar
   language behavior or wording that would lead this student to it. Check
   it against the entire example. If the answer is already obvious, what
   does asking the question add? What would cutting it lose?

2. Continuity. Trace the examples across the whole chapter. Identify which
   ones develop an earlier program and which ask the reader to start over.
   Compare the strongest and weakest transitions. What stays fixed, what
   changes and can the reader isolate the cause? Cite the actual bridge
   between sections or say which connection you supplied yourself.

3. Depth. Compare space spent on familiar material with the hardest new
   step. Reconstruct that step and identify reasoning left to the reader.
   For a consequential rule, distinguish the behavior specified, the
   reason the book gives for it and any rationale you supplied yourself.

4. Voice. Compare consecutive paragraphs with a passage doing similar work
   earlier in the book. Use §1.1 for voice and a Chapter 2 worked example
   for depth when available. For Chapter 1 compare passages within it.
   Cite the passages, quote short phrases and explain what the difference
   in precision, repetition or rhythm does to the reader. Include the
   passage most in need of editing, if any.

Give a chapter-level writing verdict. Judge the exposition stronger,
comparable or weaker than the reference passages. Choose keep, revise
specific passages or restructure. Name what to preserve. Suppose the
strongest local fix were made. Would the remaining sequence teach the
topic well? Support your answer across sections and, if necessary,
suggest a better sequence of examples.

Role assessment
Answer your assigned question with a separate verdict. Reuse evidence
from the predictions and writing assessment where helpful. Rank material
findings by consequence. For each, cite the section or page, show the
example, explain the impact and propose a remedy with its trade-off.
Distinguish a missing explanation, missing rule, contradiction, design
trade-off, publishing defect and imported assumption. A clean verdict in
either assessment is valid when supported by evidence.
```

## Teacher

The brief adapts Steven Pinker’s *Why Academics Stink at Writing* and
Patrick Henry Winston’s *Make It Clear* to a language specification.
The reviewer can apply both from the brief alone.

```text
Use both authors’ criteria in your writing verdict. Name each criterion
you apply and cite the words, program or passage behind your judgment.
Use these tests to deepen the common review without repeating it.

Pinker on classic style and the curse of knowledge
Read the paragraph that teaches the hardest new step. What does the
writer help an intelligent newcomer see for themselves? Match the key
terms and symbols to a particular part of the program or trace. Spell
out any inference you made automatically and locate where the student
learned to make it. If that step is missing, show exactly where.

Quote a sentence from that passage. Can the reader tell who does what
and under which conditions? Look for an action buried in an abstract
noun, commentary about the text or a hedge that obscures the rule.
Try a shorter or more concrete version. Preserve every condition and
distinguish what HULK requires, permits and leaves open. Explain what
the student can now see, or why the original sentence works better.

Winston on promise, story and delivery
State the opening promise as something a student will be able to do.
Point to the words or demonstration that make it visible. If you had to
invent the promise after reading the chapter, say so. Follow one problem
through the examples. Where does a new difficulty give the reader a
reason to learn the next rule? Test a near miss by changing one detail.
Does the contrast reveal which detail matters?

Skim just the headings and opening sentences of successive paragraphs.
Can you recover the argument? Check one transition for a vague reference
or a change of name that could make one concept look like two. Show the
effect on the reader. Quote the opening question or promise and the
closest echo in the ending, if any. Which skill does the exercise ask
students to demonstrate? Which major skill taught along the way could
they skip and still solve it? Support both answers from the exercise.

Teaching verdict
Can the intended student transfer the lesson to a fresh problem without
an instructor? Identify what students already know, what they must learn
here and what the exercise actually tests. Try changing the structure of
a worked example as well as its inputs. Show where a learner can justify
the next step from the text, or where the instructor must intervene.
Evaluate the order and pacing of the whole lesson. If it needs work,
explain whether a local clarification would suffice.
```

## Developer

```text
Is HULK useful, comfortable and predictable for the work expressible so
far? Write a small realistic program and refactor it. Assess reading,
composition, editing and debugging. Could you follow your task through
the chapter as the examples changed? Identify which decisions the prose
helps you make and which you inferred from experience. Separate friction
in the language from friction in its explanation and from personal taste.
```

## Programming language expert

```text
Is the design coherent, modern, expressive and extensible? Test interacting
rules with a derivation or counterexample. Pick a consequential design
choice. What problem motivates it, what alternative does it exclude, and
what costs follow? Distinguish the rationale actually in the text from
one you can supply as an expert. Check whether each formal step needed
for your derivation has been introduced and justified. Separate incomplete
formalization from a demonstrated violation of a stated guarantee.
```

## Close the review

Check each prediction and citation against the reviewed edition. A report
that only predicts programs, lists local issues or pronounces the chapter
understandable leaves the writing review unfinished. Check for an opening
test, a comparison of transitions, an account of the hardest step and a
passage-level comparison with the earlier text. Ask for missing evidence
without revealing the other verdicts or the author's diagnosis.

For the teacher, check the original sentence against the proposed edit
for any change in meaning. Require a judgment on what a novice can see
in the hardest passage and evidence linking the opening, the progression
of examples and the ending. Naming Pinker and Winston alone is insufficient.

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
Return to the [chapter closing procedure](writing-the-language-specification.md#review-and-close-a-chapter).
