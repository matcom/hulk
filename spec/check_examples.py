"""Check book examples through Scriptorium without reusing rendered output."""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

from markdown_it import MarkdownIt
from scriptorium.execute import ExecEnv
from scriptorium.project import load, substitute

BOOK = Path(__file__).resolve().parent
REFERENCE = BOOK.parent / "reference"
FIELDS = {
    "ok": {"type", "value"},
    "rejected": {"phase", "error"},
    "failed": {"type", "error"},
}


def unique_fields(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON key {key!r}")
        result[key] = value
    return result


def examples(book, chapter=None):
    """Use the project's file list and variables. Keep case data out of the book."""
    project = load(book / "scriptorium.yaml")
    parser = MarkdownIt()
    used = set()
    for name in project.files:
        path = book / name
        number = re.match(r"(\d+)-", path.stem)
        numbered = path.parent == book / "chapters" and number is not None
        src = substitute(path.read_text(encoding="utf-8"), project.vars)
        cases = {}
        transcripts = {}
        for token in parser.parse(src):
            if token.type != "fence":
                continue
            info = token.info.strip()
            if re.match(r"^text(?:\s|$)", info):
                display = re.fullmatch(
                    r"text \{id=([a-z0-9-]+)-(\d+)-(stdout|stderr)\}", info
                )
                if not display or display.groups() in transcripts:
                    raise ValueError(
                        f"{name}:{token.map[0] + 1}: label each transcript with its case and channel"
                    )
                transcripts[display.groups()] = token.content
                continue
            if info == "hulk {fragment}":
                continue
            if not re.match(r"^\{?hulk(?:\s|\}|$)", info, re.I):
                continue
            where = f"{name}:{token.map[0] + 1}"
            match = re.fullmatch(r"hulk \{id=([a-z0-9][a-z0-9-]*)\}", info)
            if not match:
                raise ValueError(f"{where}: use hulk {{id=...}} or hulk {{fragment}}")
            key = match[1]
            if key in cases or not token.content.strip():
                raise ValueError(f"{where}: duplicate or empty example {key}")
            cases[key] = (where, token.content)

        if (
            numbered
            and not cases
            and (
                chapter == int(number[1])
                or re.search(r"^## (?!.*\.outline\b)", src, re.M)
            )
        ):
            raise ValueError(f"{name}: no executable examples")
        expected = book / "examples" / (path.stem + ".json")
        if not cases and not transcripts and not expected.exists():
            continue
        used.add(expected)
        data = json.loads(
            expected.read_text(encoding="utf-8"), object_pairs_hook=unique_fields
        )
        if not isinstance(data, dict) or data.keys() != cases.keys():
            raise ValueError(f"{expected}: expected exactly these IDs: {list(cases)}")
        for key, (where, source) in cases.items():
            runs = data[key]
            if not isinstance(runs, list) or not runs:
                raise ValueError(f"{where}: missing cases for {key}")
            for index, run in enumerate(runs, 1):
                label = f"{where} {key}[{index}]"
                if not isinstance(run, dict) or "expect" not in run:
                    raise ValueError(f"{label}: supply input and expect")
                if set(run) == {"stdin_bytes", "expect"}:
                    raw = run["stdin_bytes"]
                    if not isinstance(raw, list) or not all(
                        type(b) is int and 0 <= b <= 255 for b in raw
                    ):
                        raise ValueError(f"{label}: invalid byte input")
                elif set(run) != {"stdin", "expect"} or not isinstance(run["stdin"], str):
                    raise ValueError(f"{label}: supply either stdin or stdin_bytes")
                check_expected(label, run["expect"])
                for channel in ("stdout", "stderr"):
                    shown = transcripts.pop((key, str(index), channel), None)
                    if shown is not None and shown != run["expect"][channel]:
                        raise ValueError(
                            f"{label}: displayed {channel} differs from expectation"
                        )
                yield label, source, run
        if transcripts:
            raise ValueError(f"{name}: unmatched transcripts: {list(transcripts)}")
    unused = set((book / "examples").glob("*.json")) - used
    if unused:
        raise ValueError(f"Unmatched example files: {sorted(unused)}")
    if chapter is not None and not any(
        Path(f).match(f"chapters/{chapter:02}-*.md") for f in project.files
    ):
        raise ValueError(f"Unknown chapter {chapter}")


def check_expected(label, expected):
    status = expected.get("status") if isinstance(expected, dict) else None
    if (
        not isinstance(status, str)
        or status not in FIELDS
        or set(expected) != FIELDS[status] | {"status", "stdout", "stderr"}
    ):
        raise ValueError(f"{label}: incomplete or unknown expectation")
    if any(not isinstance(value, str) for value in expected.values()):
        raise ValueError(f"{label}: expected string fields")
    if status == "rejected" and (expected["stdout"] or expected["stderr"]):
        raise ValueError(f"{label}: a static rejection cannot have program output")


def verify(cases, command):
    # A new Scriptorium environment for each case. No freeze cache or session replay.
    for label, source, case in cases:
        env = ExecEnv(interpreters={"hulk": command}, allow_error=False)
        field = "stdin_bytes" if "stdin_bytes" in case else "stdin"
        request = json.dumps({"source": source, field: case[field]})
        try:
            result = json.loads(
                env.run(request, "hulk").stdout, object_pairs_hook=unique_fields
            )
        except Exception as error:
            raise RuntimeError(f"{label}: reference process failed: {error}") from error
        if result != case["expect"]:
            raise ValueError(
                f"{label}: expected {case['expect']!r}, observed {result!r}"
            )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--chapter", type=int, help="require a runnable example in this chapter"
    )
    args = parser.parse_args()
    cases = list(examples(BOOK, args.chapter))
    if not cases:
        print("Outline only. 0 executable HULK cases. No chapter verified.")
        return
    subprocess.run(
        ["cargo", "build", "--locked", "--bin", "hulk-ref", "--target-dir", "target"],
        cwd=REFERENCE,
        check=True,
    )
    verify(cases, [str(REFERENCE / "target/debug/hulk-ref"), "--example"])
    print(f"{len(cases)} HULK cases verified")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, RuntimeError, OSError, subprocess.CalledProcessError) as error:
        sys.exit(f"Example check failed: {error}")
