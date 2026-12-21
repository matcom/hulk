---
when: reviewing a HULK reference compiler change, closing a chapter implementation or verifying fixes after a compiler review
---

# Reviewing the HULK reference compiler

Give two independent reviewers the same commit once the chapter examples
and Rust tests pass. One reviews language semantics and compiler mechanisms.
The other reviews Rust engineering. Run the book's reader reviews separately.
Compiler reviewers can inspect the code, tests and specification.

## Prepare the review

Record the PR, base and candidate SHAs, chapter, issue criteria, supported
subset and documented deferrals. Check that the candidate matches the PR.
Build from that revision and identify the binary and book adapter being
tested. Use isolated build directories when comparing revisions.

Send each fresh reviewer the common brief and exactly one role below.
Include paths to the checkout, [language specification](../spec.html),
[compiler contract](../reference/README.md) and chapter. Withhold the other
reviewer's findings and the author's expected verdict. Collect both reports
before discussing them.

## Common brief

Work read-only. Check the revision before and after the review. Read the
diff against the base and trace the changed behavior through its callers.
Use temporary files for probes. Keep review results local. On a second pass,
also compare the previous candidate and exercise each reported failure.

Derive expected outcomes independently before running the implementation.
Exercise the actual CLI and the private book adapter. Include combinations
absent from the author's tests. A process crash, timeout or malformed response
is a tool failure, distinct from a HULK rejection or runtime failure.

Return an approve or request-changes verdict for your role. Rank findings
by consequence. For each, give the file and line, rule or invariant, minimal
reproduction, expected and actual behavior, impact, smallest repair and
regression test. Distinguish observed defects, design risks, open language
decisions and deliberately deferred features. Name what to preserve, what
you tested and what remains unverified. A clean verdict is valid.

## Language and compiler reviewer

Follow a program from tokens through parsing, static checking and the
verified tree to execution. Check each phase's assumptions about its input.
Use the agreed rules in the specification to judge supported constructs.
Flag conflicts with the chapter or implementation. Keep provisional syntax
and features outside the agreed slice separate.

- Cross operators with ordered pairs of supported types. Predict acceptance,
  inferred type, value and effects independently of the checker's tables.
  For example, two calls to `readLine()` at EOF compare equal, a blank line
  differs from EOF, and ordering two options is invalid.
- Separate grouping from evaluation order. Combine precedence, associativity,
  blocks and calls with observable reads and writes. Check that static errors
  leave input untouched. At runtime, verify earlier writes survive failure
  and later effects never occur.
- Read the entire `hulk compile` JSON. Check resolved operations, child order,
  arity, static types, literal values and source ranges against the program.
  Include multibyte text and distinguish the expression span from the
  operator site. Rejections must identify the phase, code and location.
  Check structured operand details where applicable.
- Compare `hulk run` with book observations. Include silent results,
  diagnostics, numeric boundaries and source spelling in `debug`.
  Exercise limits just below, at and above each boundary. Distinguish
  invalid JSON from a consumer's own depth or precision limit.

## Rust engineering reviewer

Read the implementation as the next maintainer. Identify where adding a
type, operator or builtin could silently break another phase. Check API
boundaries, ownership, exhaustive matching, duplication and naming.
Prefer a small change that makes an invariant explicit.

- Check all targets, including tests and examples, for panicking unwrap
  and expect calls. Inspect indexing, assertions, formatting macros and
  `unreachable!` separately. For each suspect path, show a reachable input
  or explain the invariant that protects it.
- Trace I/O failures through the library, public CLI and book adapter.
  Test a writer that fails only on flush, a broken pipe and a failed
  diagnostic stream. Check the process status directly. On Linux, redirect
  short and long responses to `/dev/full`. A successful buffered write can
  still lose the document on flush.
- Inspect tests for false positives. Confirm the tested binary comes from
  the candidate. Verify a known-good request before breaking its output
  channel. Confirm the checker distinguishes a failed transport from a
  correctly reported language error.

## Reconcile and verify

The coordinator reproduces significant findings on the pinned candidate,
compares each claim with the relevant rule and records a disposition.
Preserve disagreements. One confirmed defect can block integration even
when only one reviewer found it. Take unresolved language choices to the
maintainer before changing semantics or expected results.

For each confirmed bug, demonstrate a failing regression on the old revision
and a passing one on the fix. Run the affected checks from the repository root.
For a complete compiler and chapter review, use the following baseline.

```bash
# Verify Rust and execute the chapter examples before rendering both editions
cargo fmt --manifest-path reference/Cargo.toml --check &&
cargo clippy --locked --manifest-path reference/Cargo.toml --all-targets -- \
  -D warnings -D clippy::unwrap_used -D clippy::expect_used &&
cargo test --locked --manifest-path reference/Cargo.toml --all-targets &&
make -C spec book
```

After blocking fixes, repeat both independent reviews on the same new SHA.
Give each reviewer the prior reproductions and ask for fresh probes as well.
Record both verdicts, the reviewed SHA, the checks run and any remaining
risks in the PR evidence. Identify any later edits and their verification
separately. An approval applies only to the revision actually reviewed.
