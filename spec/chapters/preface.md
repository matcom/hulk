# Preface {.unnumbered}

HULK lets you choose the guarantees a calculation needs. To report a class average, you can round the result. To count the students, you want an exact integer. If the class is empty, the program must account for the missing average.

The choice belongs in the types and operations of the program. These principles govern the design of HULK, including features introduced later in this book.

## Safety by default

A well-typed program can stop with a language error only where the programmer explicitly allows it. An operation with a precondition must report failure as a value, require evidence that the precondition holds, or provide an explicit way to request termination on failure.

This guarantee concerns failures defined by the language. It does not guarantee termination, sufficient memory or the availability of an external device.

## Choose the arithmetic

Ordinary calculations use `Number`, with IEEE 754 rounding, signed zeros, infinities and `NaN`. These are values with defined behavior. The type alone gives no guarantee that a result is finite or exact.

Choose `Int` for arbitrary-precision integers, `Nat` for nonnegative integers and `Rational` for exact fractions. An integer literal can take its type from context. Converting an existing value between numeric types requires an explicit operation. The choice to accept rounding is visible where the conversion occurs.

## Make failure visible

Use `Option<T>` when a value may be absent and `Result<T, E>` when the caller needs a value or a reason for failure. The caller can handle the alternative, propagate it or explicitly request that execution stop on failure with `!`.

The operand types determine which operations need a check. Adding two integers always produces an integer. Subtracting two natural numbers can give a negative result. Integer division needs a nonzero divisor. In each case the type of the operation records what the caller must handle.

## Prove a precondition once

A function can require a nonzero divisor in its contract. The caller must then establish that fact. Inside the function, division can use the evidence directly. A test in the program, such as a loop condition, can supply the same evidence for as long as it remains valid.

Contracts and refined types let programmers ask for stronger guarantees. The compiler must check the evidence. If it cannot establish a required fact, it reports the missing proof. It can defer a proof obligation to a runtime check only at the programmer’s explicit request. The meaning and type of a program must never depend on how long a proof search runs.
