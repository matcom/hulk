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

Here is the complete token sequence for the source line. Within each row, token kinds, spellings, and starting columns line up in order. The rows wrap a single stream. Columns start at 1.

| Token kinds | Source spellings | Starting columns |
| --- | --- | --- |
| keyword, name, operator, number, keyword | `let`, `a`, `=`, `0`, `in` | 1, 5, 7, 9, 11 |
| name, punctuation, keyword, punctuation | `print`, `(`, `if`, `(` | 14, 19, 20, 23 |
| name, operator, number, punctuation | `a`, `<=`, `0`, `)` | 24, 26, 29, 30 |
| number, keyword, number, punctuation, punctuation | `10`, `else`, `20`, `)`, `;` | 32, 35, 40, 42, 43 |

The two occurrences of `a` have the same kind and spelling. At column 5 the name introduces a binding, and at column 24 it reads a value. The lexer hands both tokens to the parser in the same form. Their surroundings determine how the parser uses them. Likewise, `print` is a name in the token stream. Its role as a built-in function matters when we resolve the call.

## From tokens to a tree

The tokens tell us that `if`, `(`, and `a` occur in that order. We still need to know where the condition ends and which expressions belong to its two branches. The **parser** determines that structure using the grammar of HULK. A missing closing parenthesis is a syntax error.

The parser builds an **abstract syntax tree**, or AST. It keeps a binding for `a`, a call to `print`, and an `if` node with a condition and two branches. It can leave out the punctuation that already served its purpose. The Part I chapters on parsing and expressions show how to build those trees and how precedence affects their shape.

<img src="figures/compiler-ast.svg" alt="The let expression declares a and initializes it to 0. Its body calls print with an if expression. The if compares a with 0 and yields 10 or 20. Both occurrences marked A refer to the declaration." style="width: 100%; max-width: 460px; height: auto; display: block; margin: auto;">

Follow the parentheses in the source line. The one at column 30 closes the condition, while the one at column 42 closes the argument list. In the tree, the entire `if` is a single argument to `print`. The two numbers in the branches are children of the `if`, and the operands of `<=` belong to a separate child, the condition. The edges record these relationships without the parentheses. This diagram also carries the binding mark added during semantic analysis.

The tree is a representation shared by the compiler's stages. The parser supplies it, the semantic analyzer can annotate it, and the evaluator and generator can each traverse it. For instance, each can ask an `if` node for its condition without counting parentheses or scanning ahead to find an `else`. Keeping source positions on nodes still lets a later diagnostic point back to the original text.

## Which rules depend on context?

Replace the use of `a` in the comparison with `b`. The shape of the tree stays the same. To find the error, we have to look elsewhere in the program and ask whether there is a binding named `b`. If we replace the comparison with the number `0`, we have a different problem. The condition must have type `Boolean`.

The **semantic analyzer** resolves names, checks how they are used, and checks or infers types. Its result tells later stages which declaration each name refers to and, where needed, what type an expression has. The Part I chapters on bindings and type checking develop those rules.

The semantic analyzer visits the initializer of the `let` in the surrounding scope. It then extends that scope with the declaration of `a` for the body. When it reaches the comparison, it looks up the name and attaches a reference to that declaration. The matching marks *A* in the tree show the result. If an enclosing scope also declared an `a`, the mark would still point to the inner declaration shown here.

Both operands of `<=` have type `Number`, so the comparison produces a `Boolean`, as required by the `if`. Each branch produces a `Number`, so the conditional itself has type `Number`. The analyzer checks both branches. The branch the program will actually evaluate is a question about execution. We are near the top of the mountain now, with the structure, bindings, and types available to guide either execution or translation.

## One tree, two ways to run the program

We can walk the analyzed tree and run the program directly. Bind `a` to zero, evaluate the comparison, and select the branch that yields `10`. The evaluator passes that value to `print`. The Part I chapters add this ability as each new feature enters HULK.

On the way down the mountain, the **code generator** expresses the same choices as instructions. A tree edge can tell an evaluator which child to visit. An instruction sequence needs a test and a way to jump to the selected branch. It also needs a place for that branch to put the argument to `print`.

<img src="figures/compiler-flow.svg" alt="Schematic translation. Set a to 0 and test a less than or equal to 0. The true path writes 10 to result and the false path writes 20. Both paths join before print reads result." style="width: 100%; max-width: 380px; height: auto; display: block; margin: auto;">

This is a schematic translation. The boxes group operations and the arrows show where execution can go next. The temporary `result` represents storage reserved by the translation. Each branch writes that same temporary, and both branch exits go to the join. The call after the join can read the temporary because every path reaching it has written a value there. The Part II chapters on expressions and control flow show how these choices become BANNER instructions.

Before following the arrows, predict which branch writes to `result` and what the call reads. With `a` initialized to zero, `0 <= 0` is true. Execution takes the left path, writes `10`, and jumps to the join. The write of `20` is on the other path, so the value stays `10` until the call reads it. Now change only the initializer to `1`. Trace the false path and check that the call still has an argument, this time `20`. If that path skipped its write, reaching the join would no longer guarantee a value for the call.

The diagram also makes a possible optimization visible. Here the compiler can determine the comparison's outcome from the constant initializer. It could simplify the code to a call with the selected constant argument, preserving the output. The general translation with the two paths still works when the condition depends on a value known only during execution.

The **virtual machine** runs those instructions. It stores values, follows jumps, and handles calls. As our programs begin to use objects, the VM also needs a representation for objects in memory and a way to choose the right method. Part II develops those mechanisms using programs we can already run with the evaluator.

For now, return to the bottom of the mountain. The input is still characters. Can we tell where a token ends even when the programmer uses no spaces?
