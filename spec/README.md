# Programming HULK

## Chapters and normative appendices

[Appendix A](appendices/core.md) defines HULK Core. Every other feature is a
syntactic extension. Its specification gives a translation to Core, including
any inference and additional static checks. Core checks the explicit result.
[Appendix B](appendices/prelude.md) defines the Prelude and execution model.
[Appendix D](appendices/numbers.md) defines numbers and ranges.
Appendices A, B and D are normative for the language. The numbered chapters
and the [reference interpreter](../reference/README.md) use Appendix D.
[Appendix C](appendices/phases.md) specifies the inspection interface
of the [inspectable frontend](../frontend/README.md). Its closing section discusses possible extension
points. The frontend for chapters 1 through 3 supports `check`, `run`,
`compile` and `resume`. Its version 8 documents preserve Appendix D numbers, ranges and traversal indices.

Every numbered chapter is provisional, including its prose, syntax, typing
rules, examples, expected results and diagnostics. Publication and passing
tests establish agreement with a particular implementation. They impose no
compatibility requirement on HULK Core. Only rules explicitly adopted in
the normative appendices are canonical. When an adopted rule changes an
example, revise the chapter, its expectations and the compiler together.

The chapters follow the ideas a programmer needs to understand each feature.
A reader can understand repetition before recursion, even when a compiler
translates a loop into a recursive call. Each chapter explains the behavior
first and then illustrates the syntax with programs and their observations.
Compiler construction belongs in the separate compiler book.

The [working specification](../spec.html#appendices) records agreed decisions
and open questions between editions. As a feature enters the book, extend the
relevant appendices with the rules it needs. The grammars define its syntax,
the inference appendix defines how it acquires a type, and HULK Core defines
its meaning by translation into a pure functional language. A chapter can
link to these rules without requiring the reader to study them first.

For example, the loop chapter shows what happens after zero iterations.
The typing rule accounts for `Unit` alongside the body type. The Core
translation preserves the final condition test and the value `()` when the
body never runs. The same example checks that all three accounts agree.
Open design alternatives stay in the working specification until settled.

## Building and checking the book

Run `make -C spec book` from the repository root with Rust and Scriptorium
(including its PDF dependencies) installed. The [book workflow](../.github/workflows/book.yml)
pins the renderer. The command tests the checker, builds the reference adapter,
executes the complete published corpus and renders the verified text to
`build/expressions.html` and `build/expressions.pdf` under this directory.

Only add a chapter to `scriptorium.yaml` when the compiler supports it.
Keep drafts and their provisional cases outside the published project and
`examples/`. The `--chapter 1` option requires the first chapter to exist.
Every chapter in the project runs on every check.

The `hulk-core` blocks in Appendix A present abstract syntax and derivations.
They are separate from the source programs run by the reference compiler.

Give each complete HULK fence a unique `hulk {id=average}` label within
its chapter. Write independent expectations in `examples/<chapter-stem>.json`.
Each ID has one or more runs, with input and expected status, streams and
the applicable type, value or diagnostic. An intentional rejection needs
a case too. Keep expected results out of the source program.

In prose, use `{{case.average.1.value}}` to quote the first run's value.
Use the same notation with `type`, `stdin`, `stdout`, `stderr`, or the other
fields present in that run. Use a labeled text block for a transcript.

````markdown
```text {id=percentage-1-stdout}
{{case.percentage.1.stdout}}
```
````

The fence supplies the final newline. The checker compares the displayed
transcript with the full expected stream. Prose written by hand and inline
code still need editorial review.

On a pull request, download the verified HTML and PDF from the
`programming-hulk` artifact. After a successful build on main, the publication
job copies those same files to `gh-pages` under `programming/`. The original
course stays at the site root.
