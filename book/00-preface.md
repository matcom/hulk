# Preface {.unnumbered}

A compiler translates a program from one language into another. How do you preserve the program's behavior when the two languages give you different operations? This book answers that question by building a compiler for HULK.

You should be comfortable with functions, recursion, lists, and trees. We introduce the language theory as we need it.

When a chapter poses a question, predict the result, then trace the example by hand. Use the diagrams to track what changes at each step. Then inspect the implementation or try writing it yourself. Use the worked variants to see how a change in the input affects your trace.

## The three parts

**Part I, The Frontend**, develops HULK one feature at a time. We start with the characters in a source file and end with a Python evaluator that runs HULK by walking its abstract syntax tree. Python lets us spend this part on recognition, structure, names, types, and the behavior of the language.

**Part II, The Backend**, starts with the programs that already run in Part I. We translate their analyzed trees into BANNER, a three-address intermediate language, and execute binary BANNER in a Rust virtual machine. Rust is useful here because the implementation gives us direct control over how we represent instructions, frames, and objects. The evaluator from Part I gives us a second way to check the behavior of the programs we compile.

**Part III, Reference**, collects the rules of HULK and BANNER. Read a reference section when you need to settle what a construct means or what an instruction promises. The first chapter shows where those rules enter the compiler.

## Reading and running the book

The chapters are the source of the compiler implementation, and Scriptorium renders them as a web book and a PDF. Tangling extracts and assembles code fragments into source files. Supporting blocks can prepare examples and check results without appearing on the page.

Use the [checkout instructions](README.md) to set up Scriptorium and the HULK highlighter. From the repository root, extract the lexer to `build/opening/lexer.py` and check the opening. To change the lexer, edit the chapter and tangle it again.

```bash
scriptorium tangle book/02-where-does-a-token-end.md -d build/opening
python book/check_pilot.py
```
