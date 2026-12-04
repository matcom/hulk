# Mostly Harmless Compilers

Start with the [preface](00-preface.md), then read [How a Compiler
Works](01-how-a-compiler-works.md) and [Where Does a Token
End?](02-where-does-a-token-end.md).

Use a Python environment with Scriptorium from a checkout at
[`feeed4b`](https://github.com/gia-uh/scriptorium/commit/feeed4beeef4f886b4d942a3bbb4a4429418f921)
or later. Install the highlighting plugin in editable mode so it can read
the version of `syntax/hulk.yaml` in this checkout. Run these commands from
the repository root:

```bash
uv pip install --python python -e book/highlighting
scriptorium tangle book/02-where-does-a-token-end.md -d build/opening
python book/check_pilot.py
scriptorium render book/scriptorium.yaml --html -o build/opening/book.html
scriptorium render book/scriptorium.yaml --only print -o build/opening/book.pdf
```

The check uses the Scriptorium executable next to the active Python
interpreter. It checks the source blocks, the generated lexer and its
diagnostics, and the highlighting and visibility of the rendered code.

The compilation mountain is from the [MATCOM compilers
course](https://github.com/matcom/compilers/blob/8dd10297186b48784278655d348027efdd0b172b/graphics/mountain.svg).
