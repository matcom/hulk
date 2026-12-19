# The HULK Language Specification

This English Scriptorium project lives on the long-lived `language-spec` branch.
It defines the language. Compiler construction belongs to the separate book.
The outline groups 20 chapters into five parts, with five sections per
chapter and eight appendices. Each chapter has one file in `chapters/`.
The first chapter of each part also carries its part heading.

## Build both editions

From this directory, with [Scriptorium](https://github.com/gia-uh/scriptorium/tree/feeed4b)
and its PDF dependencies installed, run

```bash
scriptorium render scriptorium.yaml
```

Open `build/hulk-spec.pdf` or serve `build/web/` over HTTP and open its
index. Both outputs use the same ordered sources. Generated files stay local.

## Close a chapter

Keep the chapter and section anchors stable. Replace each section's scope
line with the agreed text and remove the section heading's `.outline` class.
Keep the chapter links in `contents.md` in reading order.

Introduce the surface form, typing and effects, evaluation and observable
memory behavior together. Give each rule a stable name. Keep the complete
derivation available in print for each HTML activity. Leave unresolved
language decisions open until agreed.

Review both editions and the chapter links. Commit the finished chapter
and push directly to `origin/language-spec`. Keep this branch open between
chapters.
