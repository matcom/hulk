# HULK

On the long-lived `language-spec` branch, the English guide and reference
lives in `spec/`. The compiler construction book is a separate project.
Read the relevant procedure before writing or reviewing either book.

```bash
grep -m1 -H '^when:' know-how/*.md
```

Start with the [chapter workflow](know-how/developing-a-hulk-chapter.md).
Agree on the language before writing prose or implementing features.
The Rust reference interpreter lives in `reference/`, separate from
the compiler course's generated sources. Use `make spec` to publish the
guide and `make chapter N=1` to check a chapter and the earlier examples.
See [spec/README.md](spec/README.md) for the example format and tools.
Run the [three-role review](know-how/reviewing-the-language-specification.md)
on both editions before closing a chapter. Push completed chapters directly
to `origin/language-spec`.
