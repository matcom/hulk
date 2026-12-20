# Large and Safe Programs {.part #part-iii}

An instructor asks a software agent to publish the class average. The agent needs a way to obtain that number. Does it also need permission to read the name and grade of every student?

We will consider a program divided into two modules. One maintains the grade book. The other prepares a public report. We can start by writing down what each module makes available to the other. A function that returns an average offers a different interface from one that returns a collection of student records.

The result type tells only part of the story. Two functions can return the same number even though one reads a file and the other sends a copy of that file elsewhere. To describe the difference, we need to account for the effects of a computation and the authority it has to perform them.

Finally, suppose a report keeps a reference to the records while the instructor corrects a grade. Which version will the report show? We will use questions of this kind to study sharing, ownership and the lifetime of a value.

[11 · Modules and public interfaces](#chap-modules-and-public-interfaces){.part-chapter}

[12 · Effects and authority](#chap-effects-and-authority){.part-chapter}

[13 · Memory, ownership and lifetime](#chap-memory-ownership-and-lifetime){.part-chapter}

\newpage

# Modules and public interfaces {#chap-modules-and-public-interfaces}

## Files and modules {#sec-files-and-modules .outline}

Declaration units, library modules and the entry expression.

## Names across modules {#sec-names-across-modules .outline}

Imports, aliases, qualification, name conflicts and cycles.

## Visibility and abstraction {#sec-visibility-and-abstraction .outline}

Public members, private constructors, opaque types and representation access.

## Stable signatures {#sec-stable-signatures .outline}

Inferred exports, constraints, protocols and type identity across modules.

## Initialization and composition {#sec-initialization-and-composition .outline}

Shared state, initialization order and effects at module boundaries.
