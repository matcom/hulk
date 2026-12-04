# Preface {.unnumbered}

A compiler takes a program that expresses an idea in one language and produces a program that expresses the same idea in another. How do you keep the idea intact when the two languages give you very different operations? This book answers that question by building a compiler for HULK.

You should be comfortable with functions, recursion, lists, and trees. We introduce the language theory as we need it. At each question, try to predict the result or trace the next step before reading on.

## The three parts

**Part I, The Frontend**, develops HULK one feature at a time. We start with the characters in a source file and end with a Python evaluator that runs HULK by walking its abstract syntax tree. Python lets us spend this part on recognition, structure, names, types, and the behavior of the language.

**Part II, The Backend**, starts with the programs that already run in Part I. We translate their analyzed trees into BANNER, a three-address intermediate language, and execute binary BANNER in a Rust virtual machine. Rust is useful here because the implementation gives us direct control over how we represent instructions, frames, and objects. The evaluator from Part I gives us a second way to check the behavior of the programs we compile.

**Part III, Reference**, collects the rules of HULK and BANNER. Read a reference section when you need to settle what a construct means or what an instruction promises. The first chapter shows where those rules enter the compiler.

## Reading and running the book

The book contains the compiler's implementation and produces both the web book and the PDF. Visible blocks explain how the compiler works. Supporting blocks can prepare examples and check results without appearing on the page.

Use the [checkout instructions](README.md) to set up Scriptorium and the HULK highlighter. From the repository root, extract the lexer to `build/opening/lexer.py` and check the opening. Edit the chapter to change the generated code.

```bash
scriptorium tangle book/02-where-does-a-token-end.md -d build/opening
python book/check_pilot.py
```
