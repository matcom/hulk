# Mostly Harmless Compilers

The pilot is [A Calculator for HULK](01-a-calculator-for-hulk.md). The chapter
contains the source of the Python calculator.

Use a Python environment with Scriptorium from a checkout at [`feeed4b`](https://github.com/gia-uh/scriptorium/commit/feeed4beeef4f886b4d942a3bbb4a4429418f921) or later. Install the highlighting plugin in editable mode so it can
read the version of `syntax/hulk.yaml` in this checkout.

```bash
uv pip install --python python -e book/highlighting
scriptorium tangle book/01-a-calculator-for-hulk.md -d build/pilot
python build/pilot/calculator.py input.hulk
python book/check_pilot.py
scriptorium render book/01-a-calculator-for-hulk.md --html -o build/pilot/chapter.html
```

The test uses the Scriptorium executable next to the active Python interpreter.
It checks the chapter's prose-to-code rhythm, each tangled fragment's size, the
generated Python's nesting depth, and the calculator's output and diagnostics, and highlighting in the rendered chapter.
