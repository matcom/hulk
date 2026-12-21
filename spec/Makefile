PYTHON ?= $(dir $(realpath $(shell command -v scriptorium)))python
export PYTHONPATH := $(CURDIR)/highlighting:$(CURDIR)/build:$(PYTHONPATH)

.PHONY: book check
book: check
	mkdir -p build/hulk_book-0.dist-info
	printf '%s\n' '[pygments.lexers]' 'hulk = hulk_book_lexer:HulkLexer' > build/hulk_book-0.dist-info/entry_points.txt
	scriptorium render scriptorium.yaml
	scriptorium render scriptorium.yaml --html -o build/expressions.html
	$(PYTHON) standalone.py

check:
	$(PYTHON) -m unittest discover -s tests
	$(PYTHON) check_examples.py --chapter 1
