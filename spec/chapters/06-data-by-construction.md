# Abstraction and Composition {.part #part-ii}

A third student has yet to take the exam. Suppose we put a zero in the grade book for now. Our program will report an average of about 56.67. The arithmetic is correct. The program has counted an absence as a grade.

In this part we will ask how much of a problem we can express in the shape of the data. A recorded grade carries a number. A pending grade has no number to contribute. Once we make that distinction, every operation that reads a grade has to account for it.

We will then ask how much a calculation needs to know about the data it receives. The same average may be useful for exam scores, laboratory marks and final grades. Should we write it three times? Should these records share an ancestor? Would it suffice to say which operations the calculation uses?

The chapters that follow explore these choices through data constructors, functions, objects and protocols. Collections bring the questions together. To compute the average, we must decide both how to visit the records and what to do when none of them contains a grade.

[06 · Data by construction](#chap-data-by-construction){.part-chapter}

[07 · Generic and higher-order functions](#chap-generic-and-higher-order-functions){.part-chapter}

[08 · Objects and inheritance](#chap-objects-and-inheritance){.part-chapter}

[09 · Protocols and type relations](#chap-protocols-and-type-relations){.part-chapter}

[10 · Collections and iteration](#chap-collections-and-iteration){.part-chapter}

\newpage

# Data by construction {#chap-data-by-construction}

## Products and records {#sec-products-and-records .outline}

Tuples, named fields, projections, value updates and structural equality.

## Alternatives and constructors {#sec-alternatives-and-constructors .outline}

Closed alternatives, tags, constructor arguments and visibility.

## Matching values {#sec-matching-values .outline}

Nested patterns, wildcards, bindings, guards and case order.

## Exhaustiveness and reachability {#sec-exhaustiveness-and-reachability .outline}

Coverage, impossible branches, redundancy and type refinement.

## Recursive data {#sec-recursive-data .outline}

Expression trees, finite values, structural recursion and sharing.
