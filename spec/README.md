# The HULK Language Specification

This English Scriptorium project lives on the long-lived `language-spec` branch.
It defines the language. Compiler construction belongs to the separate book.
The current edition contains only the contents and chapter scopes.

## Build both editions

From this directory, with [Scriptorium](https://github.com/gia-uh/scriptorium/tree/feeed4b)
and its PDF dependencies installed, run

```bash
scriptorium render scriptorium.yaml
```

Open `build/hulk-spec.pdf` or serve `build/web/` over HTTP and open its
index. Both outputs use the same ordered sources. Generated files stay local.

## Close a chapter

Find the heading in `parts/` and retain its stable anchor. Replace the scope
line with the agreed text and remove the heading's `.outline` class. When
a chapter needs its own file, split it at the heading and list the new file
in reading order in `scriptorium.yaml`. Keep the contents links stable.

Introduce the surface form, typing and effects, evaluation and observable
memory behavior together. Give each rule a stable name. Keep the complete
derivation available in print for each HTML activity. Leave unresolved
language decisions open until agreed.

Review both editions and the chapter links. Commit the finished chapter
and push directly to `origin/language-spec`. Keep this branch open between
chapters.
