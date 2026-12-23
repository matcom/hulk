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
    let request = std::io::read_to_string(std::io::stdin()).unwrap();
    let response = match request.as_str() {
        r#"{"source": "probe\n", "stdin": "line\n"}"# =>
            r#"{"status":"ok","type":"T","value":"v","stdout":"out\n","stderr":"diagnostic\n"}"#,
        r#"{"source": "probe\n", "stdin": ""}"# =>
            r#"{"status":"failed","type":"T","error":"eof","stdout":"before\n","stderr":""}"#,
        r#"{"source": "invalid\n", "stdin": ""}"# =>
            r#"{"status":"rejected","phase":"check","error":"invalid","stdout":"","stderr":""}"#,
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
"""

OK = dict(status="ok", type="T", value="v", stdout="out\n", stderr="diagnostic\n")
FAILED = dict(status="failed", type="T", error="eof", stdout="before\n", stderr="")
REJECTED = dict(status="rejected", phase="check", error="invalid", stdout="", stderr="")


class BookAdapter(unittest.TestCase):
    def build_binaries(self):
        cwd = SPEC.parent / "reference"
        subprocess.run(
            ["cargo", "build", "--locked", "--bin", "hulk", "--example", "book-example",
             "--target-dir", "target"],
            cwd=cwd, check=True,
        )
        return cwd / "target/debug"

    def test_static_errors_keep_their_site_before_any_effects(self):
        binaries = self.build_binaries()
        cli = binaries / "hulk"
        adapter = binaries / "examples/book-example"
        cases = [
            ("function f(x,y:Int)=>x+y;match(if(true)readLine() else 1){Some(?s)=>f(1,s);_=>f(1,2);}", "operand_type", 68),
            ("function f(y:Number)=>y;f(match(1%2){Ok(?i)=>i;_=>0.0;})", "operand_type", 24),
            ("function f(x,y:Int)=>x;f(1,match(1%2){Ok(?i)=>i;_=>false;})", "operand_type", 23),
            ("let r:Number=match(1%2){Ok(?i)=>i;_=>0.0;} in r", "operand_type", 4),
            ("function id(x)=>x;function f()=>id(f());let n:Int=f() in n", "unknown_result", 27),
            ("function f(x,y:Int)=>x+y;{f(1,-2.0);f(1,2)}", "operand_type", 26),
            ("function f(x,y:Int)=>x;{f(1,readLine()!);f(1,2)}", "operand_type", 24),
            ("function f()=>-f();function g():Int=>f();0", "unknown_result", 9),
            ("function f()=>f()+f();function g():Int=>f();0", "unknown_result", 9),
            ("function f()=>1;f()+false", "operand_type", 19),
            ("true +range(1,2)", "operand_type", 5),
            ("let x:Int=1 in print(readLine())", "operand_type", 15),
            ("{match(1%2){Ok(_)=>1;_=>0;};true+1}", "operand_type", 32),
            ("{(1%2)!;true+1}", "operand_type", 12),
            ("function f(x,y:Int)=>x;f(true,false)", "operand_type", 23),
            ("function f(x,y:Int)=>x;{f(true,false);f(true,2)}", "operand_type", 24),
            ("{print(1);(1%2)!;true+1}", "operand_type", 21),
        ]
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "case.hulk"
            for source, code, offset in cases:
                with self.subTest(source=source):
                    path.write_text(source)
                    doc = subprocess.run([cli, "compile", path], capture_output=True,
                                         text=True, timeout=5)
                    self.assertEqual((doc.returncode, doc.stderr), (1, ""))
                    report = json.loads(doc.stdout)
                    self.assertNotIn("program", report)
                    error, = report["diagnostics"]
                    self.assertEqual((error["phase"], error["code"]), ("check", code))
                    self.assertEqual(error["span"]["start"]["offset"], offset)
                    run = subprocess.run([cli, "run", path], input="line\n", text=True,
                                         capture_output=True, timeout=5)
                    self.assertEqual((run.returncode, run.stdout), (1, ""))
                    self.assertIn(f":1:{offset+1}: check[{code}]", run.stderr)
                    request = json.dumps(dict(source=source, stdin="line\n"))
                    obs = subprocess.run([adapter], input=request, capture_output=True,
                                         text=True, timeout=5, check=True)
                    self.assertEqual(obs.stderr, "")
                    self.assertEqual(json.loads(obs.stdout), dict(
                        status="rejected", phase="check", error=code, stdout="", stderr=""))

    def test_redundant_match_preserves_prompt_rejection(self):
        binaries = self.build_binaries()
        cli = binaries / "hulk"
        adapter = binaries / "examples/book-example"

        def match_slots(slots, arms="Some(_)=>1;None=>2;_=>0;"):
            subject = " else ".join([f"if(true){v}" for v in slots[:-1]] + [slots[-1]])
            return f"match({subject}){{{arms}}}"

        names = ["x0", "y0", "x1", "y1", "x2", "y2"]
        pairs = [match_slots(names[i:i + 2]) for i in range(0, 6, 2)]
        triangle = [match_slots(edge) for edge in ("ab", "bc", "ca")]
        extra = match_slots(names + ["a"])
        cases = [(names + list("abc"), body) for body in
                 (pairs + [extra] + triangle, pairs + triangle + [extra])]
        wide = [match_slots("defghia", arms) for arms in
                ("()=>1;true=>2;_=>0;", '""=>1;0.0=>2;_=>0;')]
        layouts = [(list("defghi"), wide)]
        for size, arms in [(5, "()=>1;true=>2;_=>0;"), (8, "Some(_)=>1;None=>2;_=>0;")]:
            xs = [f"x{i}" for i in range(size)]
            ys = [f"y{i}" for i in range(size)]
            sides = [match_slots(pair) for pair in zip(xs, ys)]
            sides += [match_slots(side + ["a"], arms) for side in (xs, ys)]
            layouts.append((xs + ys, sides))
        for params, matches in layouts:
            for order in [params + list("abc"), list("abc") + params]:
                cases.append((order, matches + triangle))
        xs = [f"x{i}" for i in range(12)]
        triples = [match_slots(group, "Some(_)=>1;None=>2;()=>3;true=>4;false=>5;")
                   for group in ("abc", "abd", "acd")]
        for shared in ([], ["a"]):
            wide = [match_slots(xs[:i] + xs[i + 1:] + shared) for i in range(2)]
            for order in [xs + list("abcd"), list("abcd") + xs]:
                cases.append((order, wide + triples))
        xs = [f"x{i}" for i in range(9)]
        ys = [f"y{i}" for i in range(9)]
        comparisons = [f"{x}! == {y}!" for x, y in zip(xs, ys)]
        for copies, shared in [(1, ["a"]), (2, []), (2, ["a"])]:
            wide = match_slots(xs + shared, "None=>1;_=>0;")
            cases.append((xs + ys + list("abcd"), comparisons * copies + [wide] + triples))
        # Each pair needs an Option and one value for the wildcard.
        # Each exhaustive triple needs Option, Unit and Boolean. Enumerate
        # these classes independently of the compiler, including controls
        # with the last constraint removed.
        from itertools import product
        for width, edges in [(2, ["ab", "bc", "ca"]), (3, ["abc", "abd", "acd"])]:
            def solutions(groups):
                return sum(all(len({values[ord(v)-97] for v in group}) == width
                               for group in groups)
                           for values in product(range(width), repeat=width+1))
            self.assertEqual(solutions(edges), 0)
            self.assertGreater(solutions(edges[:-1]), 1)
        cases = [(params, body, "operand_type") for params, body in cases]
        cases += [(list("abc"), triangle[:-1], "ambiguous_parameter"),
                  (list("abcd"), triples[:-1], "ambiguous_parameter")]
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "case.hulk"
            for params, body, code in cases:
                source = "function z(" + ",".join(params) + "){" + ";".join(body) + "}()"
                path.write_text(source)
                for mode in ("compile", "run", "adapter"):
                    with self.subTest(mode=mode, source=source):
                        command = [adapter] if mode == "adapter" else [cli, mode, path]
                        request = json.dumps(dict(source=source, stdin="")) if mode == "adapter" else ""
                        result = subprocess.run(command, input=request, capture_output=True,
                                                text=True, timeout=1)
                        self.assertEqual(result.returncode, 0 if mode == "adapter" else 1)
                        if mode == "run":
                            self.assertIn(f"check[{code}]", result.stderr)
                        elif mode == "compile":
                            doc = json.loads(result.stdout)
                            self.assertFalse(doc["ok"])
                            self.assertEqual(doc["diagnostics"][0]["code"], code)
                        else:
                            doc = json.loads(result.stdout)
                            self.assertEqual(doc["status"], "rejected")
                            self.assertEqual(doc["error"], code)

    @unittest.skipUnless(sys.platform == "linux", "requires Linux RLIMIT_AS")
    def test_inference_through_repeated_match_bindings(self):
        import resource

        def limit_memory():
            resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
            resource.setrlimit(resource.RLIMIT_AS, (128 << 20, 128 << 20))

        binaries = self.build_binaries()
        source = ("function f(x):Option<String>=>" + "match(" * 24 + "x"
                  + "){?a=>if(true)a else a;}" * 24 + ";print(f(readLine())!)")
        line = "Ada\n"
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "match.hulk"
            path.write_text(source)
            for mode in ("compile", "run", "book-example"):
                with self.subTest(mode=mode):
                    cmd = [binaries / "hulk", mode, path]
                    stdin = line
                    if mode == "book-example":
                        cmd = [binaries / "examples/book-example"]
                        stdin = json.dumps({"source": source, "stdin": line})
                    run = subprocess.run(cmd, input=stdin, text=True, capture_output=True,
                                         preexec_fn=limit_memory, timeout=15)
                    self.assertEqual(run.returncode, 0, run.stderr)
                    self.assertEqual(run.stderr, "")
                    if mode == "compile":
                        report = json.loads(run.stdout)
                        self.assertTrue(report["ok"])
                        parameter = report["program"]["functions"][0]["parameters"][0]
                        self.assertEqual(parameter["type"], "Option<String>")
                    elif mode == "run":
                        self.assertEqual(run.stdout, line)
                    else:
                        self.assertEqual(json.loads(run.stdout), {
                            "status": "ok", "type": "Unit", "value": "()",
                            "stdout": line, "stderr": "",
                        })

    @unittest.skipUnless(sys.platform == "linux", "requires Linux RLIMIT_AS")
    def test_string_storage_under_memory_limit(self):
        import resource

        def limit_memory():
            resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
            resource.setrlimit(resource.RLIMIT_AS, (64 << 20, 64 << 20))

        binaries = self.build_binaries()
        line = "x" * (1 << 20) + "\n"
        # Distinct names keep every alias live even when shadowed slots are retired.
        aliases = "".join(f",x{i}=x" for i in range(80))
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "aliases.hulk"
            for source in (
                "let s=readLine()! in " + "match(s@s){_=>" * 72 + "1" + ";}" * 72,
                "let x=readLine()!" + aliases + " in 1",
                "let x=readLine()" + aliases + " in 1",
                "let x=readLine()!" + ",x=x" * 80 + " in 1",
                "let mut x=readLine()! in {" + "x:=x@1;" * 64 + "if (x==x) 1 else 0}",
                "let x=readLine()!" + ",x=x@1" * 64 + " in if (x==x) 1 else 0",
                "let x=readLine()!, original=x" + ",x=x@1" * 64
                + " in if (original!=x) 1 else 0",
                "let x=readLine()" + ",x=x" * 80 + " in 1",
                "let x=readLine()!, y=(x@x)@(x@(x@x)) in {(y@y)@(y@y);1}",
                "let x=readLine()!, y=(x@(x@x))@(x@(x@x)) in {(y@y)@(y@y);1}",
                "let x=readLine()!, y=(x@x)@(x@(x@x)) in {(y@y)@(y@y);(y@y)@(y@y);1}",
                "let x=readLine()! in " + "{x@x;" * 32 + "1" + "}" * 32,
                "let x=readLine()! in " + "{x@x;0;" * 32 + "1" + "}" * 32,
            ):
                path.write_text(source)
                request = json.dumps({"source": source, "stdin": line})
                for cmd, stdin in (
                    ([binaries / "hulk", "run", path], line),
                    ([binaries / "examples/book-example"], request),
                ):
                    with self.subTest(source=source, executable=cmd[0]):
                        run = subprocess.run(
                            cmd, input=stdin, text=True, capture_output=True,
                            preexec_fn=limit_memory, timeout=15,
                        )
                        self.assertEqual(run.returncode, 0, run.stderr)
                        self.assertEqual(run.stderr, "")
                        if cmd[0].name == "book-example":
                            self.assertEqual(json.loads(run.stdout), {
                                "status": "ok", "type": "Number", "value": "1",
                                "stdout": "", "stderr": "",
                            })
                        else:
                            self.assertEqual(run.stdout, "")

            # Use regular files to exercise read_line at the buffer growth boundary.
            for source, count, size, ending, output in (
                ("{readLine();1}", 1, 31, b"", b""),
                ("{readLine();readLine();1}", 2, 31, b"\n", b""),
                ("{readLine();0;readLine();1}", 2, 31, b"\n", b""),
                ("let a=readLine(), b=readLine(), c=readLine(), d=readLine() "
                 "in print(a==b & c==d)", 4, 8, b"\n", b"true\n"),
            ):
                with self.subTest(source=source), tempfile.TemporaryFile() as lines:
                    path.write_text(source)
                    for _ in range(count):
                        lines.write(b"x" * (size << 20))
                        lines.write(ending)
                    lines.seek(0)
                    run = subprocess.run(
                        [binaries / "hulk", "run", path],
                        stdin=lines, capture_output=True,
                        preexec_fn=limit_memory, timeout=15,
                    )
                    self.assertEqual(run.returncode, 0, run.stderr)
                    self.assertEqual((run.stdout, run.stderr), (output, b""))

    @unittest.skipUnless(Path("/dev/full").exists(), "requires /dev/full")
    def test_output_failure_returns_error_without_panicking(self):
        cwd = SPEC.parent / "reference"
        subprocess.run(
            ["cargo", "build", "--locked", "--example", "book-example", "--target-dir", "target"],
            cwd=cwd,
            check=True,
        )
        command = [cwd / "target/debug/examples/book-example"]
        request = json.dumps({"source": "1", "stdin": ""})
        result = subprocess.run(
            command, input=request, text=True, capture_output=True, check=True
        )
        self.assertEqual(json.loads(result.stdout)["status"], "ok")
        with open("/dev/full", "wb") as full:
            result = subprocess.run(
                command, input=request, text=True, stdout=full, stderr=subprocess.PIPE
            )
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertNotIn("panicked", result.stderr)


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
                    ],
                    "invalid": [{"stdin": "", "expect": REJECTED}],
                }
            )
        )

    def test_rust_process_and_fresh_runs(self):
        crate = self.root / "reference"
        (crate / "examples").mkdir(parents=True)
        (crate / "Cargo.toml").write_text(
            '[package]\nname = "transport-probe"\nversion = "0.1.0"\nedition = "2024"\n'
        )
        shutil.copy(SPEC / "check_examples.py", self.book)
        probe = crate / "examples/book-example.rs"
        probe.write_text(PROBE)
        subprocess.run(["cargo", "generate-lockfile"], cwd=crate, check=True)
        cmd = [sys.executable, str(self.book / "check_examples.py"), "--chapter", "1"]
        result = subprocess.run(cmd, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("3 HULK cases verified", result.stdout)
        # Replacing the binary alone must invalidate the previous success.
        probe.write_text(PROBE.replace('"value":"v"', '"value":"wrong"'))
        result = subprocess.run(cmd, capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("observed", result.stderr)
        self.assertIn("wrong", result.stderr)

    def test_prose_and_transcripts_share_the_verified_expectations(self):
        src = SOURCE.replace("\nout\n", "\n{{case.read.1.stdout}}\n")
        self.chapter.write_text(src + "Returns {{case.read.1.type}} `{{case.read.1.value}}`.\n")
        chapters = {}
        cases = list(examples(self.book, chapters=chapters))
        self.assertEqual(chapters["chapters/01-test.md"], SOURCE + "Returns T `v`.\n")
        self.assertEqual(cases[0][1], "probe\n")
        for changed in (
            src.replace(".1.stdout", ".9.stdout"),
            src.replace(".1.stdout", ".1.stderr"),
            src.replace("probe", "{{ case.read.1.value }}"),
        ):
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                self.chapter.write_text(changed)
                list(examples(self.book))

    def test_chapter_flag_does_not_skip_other_published_chapters(self):
        second = self.chapter.with_name("02-next.md")
        second.write_text(SOURCE)
        shutil.copy(self.data, self.data.with_name("02-next.json"))
        (self.book / "scriptorium.yaml").write_text(
            "files: [chapters/01-test.md, chapters/02-next.md]\n"
        )
        self.assertEqual(len(list(examples(self.book, 1))), 6)
        second.write_text(SOURCE.replace("diagnostic", "untrue"))
        with self.assertRaisesRegex(ValueError, "displayed stderr"):
            list(examples(self.book, 1))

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
            SOURCE + "\n```hulk {fragment}\npartial\n```\n",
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
