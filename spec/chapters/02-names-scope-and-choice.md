# Names, scope and choice {#chap-names-scope-and-choice}

## Local bindings {#sec-local-bindings .outline}

Initializers, lexical scope, environments and capture-free substitution.

## Sequential bindings {#sec-sequential-bindings .outline}

Left-to-right dependencies, shadowing and nested bindings.

## Blocks and sequencing {#sec-blocks-and-sequencing}

How can a program print two lines if it has only one entry expression?

```hulk
{
    print("Hello");
    print("world")
}
```

The braces enclose a sequence of expressions called a *block*. The block is itself an expression, so the entire block can serve as the entry expression of a program. Running the program above produces the following output.

```text
Hello
world
```

HULK evaluates the expressions in a block once each, in the order in which they appear. If an expression fails or does not terminate, execution never reaches the remaining expressions.

The type of a nonempty block is the type of its last expression. If evaluation reaches the end of the block, the value of that expression is the value of the block. The values of the preceding expressions are discarded. Their effects are preserved.

Consider the following program.

```hulk
print({
    print("Computing the answer");
    40 + 2;
})
```

What does the outer call to `print` receive? The inner call writes the first line and returns the single value of type `Unit`. The block discards this value and evaluates `40 + 2`. The outer call receives 42, so the output is

```text
Computing the answer
42
```

Notice the semicolon after `40 + 2`. A semicolon is required between consecutive expressions. A single semicolon may also follow the last expression. Adding or removing this trailing semicolon leaves the type, value and effects of the block unchanged.

| Block | Meaning |
| --- | --- |
| `{ 42 }` and `{ 42; }` | Both evaluate to 42. |
| `{ 1; 42 }` and `{ 1; 42; }` | Both discard 1 and evaluate to 42. |
| `{ 1 42 }` | Invalid. The separator is missing. |
| `{ 1;; 42 }` and `{ 42;; }` | Invalid. A semicolon cannot stand for an expression. |

An empty block `{}` has type `Unit` and evaluates to its only value. Since there is no expression to follow, `{;}` is invalid.

## Conditions and short circuits {#sec-conditions-and-short-circuits .outline}

Branches, negation, conjunction, disjunction and skipped effects.

## Types across branches {#sec-types-across-branches .outline}

Expected types, compatible branches, non-returning expressions and type errors.
