# Preface {.unnumbered}

HULK was designed for the Introduction to Compilers course at the University of Havana. Its name stands for *Havana University Language for Kompilers*. The challenge was to design a language small enough for students to implement a useful subset in a single course, yet rich enough to make each stage of building a compiler interesting.

A single arithmetic expression is a complete HULK program. A student who can recognize the numbers and operators, determine how they group and evaluate the result already has a working implementation of a small part of the language.

Each new feature changes what the compiler needs to know. With local variables, two occurrences of the same name on the same line can refer to different values. The compiler has to determine which declaration each occurrence belongs to. With functions, the declaration it needs may occur much later in the file.

The most interesting problems arise when features interact. A compiler can often infer what a function returns by examining its body. If two functions call each other, each may depend on the result of the other. The compiler now has to reason about both definitions together. Even a program a few lines long can expose the limits of an algorithm that worked for every program in the previous chapter.

This is why HULK grows in stages. A course can concentrate on parsing and evaluation, or go on to explore type inference and code generation. At every stage, students have a language in which they can write and run complete programs.

## What the specification leaves open

The specification is intentionally ambiguous in some details. A student implementing HULK has to recognize when several interpretations are possible, decide which one to adopt and explain the consequences of that choice.

For instance, a program that refers to an undeclared name must be rejected before it runs. The specification leaves open how much more the compiler should say about the program. Reporting the first error is simple. Finding a second, independent error can save the programmer another round of editing.

The difficulty lies in deciding whether two reported errors are independent. A misspelling in a declaration can leave a name undefined in a dozen places. Reporting every occurrence may obscure the one correction that would fix them all. Suppressing every subsequent error may hide an unrelated mistake in another function.

A useful way to make the decision precise is to write a small program for which the alternatives produce different diagnostics. The student can then justify the chosen behavior and turn the program into a test. Where the specification leaves a choice open, the reference compiler illustrates one possible answer.

Other choices have consequences that a program can observe. If two arguments to a function each read a line of input, the order in which the compiler arranges those reads determines which value each parameter receives. HULK specifies that order. A compiler that reverses the two lines changes the meaning of the program.

## Design principles

A teacher may round a class average to one decimal place. The number of students must be exact. An empty class has no average, and reporting zero would confuse the absence of a result with a particular grade. Six principles guide the design. The provisional chapters also show where the language still falls short.

### Safety by default

Once HULK accepts a program, an error may halt it only where the programmer has explicitly allowed that outcome. This guarantee covers the rules of the language. It does not promise that every program finishes or that a machine has unlimited resources.

### Failure is visible

When a request can fail, the caller must be able to tell failure from success. The caller must also be able to handle the failure or pass it on without stopping the program. An unsuccessful request must never silently supply a plausible answer. Range construction in Chapter 3 currently stops execution on invalid arguments. A caller can check the arguments beforehand but cannot recover from that failure.

### Precision is a choice

The rules of a calculation must say where rounding can occur. Once a programmer chooses exact arithmetic, every step must preserve that exactness until the programmer explicitly permits approximation. In particular, a larger input cannot silently turn an exact calculation into an approximate one.

### Guarantees compose

A programmer can rely on a guarantee wherever its stated conditions hold. Combining two parts of a program must preserve the guarantees each part makes. If their requirements conflict, HULK must expose the conflict before execution. It cannot silently weaken either guarantee to make the parts fit.

### Guarantees hold when promised

When a programmer requires a guarantee in advance, HULK must establish it before the program runs or reject the program and identify the unmet requirement. Deferring the decision until the program runs requires the programmer’s explicit consent. Giving HULK more time to establish a guarantee may allow it to accept more programs. It must never change the meaning of a program already accepted.

### Extensions have the same meaning on every target

Every language extension has a single meaning across implementations. Given the same input, an interpreted program and its compiled versions must produce the same result or fail at the same point. They must read input and write output in the same order, including any output produced before a failure.

## How to read this book

The numbered chapters are provisional. Appendices A and B define the language through HULK Core, the Prelude and the translation of extensions to Core. Appendix C specifies phase inspection for the reference compiler.

Appendix D defines the numeric rules used throughout the chapters and by the reference interpreter. The separate compiler for inspecting phases currently supports Chapters 1 and 2 with binary64 arithmetic. It cannot yet reproduce the exact counter or run the loops in Chapter 3.

*Programming HULK* describes the language from the point of view of someone writing programs in it. Each chapter builds on the preceding ones. The calculation of a class average introduces expressions and later illustrates how a name can stand for a result. Euclid’s algorithm first appears as a loop, then as a function and finally as a recursive definition.

The table of contents also supports reading by topic. The section on fractional steps in Chapter 3, for instance, uses the rounding rule from Chapter 1. The HTML edition links these sections directly.

The examples distinguish the value of a program from the text it prints. A program can calculate a result without displaying it. When a program fails, the explanation distinguishes an error detected before execution from one encountered after the program has already done some work.

Each build tests the numbered examples against the reference compiler. The appendices illustrate the rules with derivations, execution traces and phase results.
