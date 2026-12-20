.PHONY: all tangle test lint format docs vscode syntax

all: tangle lint test

syntax:
	python3 syntax/generate.py

tangle:
	rm -rf src/hulk/*
	rm -rf src/banner/*
	illiterate pages/*.qmd --dir .

vscode: syntax
	cd vscode && npx @vscode/vsce package -o ../hulk-vscode.vsix

test: tangle
	uv run pytest
	cargo test

lint: tangle
	uv run ruff check .
	cargo clippy

format: tangle
	uv run ruff format .
	cargo fmt

docs: syntax
	quarto publish gh-pages --no-prompt --no-browser pages/

preview:
	quarto preview pages/

dev:
	find pages | grep qmd$ | entr make test

.PHONY: spec chapter reference-check book-examples
# Use the same Markdown and execution libraries as the Scriptorium CLI.
SCRIPTORIUM_PYTHON ?= $(dir $(realpath $(shell command -v scriptorium)))python

reference-check:
	cargo test --locked --manifest-path reference/Cargo.toml
	$(SCRIPTORIUM_PYTHON) -m unittest discover -s spec/tests

book-examples: reference-check
	$(SCRIPTORIUM_PYTHON) spec/check_examples.py $(if $(REQUIRE_CHAPTER),--chapter $(REQUIRE_CHAPTER))

chapter:
	@test -n "$(N)" || { echo "Use make chapter N=1" >&2; exit 2; }
	$(MAKE) spec REQUIRE_CHAPTER="$(N)"

# Register the book lexer only for this build, without changing Scriptorium's environment.
spec: export PYTHONPATH := $(CURDIR)/spec/highlighting:$(CURDIR)/spec/build:$(PYTHONPATH)
spec: export PYTHONDONTWRITEBYTECODE := 1
spec: book-examples
	mkdir -p spec/build/hulk_book-0.dist-info
	printf '%s\n' '[pygments.lexers]' 'hulk = hulk_book_lexer:HulkLexer' 'formal = hulk_book_lexer:HulkFormalLexer' > spec/build/hulk_book-0.dist-info/entry_points.txt
	scriptorium render spec/scriptorium.yaml
	scriptorium render spec/scriptorium.yaml --html -o spec/build/hulk-spec.html
	python3 spec/standalone.py
	pdftotext -layout spec/build/hulk-spec.pdf spec/build/hulk-spec.txt
	rift check spec
