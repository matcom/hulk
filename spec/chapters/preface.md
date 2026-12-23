# Preface {.unnumbered}

HULK was designed for the Introduction to Compilers course at the University of Havana. Its name stands for *Havana University Language for Kompilers*. The challenge was to design a language small enough for students to implement a useful subset in a single course, yet rich enough to make each stage of building a compiler interesting.

A course can begin with a small language in which students can already write and run complete programs. Each stage adds rules that interact with the ones already in place. A program just a few lines long can expose the limits of an algorithm that worked for every program in the previous chapter.

The course can concentrate on parsing and evaluation, or go on to explore type inference and code generation. At every stage, the behavior of a complete program gives students a way to test their decisions.

## What the specification leaves open

The specification is intentionally ambiguous in some details. A student implementing HULK has to recognize when several interpretations are possible, decide which one to adopt and explain the consequences of that choice.

For instance, when a compiler must reject a program before it runs, the specification can leave open how many errors to report. Reporting the first error is simple. Finding a second, independent error can save the programmer another round of editing.

The difficulty lies in deciding whether two reported errors are independent. A single misspelling can cause a dozen errors. Reporting every consequence may obscure the one correction that would fix them all. Suppressing every subsequent error may hide an unrelated mistake elsewhere.

A useful way to make the decision precise is to write a small program for which the alternatives produce different diagnostics. The student can then justify the chosen behavior and turn the program into a test. Where the specification leaves a choice open, the reference compiler illustrates one possible answer.

Other choices have consequences that a program can observe. A program that reads a given name followed by a family name depends on the order of those reads. A compiler that reverses them changes the meaning of the program.

## Design principles

A teacher may round a class average to one decimal place. The number of students must be exact. An empty class has no average, and reporting zero would confuse the absence of a result with a particular grade. Five principles guide how HULK preserves these distinctions.

### Safety by default

Once HULK accepts a program, an error may halt it only where the programmer has explicitly allowed that outcome. This guarantee covers the rules of the language. It does not promise that every program finishes or that a machine has unlimited resources.

### Failure is visible

When a request can fail, the caller must be able to tell failure from success. The caller must also be able to handle the failure or pass it on without stopping the program. An unsuccessful request must never silently supply a plausible answer.

### Precision is a choice

The rules of a calculation must say where rounding can occur. Once a programmer chooses exact arithmetic, every step must preserve that exactness until the programmer explicitly permits approximation. In particular, a larger input cannot silently turn an exact calculation into an approximate one.

### Guarantees compose

A programmer can rely on a guarantee wherever its stated conditions hold. Combining two parts of a program must preserve the guarantees each part makes. If their requirements conflict, HULK must expose the conflict before execution. It cannot silently weaken either guarantee to make the parts fit.

### Guarantees hold when promised

When a programmer requires a guarantee in advance, HULK must establish it before the program runs or reject the program and identify the unmet requirement. Deferring the decision until the program runs requires the programmer’s explicit consent. Giving HULK more time to establish a guarantee may allow it to accept more programs. It must never change the meaning of a program already accepted.

## How to read this book

*Programming HULK* describes the language from the point of view of someone writing programs in it. Each chapter builds on the preceding ones. The calculation of a class average and Euclid’s algorithm recur throughout the book. Each version illustrates a different rule.

The table of contents also supports reading by topic. The section on parameter inference in Chapter 4, for instance, relies on the rule for contextual typing in Chapter 3. The HTML edition links these sections directly.

The examples distinguish the value of a program from the text it prints. A program can calculate a result without displaying it. When a program fails, the explanation distinguishes an error detected before execution from one encountered after the program has already done some work.

The examples also serve as tests. Each build of the book checks the programs against the reference compiler, including the ones that HULK must reject. For a student building another compiler, these programs provide a starting point for comparison. The rule that accompanies each example explains which parts of the result another implementation must reproduce.
