# HULK

On the long-lived `language-spec` branch, the English language specification
lives in `spec/`. The compiler construction book is a separate project.
Read the relevant procedure before writing or reviewing either book.

```bash
grep -m1 -H '^when:' know-how/*.md
```

Run `make spec` from the repository root for the specification. See
[spec/README.md](spec/README.md) for dependencies and outputs. Inspect both
editions and run the [three-role Elephant Goldfish review](know-how/reviewing-the-language-specification.md)
at the end of every chapter draft. Push completed chapters directly to
`origin/language-spec`.
