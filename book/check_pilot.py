"""Editorial and executable checks for the opening of the book."""

import ast
import runpy
import subprocess
import sys
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from markdown_it import MarkdownIt
from scriptorium.fence import parse_fence

SCRIPTORIUM = Path(sys.executable).with_name("scriptorium")
BOOK = Path(__file__).resolve().parent
LEXER = BOOK / "02-where-does-a-token-end.md"


def nesting(node):
    compound = (
        ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef, ast.If, ast.For,
        ast.AsyncFor, ast.While, ast.Try, ast.TryStar, ast.ExceptHandler,
        ast.With, ast.AsyncWith, ast.Match, ast.match_case,
    )
    child_depth = max((nesting(child) for child in ast.iter_child_nodes(node)), default=0)
    return int(isinstance(node, compound)) + child_depth


class OpeningTests(unittest.TestCase):
    def test_code_line_limits_and_spacing(self):
        for chapter in sorted(BOOK.glob("[0-9][0-9]-*.md")):
            paragraphs = 0
            for token in MarkdownIt().parse(chapter.read_text(encoding="utf-8")):
                if token.type == "paragraph_open" and token.level == 0:
                    paragraphs += 1
                if token.type not in {"fence", "code_block"}:
                    continue
                fence = parse_fence(token.info)
                with self.subTest(chapter=chapter.name, line=token.map[0] + 1):
                    if fence.name or fence.tangles:
                        self.assertLessEqual(len(token.content.splitlines()), 15)
                    if fence.echo:
                        self.assertGreaterEqual(paragraphs, 2, "expected two prose paragraphs")
                        paragraphs = 0

    def test_tangled_lexer_depth_tokens_and_diagnostics(self):
        with TemporaryDirectory() as directory:
            subprocess.run(
                [str(SCRIPTORIUM), "tangle", str(LEXER), "-d", directory],
                check=True, capture_output=True, text=True,
            )
            source = Path(directory) / "lexer.py"
            self.assertLessEqual(nesting(ast.parse(source.read_text(encoding="utf-8"))), 3)
            module = runpy.run_path(str(source))

        scan = module["scan"]
        token = module["Token"]
        basic = module["BASIC_RULES"]
        extended = module["COMPARISON_RULES"]
        expected = [token("name", "a", 1, 1), token("<", "<", 1, 2),
                    token("number", "12", 1, 3)]
        self.assertEqual(list(scan("a<12", basic)), expected)
        self.assertEqual(list(scan("a<12", extended)), expected)
        self.assertEqual(list(scan("a<=12", extended)),
                         [token("name", "a", 1, 1), token("<=", "<=", 1, 2),
                          token("number", "12", 1, 4)])
        self.assertEqual(list(scan("a <= 12", extended)),
                         [token("name", "a", 1, 1), token("<=", "<=", 1, 3),
                          token("number", "12", 1, 6)])
        longer_first = (extended[-1], *basic)
        self.assertEqual(list(scan("a<=12", longer_first)), list(scan("a<=12", extended)))

        keyword = module["Rule"]("if", module["literal"]("if"))
        self.assertEqual(list(scan("if ifx", (keyword, *extended))),
                         [token("if", "if", 1, 1), token("name", "ifx", 1, 4)])
        self.assertEqual(list(scan("if", (*extended, keyword))), [token("name", "if", 1, 1)])
        with self.assertRaisesRegex(module["LexicalError"], r"^\(2,1\) unexpected '@'$"):
            list(scan("a<=12\n@", extended))

    def test_highlighted_examples_and_hidden_support_code(self):
        with TemporaryDirectory() as directory:
            output = Path(directory) / "opening.html"
            subprocess.run(
                [str(SCRIPTORIUM), "render", str(BOOK / "scriptorium.yaml"),
                 "--html", "--no-execute", "-o", str(output)],
                check=True, capture_output=True, text=True,
            )
            html = output.read_text(encoding="utf-8")
            self.assertIn('<span class="nb">print</span>', html)
            self.assertNotIn("&lt;&lt;scan&gt;&gt;", html)
            self.assertNotIn("def advance", html)


if __name__ == "__main__":
    unittest.main()
