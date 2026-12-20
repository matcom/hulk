# Preface {.unnumbered #preface}

HULK began at the University of Havana as a language for teaching compiler construction. Building a compiler poses a practical question for every feature of a language. If two people write compilers independently, will they agree on what a program does?

Consider a program that computes the average grade for a course. Should it count a student who has yet to take the exam? What should it return if no one has taken the exam? Who may read the grades, and who may publish the result?

A type can distinguish a missing grade from a grade of zero. A contract can say when the average is defined. A permission can limit which records the program may read. The instructor decides whom to include. The language should let us state that decision precisely enough to check a program against it.

HULK is a general-purpose language for people and software agents. A single expression is a complete program. Blocks, conditionals and function calls are themselves expressions, so the rules you learn in your first program apply as you combine them.

HULK checks types from the start, even when you write no annotations. You can ask for stronger guarantees as the program grows. A test can exhibit a grade for which a calculation is wrong. A runtime check can reject a particular input. A proof can establish a property for every input that meets its assumptions. An agent asked to prove a property must be able to say when it has only tested it.

One aim of HULK is to let you write a calculation and its proof in the same language. Another is efficient native execution with explicit control over memory, access to resources and the checks performed at runtime.

### Reading this book {#reading-this-book}

This book assumes you already program in another language. The chapters introduce HULK through complete programs, starting with a single expression. By the end of the first three chapters you can write a program with several functions, decide where to annotate a type and inspect an intermediate value without changing the result.

If you are implementing a compiler, start with the [quick reference](#appendices). It links each construct to the rules and examples that determine which programs are valid and what an execution can do. The [open decisions](#app-compatibility-and-open-decisions) identify cases where the draft leaves room for more than one answer.

Chapters 1 through 3 are written. The remaining chapters outline the proposed language, including ownership, dependent types, proofs and metaprogramming. A separate formal specification will follow the reference compiler.
