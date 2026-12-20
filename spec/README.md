# The HULK Programming Language · A Guide and Reference

This English Scriptorium project lives on the long-lived `language-spec` branch.
It teaches HULK to programmers and documents behavior for compiler authors.
The formal specification will follow the reference compiler. Compiler
construction belongs to the separate book.

## Canonical outline

The source order in [scriptorium.yaml](scriptorium.yaml) and the headings
in the linked files define the guide. The preface and five part openings
reserve space for introductions. Each chapter lives in its own file.
The first chapter in each part carries the part opening. The initial 104
section headings are provisional. Change their number to fit the task.
The [appendices](appendices.md) provide six entry points for lookup.

The [previous draft](https://github.com/matcom/hulk/tree/guide-draft-ad8aea0/spec)
preserves the earlier prose, examples, open decisions and publication checks.
Retrieve an old source with `git show guide-draft-ad8aea0:spec/preface.md`.
Consult it for language decisions and examples. Use the current outline
for ordering and chapter numbers.

## Programs for the chapter drafts

These editorial notes stay outside the published editions. Each chapter
adds a task or guarantee that readers can check with a small change to
the program. The search chapters share one lower-bound contract.

| Chapter | Program | What the reader should be able to check |
|---|---|---|
| [01](./chapters/01-expressions-functions-and-console-io.md) | Check for a palindrome after lowercasing | Read once, compare exact scalar sequences and distinguish a blank line from EOF. |
| [02](./chapters/02-variables-loops-and-vectors.md) | Scale a recipe by the GCD of its weights | Handle zero iterations and all-zero input. Count primes as a second use of the loops. |
| [03](./chapters/03-files-and-error-handling.md) | Summarize a file of grades | Keep bad line numbers, handle empty input and report file failures. |
| [04](./chapters/04-strings-maps-and-sets.md) | Count distinct visitors per page | Count one ID independently on two pages. Preserve report order after shuffling. |
| [05](./chapters/05-higher-order-functions-and-closures.md) | Build a configurable log filter | Skip the second predicate when the first one rules out a match. |
| [06](./chapters/06-data-types-and-pattern-matching.md) | Evaluate nested pricing rules | Read a rule tree from a file and find incomplete matches after adding a variant. |
| [07](./chapters/07-generics-and-type-inference.md) | Import typed records and collect row errors | Reuse the importer without mixing product and visitor records. |
| [08](./chapters/08-numbers-bytes-and-text-encodings.md) | Decode a sensor recording | Locate truncation by byte offset and distinguish missing readings from zero. |
| [09](./chapters/09-modules-and-public-interfaces.md) | Publish the decoder for two clients | Change its private layout without breaking either client. |
| [10](./chapters/10-objects-and-inheritance.md) | Share a live instrument between displays | Check aliasing and dispatch to an override through the common type. |
| [11](./chapters/11-protocols-and-extensible-interfaces.md) | Adapt an unrelated sensor to an existing report | Leave both the sensor and the reporting client unchanged. |
| [12](./chapters/12-iterators-and-generators.md) | Merge two sorted streams incrementally | Take ten readings from unbounded sources with bounded storage and release both readers. |
| [13](./chapters/13-effects-and-capabilities.md) | Restrict a reporting plugin | Distinguish lack of authority from a missing permitted file. |
| [14](./chapters/14-ownership-borrowing-and-lifetimes.md) | Parse packets in a reusable buffer | Keep an owned summary and reject a stale view after refill. |
| [15](./chapters/15-concurrency-and-communication.md) | Poll devices under a deadline | Produce a stable report and leave no child running. |
| [16](./chapters/16-contracts-and-invariants.md) | Check a binary search at runtime | Find the first position with a value at least as large as the key, or the length if none exists. |
| [17](./chapters/17-property-based-testing.md) | Find and replay a search bug | Compare against a linear scan and shrink a duplicate-key counterexample. |
| [18](./chapters/18-refinement-and-dependent-types.md) | Return a safe insertion position | Permit insertion at the end but prevent element access there. |
| [19](./chapters/19-proofs-and-verification.md) | Prove the search contract | Establish the same lower bound for all sorted inputs. Identify the runtime sortedness check. |
| [20](./chapters/20-macros-decorators-and-aspects.md) | Generate a typed command interface | Keep help and parsing in sync and evaluate an effectful argument once. |
| [21](./chapters/21-interoperability-and-agent-integration.md) | Expose search to a CLI and an agent | Enforce the approved data source, cancellation and auditing. Compare results on native and WebAssembly builds. |

## Build both editions

From the repository root, with [Scriptorium](https://github.com/gia-uh/scriptorium/tree/feeed4b)
and its PDF dependencies, Poppler's `pdftotext` and Rift on the path, run

```bash
make spec
```

Open `spec/build/hulk-spec.pdf` or `spec/build/hulk-spec.html` offline.
For the paginated website, serve `spec/build/web/` over HTTP and open its
index. All three use the same ordered sources. Generated files stay local.

Use `make spec` for publication. It makes the book’s Pygments lexer available
to Scriptorium for this build. The lexer reads the editor rules in
`syntax/hulk.yaml` and recognizes top-level prose in the examples.

See [Writing the HULK guide and reference](../know-how/writing-the-language-specification.md)
for editorial conventions, examples and chapter review.

## Checking chapter examples

Start with the [chapter workflow](../know-how/developing-a-hulk-chapter.md).
Use Rust with Cargo (edition 2024) and the Python environment that runs
Scriptorium. Set `SCRIPTORIUM_PYTHON` if its Python executable is elsewhere.

| Command from the repository root | Scope |
|---|---|
| `make reference-check` | Run Rust tests and the example checker's transport tests. |
| `make book-examples` | Also check all examples in the book without rendering. |
| `make spec` | Also publish and check the outline or draft. |
| `make chapter N=1` | Require examples in Chapter 1 as well as running all the preceding checks and publishing the book. |

The initial crate reserves a place for the reference library. Chapter 1
will supply the first `hulk-ref` binary. The transport tests compile a
temporary Rust probe that cannot run HULK. A build of headings alone
reports zero HULK cases and cannot pass the chapter check.

Give each complete program its own top-level fence, with a stable lowercase
ID local to its source file. Mark incomplete snippets `hulk {fragment}`.
For example, the following illustrates the authoring format using a
program from the archived guide.

````markdown
```hulk {id=greeting}
print("Hello")
```

```text {id=greeting-1-stdout}
Hello
```
````

For a source file `chapters/01-example.md`, put the expected behavior in
`spec/examples/01-example.json`. The ID maps to an ordered list of inputs
and independently agreed results. One program can have several input cases.

```json
{
  "greeting": [
    {
      "stdin": "",
      "expect": {
        "status": "ok",
        "type": "Unit",
        "value": "()",
        "stdout": "Hello\n",
        "stderr": ""
      }
    }
  ]
}
```

For displayed transcripts, the suffix is the one-based case number and
`stdout` or `stderr`. The checker compares the literal fenced text, including
the final newline. Leave a channel undisplayed when it does not help the
reader. Both channels are checked even if neither appears in the book.
A fragment is for incomplete syntax only. Keep negative examples executable.

### Reference process contract

The checker assembles the configured source files with Scriptorium's
project variables and passes each complete example to a fresh Scriptorium
`ExecEnv` without a freeze cache. Publication uses the same Markdown with
literal, checked output. Keep `run` and `continue` off these fences.
This separates the check from rendering and avoids replaying effects.

The test-only invocation `hulk-ref --example` receives one UTF-8 JSON object
on process stdin with the source string `source` and one input field. Use
`stdin` for text or `stdin_bytes` for a list of integers from 0 to 255
when testing malformed UTF-8. Return one JSON object on process stdout. Capture
the program's own streams inside that object, including successful diagnostics.
The status and all other fields are strings. Compare the entire object.

| Status | Fields in addition to status, stdout and stderr |
|---|---|
| `ok` | `type` and `value` in the agreed display notation |
| `rejected` | `phase` and a stable `error` code. Both program streams must be empty. |
| `failed` | `type` and a stable `error` code. Retain all earlier writes. |

Return exit code zero for a well-formed observation of any of these three
outcomes. Process errors, malformed replies, mismatches and timeouts fail
the check. The protocol is tooling for the book. Chapter 1 proposes the test codes `expected-number` and
`unknown-receiver-type` in phase `check`, and `missing-value` and
`invalid-utf8` for runtime failures. Interpreter error reports are separate
from the program's streams. Check the source location of a failed `!` and
the message of a failed `expect` in the reference tests. The example
protocol checks the failure code only.
