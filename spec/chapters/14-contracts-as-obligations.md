# Correctness by Construction {.part #part-iv}

The instructor proposes a check on the report. Whenever there is at least one recorded grade, the average must lie between the lowest and highest recorded grades.

Try the grades 80 and 90. The answer 85 passes the check. So does 80. A program that always returns the lowest grade would pass this check for every nonempty class. What, then, would a proof of the proposed property tell us?

In this part we will learn to separate the task of stating a property from the task of establishing it. We will ask what a caller must supply, what a function promises in return and how a counterexample can expose an error. For the average, we will need to say which grades count and how the result relates to their sum.

Some obligations can be expressed in a type that depends on a value. For example, a caller might supply a collection together with evidence that its length is positive. We will see how to construct such evidence in HULK and how the rules for checking a program also let us check a proof.

[14 · Contracts as obligations](#chap-contracts-as-obligations){.part-chapter}

[15 · Properties and counterexamples](#chap-properties-and-counterexamples){.part-chapter}

[16 · Types that depend on values](#chap-types-that-depend-on-values){.part-chapter}

[17 · Programs as proofs](#chap-programs-as-proofs){.part-chapter}

\newpage

# Contracts as obligations {#chap-contracts-as-obligations}

## Preconditions {#sec-preconditions .outline}

Caller obligations, path facts and unjustified calls.

## Postconditions {#sec-postconditions .outline}

Results, normal returns, partial correctness and promises available to callers.

## Evidence and explicit checks {#sec-evidence-and-explicit-checks .outline}

Static evidence, explicit runtime checks, failure effects and local facts.

## Stateful contracts {#sec-stateful-contracts .outline}

Snapshots, permitted changes, object invariants, aliases and overriding.

## Loops and termination {#sec-loops-and-termination .outline}

Invariant initialization, preservation, exit conditions and decreasing measures.
