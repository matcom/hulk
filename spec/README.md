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
| [01](./chapters/01-expressions-functions-and-console-io.md) | Convert a race time | Distinguish EOF, blank input and an invalid duration. |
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
