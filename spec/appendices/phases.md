# Appendix C. Compiler phases and intermediate representations {.unnumbered}

Consider `print(80 + 91) / 2`. A reader can ask three separate questions. How did the parser group the expression? Which declaration does `print` name? Why does the division fail? Each answer first becomes available at a different phase. A reader must be able to inspect the first two answers even though the third prevents execution.

This appendix specifies a target interface for the reference compiler. Appendices A and B govern the language. The current chapter 1 frontend supports `check` and `run`. Phase inspection is planned.

## Stopping at a phase

```bash
hulk compile example.hulk --until parser
hulk compile example.hulk --until typecheck
```

The compiler stops at the requested phase or the first failure. It writes one JSON document to standard output, including any diagnostics. Success exits with status 0 and failure with status 1.

The lexer receives the source and settings. Each subsequent phase consumes the preceding result, which must carry every fact needed next, including the applicable rules and Prelude version. Only execution also receives program input. Each phase has a distinct result type in memory and a corresponding JSON representation.

**1.** `lexer` produces ordered tokens. Each carries its kind, exact spelling, source span and decoded value where applicable. A numeric token preserves enough information to choose a type later. An end token marks the end of the source.

**2.** `parser` groups tokens into a syntax tree. Nodes identify their children in source order, the whole expression and the particular token responsible for a diagnostic. An annotation is still syntax. For the opening example, the root is division and its left operand is a call.

**3.** `resolve` assigns an identity to each declaration and connects each use to its declaration. The result records scopes, mutability, visibility and the origin of built-ins. An overloaded name may denote a set of candidates pending type information. Undeclared names are diagnosed here.

**4.** `typecheck` records the source type of each expression, checks annotations and constraints, and identifies the operation, conversions and evidence required at each use. It checks every branch. In the example, `print` returns `Unit`, so the division fails here. The program writes nothing.

**5.** `lower` translates the checked tree to the declarations and five expression forms of Appendix A. Its result includes the entry expression, explicit types, generated declarations, constants, origins and links to the Prelude. A translated source program has an entry of type `IO[A]`.

**6.** `corecheck` independently checks that program and records the verified type of each Core expression, including the entry. A disagreement with the translation is a compiler error. Source annotations cannot exempt a generated term from checking.

**7.** `evaluate` computes the entry value without touching any device. For `print(80 + 91)`, the value describes a write of `171` and a continuation. Nothing has appeared on the terminal yet.

**8.** `execute` interprets the requests from Appendix B. Its document records the returned value and type or runtime failure, the input consumed, and the text written to each channel. It preserves earlier writes on failure. Inspection captures program output inside the document. Ordinary `run` sends it to the actual channels.

## What crosses a boundary

Here is a complete example of the inspection envelope for a file containing just the digit `2`. The two offsets delimit a half-open range of UTF-8 bytes.

```json
{
  "version": 1,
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

The version identifies the representation. A document carries any settings that differ from its version's defaults. A consumer rejects incompatible versions, malformed references and missing required information. A diagnostic names its phase, code, message and primary span. It may also cite related spans. Static failure sets `result` to `null`. Execution failure retains its observations.

Node and symbol identities are deterministic within a compilation. A reference names an identity in the document. A transformed node records its source origin, including the call site for generated syntax. The original source supports diagnostics and `debug`. Later phases must be able to use earlier decisions without parsing the source again.

For example, consider `let x = 2, x = x + 3 in x * x`. The resolver introduces each name after resolving its initializer. The following excerpt shows the two declarations and the three uses. Both declarations have the same spelling.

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

The type checker can now attach types to the two identities. The translator can generate a different parameter for each binding without searching for another occurrence of the string `x`.

The same principle applies to runtime values. A closure needs a reference to its code and the values it captured. An evaluation document must carry the reachable checked code and environments, with shared entries represented by identifiers. Native operations have symbolic names and a versioned binding. Machine addresses have no meaning in another process. Binary64 values must survive a round trip, including signed zero, infinities and NaN. A tagged hexadecimal bit pattern can represent every such value in JSON.

**Independence test.** Serialize a phase result, discard the producing compiler's working state, decode the document and run the next phase. Compare its result and diagnostics with those obtained directly in memory. For execution, supply the same input and compare the observations. For example, stopping at `evaluate` on `readLine()!` must leave the line unread. After decoding, execution must read it exactly once.

## Where extensions enter

This section is a design discussion. It leaves extension registration, ordering and the authority of extension code open. The question for each feature is which phase first has enough information to act, and when the feature can disappear into existing constructs.

**Syntax.** A macro over existing tokens might expand after parsing. If it emits ordinary syntax, resolution and checking can proceed as usual. A new delimiter may require lexer support. A new precedence rule belongs in the parser. A temporary introduced by an expansion needs a fresh identity so that it cannot capture a caller's name.

**Protocols.** Consider a structural protocol that requires a method. The resolver can identify the protocol and the names in its declaration. Only the type checker can compare the required signature with the receiver's public methods. It could record the selected methods so that lowering can build a value containing ordinary Core functions.

**Interfaces.** A nominal constraint requires an explicit implementation. The resolver can collect visible implementations. The type checker can reject overlaps and record which implementation satisfies each use. Lowering could pass the chosen operations as explicit arguments. In both examples, the Core checker would see ordinary functions and data.

**A macro that depends on types.** In `for (x in xs) print(x)`, the body needs a binding for `x` before the compiler knows how to traverse `xs`. One possibility is to introduce the binding during resolution, record the traversal and element type during checking, and expand the loop during lowering. This avoids assigning a single expansion time to every macro.

A useful test for this proposal is to add a check that rejects a program without changing any accepted program. Only the phase that has the required facts should need a new rule. A transformation that introduces bindings or changes a type has a stronger obligation. It must establish the affected facts again before handing the result on. No extension may waive Core checking.

Three questions remain. How does an extension declare the facts it needs and the annotations it produces? If two extensions rewrite the same node, who determines their order or reports a conflict? When a rewrite invalidates an earlier decision, which part of the tree must the compiler check again?
