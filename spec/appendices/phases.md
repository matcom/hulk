# Appendix C. Compiler phases and intermediate representations {.unnumbered}

Each phase of the HULK compiler produces a result that can be inspected independently. A failure in a later phase leaves earlier results available. For example, in `print(80 + 91) / 2`, the parser groups the expression and the resolver identifies the declaration of `print` before the type checker rejects the division.

The frontend implements the eight interpreter phases below for chapters 1 through 3. The rules for later chapters, extensions and code generation describe the planned interface. Appendices A, B and D govern the language.

## Stopping at a phase

```bash
hulk compile example.hulk --until parser > tree.json
hulk resume tree.json --until typecheck
```

The compiler stops at the requested phase or the first failure. It writes one JSON document to standard output, including any diagnostics. Success exits with status 0 and failure with status 1.

The lexer receives the source and settings. Each subsequent phase consumes the preceding result, which must carry every fact needed next, including the applicable rules and Prelude version. Only execution also receives program input. Each phase has a distinct result type in memory and a corresponding JSON representation.

**1.** `lexer` produces ordered tokens. Each carries its kind, exact spelling, source span and decoded value where applicable. A numeric token preserves the exact spelling of the numeral. An end token marks the end of the source.

**2.** `parser` groups tokens into a syntax tree. Nodes identify their children in source order, the whole expression and the particular token responsible for a diagnostic. An annotation is still syntax. For the opening example, the root is division and its left operand is a call.

**3.** `resolve` assigns an identity to each declaration and connects each use to its declaration. The result records scopes, mutability, visibility and the origin of built-ins. An overloaded name may denote a set of candidates pending type information. Undeclared names are diagnosed here.

**4.** `typecheck` records the source type of each expression, checks annotations and constraints, and identifies the operation, conversions and evidence required at each use. It checks every branch. In the example, `print` returns `Unit`, so the division fails here. The program writes nothing.

**5.** `lower` translates the checked tree to the declarations and five expression forms of Appendix A. Its result includes the entry expression, explicit types, generated declarations, constants, origins and links to the Prelude. A translated source program has an entry of type `IO[A]`.

**6.** `corecheck` independently checks that program and records the verified type of each Core expression, including the entry. A disagreement with the translation is a compiler error. Source annotations cannot exempt a generated term from checking.

**7.** `evaluate` computes the entry value without touching any device. For `print(80 + 91)`, the value describes a write of `171` and a continuation. Nothing has appeared on the terminal yet.

**8.** `execute` interprets the requests from Appendix B. Its document records the returned value and type or runtime failure, the input consumed, and the text written to each channel. It preserves earlier writes on failure. Inspection captures program output inside the document. Ordinary `run` sends it to the actual channels.

## What crosses a boundary

For a file containing only the digit `2`, the lexer produces the following JSON document. The two offsets delimit a half-open range of UTF-8 bytes.

```json
{
  "version": 8,
  "phase": "lexer",
  "source": {"file": "two.hulk", "text": "2"},
  "diagnostics": [],
  "result": {
    "tokens": [
      {"kind": "NUMBER", "lexeme": "2", "span": [0, 1],
       "value": {"digits": "2"}},
      {"kind": "EOF", "lexeme": "", "span": [1, 1]}
    ]
  }
}
```

The version identifies the representation. Version 2 introduced local declarations and references. Version 3 introduced Boolean operations and conditionals. Version 4 introduced union types, generated data declarations and concrete result types. Version 5 added writable bindings, assignments and generated state products. Version 6 introduced the numeric representation of Appendix D. Version 7 introduced recursive functions for loops. Version 8 adds range values, traversal indices and loop bindings. The frontend rejects earlier versions. A document carries any settings that differ from its version's defaults. A consumer rejects incompatible versions, malformed references and missing required information. A diagnostic names its phase, code, message and primary span. It may also cite related spans. Static failure sets `result` to `null`. Execution failure retains its observations.

Prefix `!` produces a `Not` node. Postfix `!` produces an `Extract` node. During type checking, binary `&` and `|` become `And` and `Or`. A `Conditional` records the `if` or `elif` site and three child indices in source order. The first names the Boolean condition, the second the true branch and the third the next conditional or the final `else` expression. Lowering uses Core `Match` to select the required action after evaluating the condition once.

For `if (true) 1 else "error"`, the root of `typecheck` has type `Number | String`. Nested joins flatten and remove duplicates. The `lower` result records this `source_type` and a declaration in `data` with one constructor per alternative. Core checks both injections and the entry type `IO[Number | String]`. The pending action retains the constructor. The `execute` result reports the Core result type in `type`, the union in `source_type`, `Number` in `concrete_type` and the number 1 in `value`. A failed action retains its source type and sets both `concrete_type` and `value` to `null`.

Node and symbol identities are deterministic within a compilation. A reference names an identity in the document. A transformed node records its source origin, including the call site for generated syntax. The original source supports diagnostics and `debug`. Later phases must be able to use earlier decisions without parsing the source again.

In `let x = 2, x = x + 3 in x * x`, the resolver introduces each name after resolving its initializer. The first use of `x` therefore refers to the first declaration. Both uses in the product refer to the second.

```json
{
  "symbols": [
    {"id": 0, "name": "x", "span": [4, 5], "mutable": false},
    {"id": 1, "name": "x", "span": [11, 12], "mutable": false}
  ],
  "uses": [
    {"span": [15, 16], "symbol": 0},
    {"span": [24, 25], "symbol": 1},
    {"span": [28, 29], "symbol": 1}
  ]
}
```

