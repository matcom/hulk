---
when: outlining, writing, or reviewing a HULK compiler book chapter, lecture, or exercise
---

# Teaching compiler construction with HULK

## Programming HULK

The language reference in `spec/` uses declarative prose throughout, including the preface and appendices. Each chapter and appendix opens with the general rule or definition. Examples follow the rule and show its consequences. The preface states guarantees in terms of observable behavior. In both rendered editions, check openings, headings and prose for instructions to the reader, rhetorical questions and tutorial narration. Questions inside program strings are part of the example.

## Compiler construction course

Build the course around a compiler the reader extends. Introduce each formal tool at the point where it solves a problem the reader can already describe. Use the same small program to connect the problem, the formal model, the algorithm, and the implementation.

## From a concrete problem to an implementation

1. **Start with a program and a decision.** Show the input, what should happen, and the specific choice the compiler must make. For a lexer, ask where the current token ends when two token patterns share a prefix. Let the reader try an answer.
2. **Trace the simplest approach.** Walk through the input by hand. Keep the relevant state visible: consumed input, the parser stack, a scope, an AST, or a call frame. Change the example just enough to expose what the approach cannot decide.
3. **Derive the formal tool.** Name the property the trace exposes and show why it holds. For shift-reduce parsing, ask whether the current stack can still lead to a reduction. Define handles and viable prefixes before using their regularity to motivate an automaton.
4. **Generalize the same example into code.** Show what state the algorithm keeps and what each step preserves. In code generation, translate one concrete `let` first. Replace its initializer with an arbitrary expression, then separate that expression's locals, instructions, and result. The translation rule should make the order of the recursive calls apparent.
5. **Give the reader a variant to solve.** Ask for a prediction, a trace, or an implementation change. Use a case that distinguishes two plausible answers, such as a changed precedence, a shadowed name, or an overridden method. Run the example and its variant through the implementation from the chapter.

Write in direct English. Ask short questions at genuine decision points, and use the worked example to answer them. Introduce formal notation when it lets the reader state something more precisely than the trace alone. Carry the example through the notation and into code. Show tests and diagnostics as feedback the reader can use to explain what happened.

## Apply the sequence to the book

- **Part I — Frontend in Python.** Each new HULK feature reaches the tree-walking evaluator. Show what it changes in the tokens or grammar, the AST, the semantic rules, and the execution, wherever those components are affected. Close with a runnable program or a diagnostic the reader can explain.
- **Part II — Backend in Rust.** Reuse programs from Part I. Ask what BANNER needs to preserve behavior the reader has already observed. Show the temporaries, labels, frame slots, or object layout that answer the question. Check the compiled program against the expected result and the Python evaluator.
- **Part III — HULK and BANNER reference.** State the rules precisely and link worked chapters to the rules they implement. Keep their examples consistent with the executable corpus.

Write the compiler's implementation in the chapters. Generate the Python and Rust files with `scriptorium tangle` and run the resulting code in the book checks. Write the prose and worked examples in English. Use the shared HULK syntax highlighting rules for HULK examples.

## Examples from the existing course

- [Regular expressions](https://github.com/matcom/compilers/blob/main/slides/03-regex.qmd) starts with the possibility of an LL grammar for tokens and traces tokenization by hand before developing the recognizer.
- [Bottom-up parsing](https://github.com/matcom/compilers/blob/main/slides/07-lr-parsing.qmd) starts with a shift-reduce trace and uses the next-action question to motivate handles and viable prefixes.
- [Semantic analysis](https://github.com/matcom/compilers/blob/main/slides/10-semantic.qmd) draws the derivation tree for `2 * (3 + 5)`, removes unnecessary nodes, and moves operators to the root of their subtrees to obtain an AST.
- [Intermediate code](https://github.com/matcom/compilers/blob/main/slides/14-il.qmd) and the [code generation chapter](https://github.com/matcom/compilers/blob/main/content/chap7.qmd) turn a concrete `let` translation into a template for an arbitrary initializer.
