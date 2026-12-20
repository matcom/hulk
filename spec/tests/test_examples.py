"""Exercise the publication gate with a temporary Rust transport probe."""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SPEC = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SPEC))
from check_examples import examples, verify  # noqa: E402

# No HULK grammar or language decisions in this fixture.
PROBE = r"""
fn main() {
    assert_eq!(std::env::args().nth(1).as_deref(), Some("--example"));
    let request = std::io::read_to_string(std::io::stdin()).unwrap();
    let response = match request.as_str() {
        r#"{"source": "probe\n", "stdin": "line\n"}"# =>
            r#"{"status":"ok","type":"T","value":"v","stdout":"out\n","stderr":"diagnostic\n"}"#,
        r#"{"source": "probe\n", "stdin": ""}"# =>
            r#"{"status":"failed","type":"T","error":"eof","stdout":"before\n","stderr":""}"#,
        r#"{"source": "invalid\n", "stdin": ""}"# =>
            r#"{"status":"rejected","phase":"check","error":"invalid","stdout":"","stderr":""}"#,
        r#"{"source": "probe\n", "stdin_bytes": [255, 10]}"# =>
            r#"{"status":"failed","type":"T","error":"malformed","stdout":"","stderr":""}"#,
        _ => panic!("unexpected source or input"),
    };
    println!("{response}");
}
"""

SOURCE = """# Test

## Sample

```hulk {id=read}
probe
```

```text {id=read-1-stdout}
out
```

```text {id=read-1-stderr}
diagnostic
```

```hulk {id=invalid}
invalid
```

```hulk {fragment}
partial
```
"""

OK = dict(status="ok", type="T", value="v", stdout="out\n", stderr="diagnostic\n")
FAILED = dict(status="failed", type="T", error="eof", stdout="before\n", stderr="")
REJECTED = dict(status="rejected", phase="check", error="invalid", stdout="", stderr="")


class BookExamples(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.book = self.root / "spec"
        (self.book / "chapters").mkdir(parents=True)
        (self.book / "examples").mkdir()
        (self.book / "scriptorium.yaml").write_text("files: [chapters/01-test.md]\n")
        self.chapter = self.book / "chapters/01-test.md"
        self.chapter.write_text(SOURCE)
        self.data = self.book / "examples/01-test.json"
        self.data.write_text(
            json.dumps(
                {
                    "read": [
                        {"stdin": "line\n", "expect": OK},
                        {"stdin": "", "expect": FAILED},
                        {"stdin_bytes": [255, 10], "expect": {**FAILED, "error": "malformed", "stdout": ""}},
                    ],
                    "invalid": [{"stdin": "", "expect": REJECTED}],
                }
            )
        )

    def test_rust_process_and_fresh_runs(self):
        crate = self.root / "reference"
        (crate / "src/bin").mkdir(parents=True)
        (crate / "Cargo.toml").write_text(
            '[package]\nname = "transport-probe"\nversion = "0.1.0"\nedition = "2024"\n'
        )
        shutil.copy(SPEC / "check_examples.py", self.book)
        probe = crate / "src/bin/hulk-ref.rs"
        probe.write_text(PROBE)
        subprocess.run(["cargo", "generate-lockfile"], cwd=crate, check=True)
        cmd = [sys.executable, str(self.book / "check_examples.py"), "--chapter", "1"]
        result = subprocess.run(cmd, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("4 HULK cases verified", result.stdout)
        # Replacing the binary alone must invalidate the previous success.
        probe.write_text(PROBE.replace('"value":"v"', '"value":"wrong"'))
        result = subprocess.run(cmd, capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("observed", result.stderr)
        self.assertIn("wrong", result.stderr)

    def test_raw_input_requires_bytes_and_excludes_text(self):
        data = json.loads(self.data.read_text())
        for fields in (
            {"stdin_bytes": [0], "stdin": ""},
            {"stdin_bytes": [-1]},
            {"stdin_bytes": [True]},
            {"stdin_bytes": [256]},
            {"stdin_bytes": "255"},
        ):
            with self.subTest(fields=fields), self.assertRaises(ValueError):
                data["read"][2] = {**fields, "expect": FAILED}
                self.data.write_text(json.dumps(data))
                list(examples(self.book))

    def test_wrong_outcome_or_channel_fails(self):
        case = list(examples(self.book))[0]
        for field in OK:
            with self.subTest(field=field):
                changed = json.dumps({**OK, field: "wrong"})
                with self.assertRaisesRegex(ValueError, "observed"):
                    verify([case], [sys.executable, "-c", f"print({changed!r})"])

    def test_crash_and_invalid_json_are_never_static_errors(self):
        case = list(examples(self.book))[-1]
        for code in ("raise SystemExit(1)", "print('not JSON')"):
            with self.assertRaisesRegex(RuntimeError, "reference process failed"):
                verify([case], [sys.executable, "-c", code])

    def test_outline_can_publish_but_cannot_close_a_chapter(self):
        self.data.unlink()
        self.chapter.write_text("# Test\n\n## Planned {.outline}\n")
        self.assertEqual(list(examples(self.book)), [])
        with self.assertRaisesRegex(ValueError, "no executable examples"):
            list(examples(self.book, 1))
        self.chapter.write_text("# Test\n\n## Written\n")
        with self.assertRaisesRegex(ValueError, "no executable examples"):
            list(examples(self.book))

    def test_unclassified_duplicate_and_stale_examples(self):
        for changed in (
            SOURCE.replace("hulk {id=read}", "hulk"),
            SOURCE.replace("id=invalid", "id=read"),
            SOURCE.replace("id=invalid", "id=other"),
            SOURCE.replace("diagnostic", "untrue"),
            SOURCE.replace("read-1-stdout", "read-9-stdout"),
        ):
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                self.chapter.write_text(changed)
                list(examples(self.book))

    def test_duplicate_keys_and_orphan_expectations(self):
        self.data.write_text('{"read": [], "read": []}')
        with self.assertRaisesRegex(ValueError, "duplicate JSON key"):
            list(examples(self.book))
        self.data.rename(self.data.with_name("old.json"))
        self.chapter.write_text("# Test\n\n## Planned {.outline}\n")
        with self.assertRaisesRegex(ValueError, "Unmatched example files"):
            list(examples(self.book))

    def test_missing_or_incomplete_expectations(self):
        self.data.unlink()
        with self.assertRaises(FileNotFoundError):
            list(examples(self.book))
        for bad in (
            [],
            [{"stdin": "", "expect": {}}],
            [{"stdin": "", "expect": {**REJECTED, "stdout": "impossible"}}],
        ):
            self.data.write_text(json.dumps({"read": bad, "invalid": []}))
            with self.assertRaises(ValueError):
                list(examples(self.book))
