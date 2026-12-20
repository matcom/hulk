# The HULK Programming Language · A Guide and Reference

This English Scriptorium project lives on the long-lived `language-spec` branch.
It teaches HULK to programmers and documents behavior for compiler authors.
The formal specification will follow the reference compiler. Compiler
construction belongs to the separate book.
The outline groups 20 chapters into five parts, with five sections per
chapter and eight appendices. Each chapter has one file in `chapters/`.
The first chapter of each part also carries its part heading.

## Build both editions

From the repository root, with [Scriptorium](https://github.com/gia-uh/scriptorium/tree/feeed4b)
and its PDF dependencies, Poppler's `pdftotext` and Rift on the path, run

```bash
make spec
```

Open `spec/build/hulk-spec.pdf` or `spec/build/hulk-spec.html` offline.
For the paginated website, serve `spec/build/web/` over HTTP and open its
index. All three use the same ordered sources. Generated files stay local.

Use `make spec` for publication. It makes the book’s Pygments lexer available
to Scriptorium for this build. The lexer reads the editor rules in
`syntax/hulk.yaml` and recognizes top-level prose in the examples.

See [Writing the HULK guide and reference](../know-how/writing-the-language-specification.md)
for editorial conventions, examples and chapter review.
