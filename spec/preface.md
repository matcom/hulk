# Preface {.unnumbered #preface}

HULK began at the University of Havana as a language for teaching compiler construction. The student who builds a compiler and the programmer who uses it must agree on what each program means.

Consider a program that computes the average grade for a course. Should it count a student who has yet to take the exam? What should it return if no one has taken the exam? Who may read the grades, and who may publish the result?

A type can distinguish a missing grade from a grade of zero. A contract can say when the average is defined. A permission can limit which records the program may read. The instructor decides whom to include. The language should let us state that decision precisely enough to check a program against it.

HULK is a general-purpose language for people and software agents. A single expression is a complete program. Blocks, conditionals and function calls are themselves expressions, so the rules you learn in your first program apply as you combine them.

HULK checks types from the start, even when you write no annotations. You can ask for stronger guarantees as the program grows. A test can exhibit a grade for which a calculation is wrong. A runtime check can reject a particular input. A proof can establish a property for every input that meets its assumptions. An agent asked to prove a property must be able to say when it has only tested it.

One aim of HULK is to let you write a calculation and its proof in the same language. Another is efficient native execution with explicit control over memory, access to resources and the checks performed at runtime.

### Reading this book {#reading-this-book}

This specification develops the language one feature at a time. Each part opens with a problem. The chapters introduce small programs, vary them and state the rules that account for the differences. Try to predict the result before reading the explanation. If two programs return the same value, ask whether someone running them can still tell them apart.

The first three chapters contain the current specification. The remaining chapters outline the design, including effects, ownership, dependent types, proofs and metaprogramming. The appendices collect notation and rules for reference.
