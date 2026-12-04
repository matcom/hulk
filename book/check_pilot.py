"""Editorial and executable checks for the pilot chapter."""

import ast
import subprocess
import sys
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from markdown_it import MarkdownIt
from scriptorium.fence import parse_fence

SCRIPTORIUM = Path(sys.executable).with_name("scriptorium")
CHAPTER = Path(__file__).with_name("01-a-calculator-for-hulk.md").resolve()


def nesting(node):
    compound = (
        ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef, ast.If, ast.For,
        ast.AsyncFor, ast.While, ast.Try, ast.TryStar, ast.ExceptHandler,
        ast.With, ast.AsyncWith, ast.Match, ast.match_case,
    )
    child_depth = max((nesting(child) for child in ast.iter_child_nodes(node)), default=0)
    return int(isinstance(node, compound)) + child_depth


class PilotChapterTests(unittest.TestCase):
    def test_code_blocks_have_two_prose_paragraphs_and_at_most_fifteen_lines(self):
        _, _, body = CHAPTER.read_text(encoding="utf-8").split("---", 2)
        paragraphs = 0
        for token in MarkdownIt().parse(body):
            if token.type == "paragraph_open" and token.level == 0:
                paragraphs += 1
            if token.type not in {"fence", "code_block"}:
                continue
            with self.subTest(line=token.map[0] + 4):
                self.assertGreaterEqual(paragraphs, 2, "expected two prose paragraphs")
                fence = parse_fence(token.info)
                if fence.name or fence.tangles:
                    self.assertLessEqual(len(token.content.splitlines()), 15)
            paragraphs = 0

    def test_tangled_code_depth_and_behavior(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(
                [str(SCRIPTORIUM), "tangle", str(CHAPTER),
                 "--dir", str(root)],
                check=True,
                capture_output=True,
                text=True,
            )
            calculator = root / "calculator.py"
            self.assertLessEqual(nesting(ast.parse(calculator.read_text())), 3)
            source = root / "input.hulk"
            cases = [
                ("print(2 + 3 * 4);", 0, "14\n", ""),
                ("print((2 + 3) * 4);", 0, "20\n", ""),
                ("print(12 + 3 * 4);", 0, "24\n", ""),
                ("print((2 + 3) * 4;", 2, "", "SYNTACTIC: (1,18) expected ')', found ';'\n"),
                ("print(2); print(3);", 2, "", "SYNTACTIC: (1,11) expected 'end', found 'print'\n"),
                ("print(2);\n%", 1, "", "LEXICAL: (2,1) unexpected '%'\n"),
            ]
            for program, status, stdout, stderr in cases:
                with self.subTest(program=program):
                    source.write_text(program, encoding="utf-8")
                    result = subprocess.run(
                        [sys.executable, str(calculator), str(source)],
                        capture_output=True,
                        text=True,
                    )
                    self.assertEqual((result.returncode, result.stdout, result.stderr),
                                     (status, stdout, stderr))


    def test_rendered_hulk_example_is_highlighted(self):
        with TemporaryDirectory() as directory:
            output = Path(directory) / "chapter.html"
            subprocess.run(
                [str(SCRIPTORIUM), "render", str(CHAPTER), "--html",
                 "--no-execute", "-o", str(output)],
                check=True,
                capture_output=True,
                text=True,
            )
            html = output.read_text(encoding="utf-8")
            self.assertIn('<span class="nb">print</span>', html)


if __name__ == "__main__":
    unittest.main()
