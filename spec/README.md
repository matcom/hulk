# Programming HULK

Run `make -C spec book` from the repository root with Rust and Scriptorium
(including its PDF dependencies) installed. The [book workflow](../.github/workflows/book.yml)
pins the renderer. The command tests the checker, builds the reference adapter,
executes the complete published corpus and renders the verified text to
`build/expressions.html` and `build/expressions.pdf` under this directory.

Only add a chapter to `scriptorium.yaml` when the compiler supports it.
Keep drafts and their provisional cases outside the published project and
`examples/`. The `--chapter 1` option requires the first chapter to exist.
Every chapter in the project runs on every check.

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
