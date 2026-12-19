# The HULK Language Specification

This English Scriptorium project lives on the long-lived `language-spec` branch.
It defines the language. Compiler construction belongs to the separate book.
The outline groups 20 chapters into five parts, with five sections per
chapter and eight appendices. Each chapter has one file in `chapters/`.
The first chapter of each part also carries its part heading.

## Build both editions

From the repository root, with [Scriptorium](https://github.com/gia-uh/scriptorium/tree/feeed4b)
and its PDF dependencies, Poppler's `pdftotext` and Rift on the path, run

```bash
make spec
```

Open `spec/build/hulk-spec.pdf` or serve `spec/build/web/` over HTTP and open
its index. Both outputs use the same ordered sources. Generated files stay local.

See [Writing the HULK language specification](../know-how/writing-the-language-specification.md)
for editorial conventions, examples and chapter review.