The excerpt groups declarations and uses for clarity. In the frontend document, each declaration occupies a `Bind` node whose `site` gives the name span. IDs count from zero in the order that initializers finish in the postorder tree. A name refers to its declaration through `Local`. A `Let` node lists the bindings followed by the body and closes their scope.

The type checker can now attach types to the two identities. The translator can generate a different parameter for each binding without searching for another occurrence of the string `x`.

In `let mut x = 0 in x := 1`, the parser records `name` and `mutable` in the declaration. The binding span starts at `mut` and the site covers `x`. The lexer recognizes `:=` as one operator. The parser records it as a right-associative `Binary` node below `|` in precedence. The resolver adds the declaration ID. The checker requires a writable `Local` on the left and records `Assign` with that ID. The right side must fit the destination type, which also types the assignment.

The translator evaluates the right side once and widens its result to the destination type if necessary. Only a successful result reaches the continuation that supplies the new local value. A generated data type `$StateN` has one constructor `$PackN`. Its first field holds the expression result and the next N fields hold updated locals in increasing ID order. A Core match binds those fields for the next action. An expression with no updates returns its value directly through IO.

A condition passes its updates to the selected arm. Both arms supply the same fields, forwarding incoming values for locals they leave alone. The code after the conditional occurs once, in the continuation of the selected action. A binding drops its own field on scope exit and forwards any updates to outer declarations. The entry therefore retains type `IO[A]` for source result type `A`.

A `While` node records the keyword site and two children, the Boolean condition and the body. The body extends through a complete expression. For a body of type `T`, the result has type `T | Unit`. Lowering generates a recursive Core function whose first argument is the last result, initially `()`. The remaining arguments carry local values. A true test passes its updates to the body, which supplies the next result and locals to the recursive call. A false test returns the last result together with any updates, including those from that test.

A `For` node records the keyword site and two children, an `Iter` header and the body. In `for (i in range(0, 3)) print(i)`, the header spans `i in range(0, 3)` and its site covers `i`. Its child is the source expression of type `Range`. The resolver visits the source before introducing the read-only declaration. Inside the body, each occurrence of that local has type `Number`. The result type joins the body type with `Unit`.

Lowering specializes the walk in Appendix D to the body and its enclosing locals. A saved `Range` contains three numeric payloads, including the default step when omitted. An `Index` contains a nonnegative integer payload. Resumption checks both representations and their types before executing the action.

Each declaration in `functions` records its name, typed inputs, result type and body in postorder. The `types` array from `corecheck` lists the types of those terms in declaration order, followed by those of the entry expression.

The same principle of stable identities applies to runtime values. A closure needs a reference to its code and the values it captured. An evaluation document must carry the reachable checked code and environments, with shared entries represented by identifiers. Native operations have symbolic names and a versioned binding. Machine addresses have no meaning in another process.

The spelling in `digits` survives through `resolve`. For the example above, `typecheck` records the operation `{"Number":{"integer":"2"}}` with type `Number`. The same representation carries numeric constants, captured values, pending actions and observations. Appendix D specifies the two canonical payloads. For example, `-0` applies negation to `{"integer":"0"}` and produces `{"binary64":"8000000000000000"}`. The compiler rejects noncanonical payloads before resuming.

**Phase independence.** A phase must produce the same result and diagnostics from a saved JSON document in a fresh process as it does from the preceding phase’s in-memory result. Execution also requires identical input. For example, stopping at `evaluate` on `readLine()!` leaves the line unread. Execution reads it exactly once, even when it starts from the saved document.

## Where extensions enter

Each extension contributes rules only to the phases that need them. In `for (x in xs) print(x)`, the scope of `x` depends on the structure of the loop. Its type depends on the elements of `xs`. The compiler can resolve the name before it knows the element type.

**Phase boundaries.** The parser recognizes the loop. The resolver binds `x` in the body and resolves `xs` in the enclosing scope. The type checker records the element type and the chosen traversal operations. The translator uses those annotations to expand the loop during `lower`. Each decision needed later travels in the phase's JSON result.

**Type constraints.** The initial extension mechanism allows constraints on existing types. The compiler retains its rules for inference, unification, subtyping and conversion. A structural protocol might require methods with particular signatures. A nominal interface might require a visible, explicit implementation. In either case `typecheck` records the selected operations as evidence. Then `lower` can pass ordinary Core functions to the translated code. Whether generic functions must declare their constraints or may have them inferred remains open.

**Translation to Core.** A syntax macro over existing tokens can expand after parsing, with fresh identities for any new temporaries. A purely static check can finish in `typecheck`. A rewrite must reestablish any facts it invalidates. By the end of `lower`, only Core declarations and expressions remain. Every translated program passes through `corecheck`. Registration and ordering of extensions remain open.

## Where code generation begins

The planned `codegen` phase takes the result of `corecheck` and a target selection. A backend implements this phase for one target. The same checked document can feed several backends or the reference interpreter.

| After `corecheck` | First step | Next step |
| --- | --- | --- |
| Interpret | `evaluate` constructs the entry action. | `execute` performs it. |
| Compile | `codegen` emits a target program. | The user can run it later. |

A backend chooses how to represent values, implement calls and connect Prelude operations to its runtime. Loops, protocols and interfaces have already become ordinary Core expressions and declarations. Stopping at `codegen` must produce a JSON document identifying the target and format and carrying the generated code, any required runtime bindings and diagnostics. Binary code needs a lossless encoding. Code generation requires no evaluation document and performs no program I/O.

Every backend must preserve the interpreter’s observable behavior for the same checked program and input. This includes the result or failure, the input consumed and the order and destination of writes. For example, generating code for `readLine()!` leaves the input untouched. With one line available, both the interpreter and the compiled program consume that line and return its contents. At end of input, the read returns `None` and the explicit extraction fails in both versions.
