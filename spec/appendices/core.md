# Appendix A. HULK Core {.unnumbered}

HULK Core is a pure functional language. A program declares data and functions and evaluates one expression. If evaluation terminates, its only result is a value. All values are immutable.

This appendix is normative. Every HULK feature beyond Core is a syntactic extension whose meaning is given by translation into Core. Translation performs type inference and any additional checks required by the extension. Core checks the resulting program independently.

## Programs and types

A program consists of zero or more global declarations followed by a closed expression. The expression can refer to the declarations. There are two kinds of declaration. A data declaration names a type and its constructors. A function declaration gives a name, a complete signature and a body.

```hulk-core
data Bool = False | True
data Nat  = Z | S(Nat)

def id[A](x: A): A = x
```

These declarations supply the names used in the examples below. The notation describes the structure of Core programs. The examples are derivations of the rules, independent of the source syntax accepted by a particular compiler.

Global names are unique. All data declarations and function signatures are in scope throughout the program. Functions can call themselves or each other. Each constructor belongs to one data type and declares the types of its fields in order. A constructor with no fields, such as `Z`, is already a value.

A type is a type parameter in scope, a declared data type applied to its type arguments, or a function type with an ordered list of parameter types and a result type.

```hulk-core
T ::= A
    | D[T₁, …, Tₙ]
    | (T₁, …, Tₙ) → T
```

Only global data and function declarations introduce type parameters. Every use supplies all type arguments explicitly. Empty type argument lists are omitted. Each data declaration introduces a distinct type name. Types agree when their structure, names and corresponding type arguments agree after substitution.

The body of a generic function must have the declared result type for every choice of its type arguments. For example, `id[Bool]` has type `(Bool) → Bool`. The expression `id[Bool](True)` returns `True`. The expression `id[Bool](Z)` is ill-typed because the parameter requires `Bool` and `Z` has type `Nat`.

## Expressions and evaluation

Core has five forms of expression. The checker verifies the final expression, every function body and every branch before evaluation, including those that will never run.

```hulk-core
Reference      x  or  f[A]
Abstraction    λ(x: A): B ⇒ e
Application    e(u)
Construction   C[A](u)
Selection      match e { C(x) ⇒ u ... }
```

The notation shows one parameter, argument or field for brevity. Each list may have zero or more entries. Names in a parameter list are distinct. A type parameter is in scope throughout its declaration. A value parameter is in scope in the body.

**Reference.** A local name denotes the value of its nearest enclosing binding. A global function reference supplies a type argument for each type parameter. Substituting these arguments into the declared signature gives the type of the function value.

**Abstraction.** A function expression declares its parameter types and result type. Its body must have that result type under the parameter bindings. Evaluating the abstraction captures the values of its free local variables. Evaluation of the body waits until application.

**Application.** The callee must have a function type. The number and types of the arguments must agree with the parameters in order. Evaluation proceeds strictly, first the callee and then each argument once from left to right. The body runs with the parameters bound to those values in the function’s lexical environment. The application has the declared result type.

**Construction.** A constructor takes the type arguments of its data type. The number and types of its fields must agree with the declaration after substitution. Each field expression is evaluated once from left to right. The result contains the constructor and the field values.

**Selection.** The subject of a `match` must have a data type. Exactly one branch covers each constructor. Each branch binds one distinct local name per field with its type after substitution. All branches must have the same result type. Evaluation computes the subject once, binds its fields in the matching branch and evaluates only that branch.

```hulk-core
def twice[A](f: (A) → A, x: A): A = f(f(x))

twice[Bool](
    λ(b: Bool): Bool ⇒ match b {
        False ⇒ True
        True  ⇒ False
    },
    True
)
```

The abstraction has type `(Bool) → Bool`. Both branches return a `Bool`. The inner application produces `False` and the outer one produces `True`. Removing either branch leaves a constructor uncovered, so the checker rejects the program.

## Recursion and translation

Recursion uses ordinary function references and applications. A recursive call must satisfy the declared signature just as any other call does. Type checking allows divergence. For instance, `def loop(): Bool = loop()` is well typed, and the expression `loop()` never returns.

The data declaration for `Nat` represents zero by `Z` and the successor of a natural number by `S`. Addition can be defined entirely by selection and recursion.

```hulk-core
def add(x: Nat, y: Nat): Nat =
    match x {
        Z    ⇒ y
        S(k) ⇒ S(add(k, y))
    }

add(S(S(Z)), S(Z))
```

In the first branch, `y` has type `Nat`. In the second, the field `k` has type `Nat`, so the recursive call returns a `Nat` and the constructor accepts it. Each step below combines a call with the selection of its branch.

```hulk-core
  add(S(S(Z)), S(Z))
→ S(add(S(Z), S(Z)))
→ S(S(add(Z, S(Z))))
→ S(S(S(Z)))
```

The result represents three. This example defines its own representation of natural numbers. The five expression forms include no primitive numeric literal or arithmetic operator.

**Translation contract.** An extension defines its source forms, its checks and a translation for each accepted use. The translation must produce a well-typed Core program with all type arguments and signatures explicit. A source error in the extension is reported at translation time. The Core checker needs only the declarations and expressions defined here.

For example, a local binding `let x = a in b` can translate to an application. The translation determines a type `A` for the initializer and a type `B` for the body. If their translations are `u` and `v`, the Core expression is

```hulk-core
(λ(x: A): B ⇒ v)(u)
```

The parameter binds occurrences of `x` in `v` only. A reference to an outer `x` in `u` keeps its original meaning. Strict application evaluates `u` once even when `v` ignores `x`. If `u` diverges, evaluation never reaches `v`.

For `u = Z` and `v = S(x)`, both types are `Nat`. The resulting expression `(λ(x: Nat): Nat ⇒ S(x))(Z)` returns `S(Z)`.
