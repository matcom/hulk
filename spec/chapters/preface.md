# Preface {.unnumbered}

A teacher may round a class average to one decimal place. The number of students must be exact. If the class is empty, the teacher must decide how to report that there is no average.

HULK leaves these decisions to the programmer. The language must make clear which guarantees hold by default, which ones the programmer has chosen and what happens when a calculation cannot produce the requested answer.

## Safety by default

Once HULK accepts a program, an error may halt it only where the programmer has explicitly allowed that outcome. This guarantee covers the rules of the language. It does not promise that every program finishes or that a machine has unlimited resources.

## Failure is visible

When a request can fail, the caller must be able to tell failure from success. The caller must also be able to handle the failure or pass it on without stopping the program. An unsuccessful request must never silently supply a plausible answer.

## Precision is a choice

The rules of a calculation must say where rounding can occur. Once a programmer chooses exact arithmetic, every step must preserve that exactness until the programmer explicitly permits approximation. In particular, a larger input cannot silently turn an exact calculation into an approximate one.

## Guarantees compose

A programmer can rely on a guarantee wherever its stated conditions hold. Combining two parts of a program must preserve the guarantees each part makes. If their requirements conflict, HULK must expose the conflict before execution. It cannot silently weaken either guarantee to make the parts fit.

## Guarantees hold when promised

When a programmer requires a guarantee in advance, HULK must establish it before the program runs or reject the program and identify the unmet requirement. Deferring the decision until the program runs requires the programmer’s explicit consent. Giving HULK more time to establish a guarantee may allow it to accept more programs. It must never change the meaning of a program already accepted.
