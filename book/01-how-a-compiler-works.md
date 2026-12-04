# How a Compiler Works

What goes into a compiler, and what comes out? A program goes in and another program comes out. If we run them under their respective execution models, we expect the same observable behavior. Their names, instructions, and memory layouts can differ.

<img src="figures/mountain.svg" alt="The compilation mountain from the MATCOM compiler construction course." style="width: 74%; height: auto; display: block; margin: auto;">

The mountain gives us a way to think about the trip. On the way up, we recover the structure and meaning of what the programmer wrote. On the way down, we express that meaning using the operations available to the target. Let's open the compiler and see what it has to carry from one side to the other.

Consider a program that chooses a number and prints it. Predict what it prints. Then ask what the compiler has to establish before it can translate the program.

```hulk
let a = 0 in print(if (a <= 0) 10 else 20);
```

## From characters to tokens

The source arrives as characters. We see a name, a comparison, and two numbers. The compiler initially sees individual letters, digits, punctuation, and spaces. How should it group the two characters in `<=`?

The **lexer** produces tokens. It groups `<=` as one comparison operator, groups `10` as one number, and records where each begins. Spaces can separate tokens without becoming tokens themselves. An unrecognized character is a lexical error. [Where Does a Token End?](#where-does-a-token-end) works through that choice one character at a time.

## From tokens to a tree

The tokens tell us that `if`, `(`, and `a` occur in that order. We still need to know where the condition ends and which expressions belong to its two branches. The **parser** determines that structure using the grammar of HULK. A missing closing parenthesis is a syntax error.

The parser builds an **abstract syntax tree**, or AST. It keeps a binding for `a`, a call to `print`, and an `if` node with a condition and two branches. It can leave out the punctuation that already served its purpose. The Part I chapters on parsing and expressions show how to build those trees and how precedence affects their shape.

## Which rules depend on context?

Replace the use of `a` in the comparison with `b`. The shape of the tree stays the same. To find the error, we have to look elsewhere in the program and ask whether there is a binding named `b`. If we replace the comparison with the number `0`, we have a different problem. The condition must have type `Boolean`.

The **semantic analyzer** resolves names, checks how they are used, and checks or infers types. Its result tells later stages which declaration each name refers to and, where needed, what type an expression has. The Part I chapters on bindings and type checking develop those rules.

## One tree, two ways to run the program

We can walk the analyzed tree and run the program directly. Bind `a` to zero, evaluate the comparison, and select the branch that yields `10`. The evaluator passes that value to `print`. The Part I chapters add this ability as each new feature enters HULK.

We can also turn the tree into a new program. The **code generator** works out which values need locations and what instructions compute them. A conditional becomes a comparison and a jump. Both branches leave a result in a location that the following call can read. The Part II chapters on expressions and control flow show how those decisions become BANNER instructions. A later transformation can simplify instructions when it preserves the program's observable behavior.

The **virtual machine** runs those instructions. It stores values, follows jumps, and handles calls. As our programs begin to use objects, the VM also needs a representation for objects in memory and a way to choose the right method. Part II develops those mechanisms using programs we can already run with the evaluator.

For now, return to the bottom of the mountain. The input is still characters. Can we tell where a token ends even when the programmer uses no spaces?
