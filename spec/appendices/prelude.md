# Appendix B. The Prelude and the execution model {.unnumbered}

Consider a program that prints a prompt and then reads a line. If input ends, the prompt is already visible. How can the pure language of Appendix A describe that sequence? It can produce a value that tells an executor to write the prompt and supplies a function to compute the next request.

This appendix is normative. The Prelude supplies the initial environment for translated programs. Core checks ordinary declarations in that environment under the rules of Appendix A. Only the executor interacts with the outside world.

## Native bindings

The linker supplies opaque data types, typed constants and functions with complete signatures. The following notation describes part of that environment. The word `native` marks a binding supplied by the implementation. It introduces no new Core syntax.

```hulk-core
native data Number
native data String

native def add(x: Number, y: Number): Number
native def div(x: Number, y: Number): Number
native def pow(x: Number, y: Number): Number
native def eqNumber(x: Number, y: Number): Boolean
native def concat(x: String, y: String): String
native def showNumber(x: Number): String

data Boolean = False | True
data Unit = MkUnit
data Option[A] = None | Some(A)
```

A numeral or quoted string in a derivation abbreviates a reference to a constant of the corresponding type. `Number` represents IEEE 754 binary64 values. `String` represents sequences of Unicode scalar values. Opaque types have no constructors or selection branches available to a program. Their values can be passed to functions and stored in ordinary data.

Every native function must be pure, deterministic and total on its declared domain. The implementation is responsible for these properties and for agreement with the signature. For example, `div(1, 0)` returns positive infinity. An operation that can fail must represent failure in its result type. A function that reads from a terminal cannot satisfy this contract.

## Requests and continuations

A translated program with result type `A` supplies the executor with an `IO[A]` value. A computation that needs no interaction returns `Done[A](x)`. A standalone Core expression can still have any type.

```hulk-core
data Channel = Stdout | Stderr
data IO[A] =
    Done(A)
  | Read((Option[String]) → IO[A])
  | Write(Channel, String, () → IO[A])
  | Fail(String)
```

The executor examines one constructor at a time.

- `Done(x)` finishes with value `x` without displaying it.
- `Read(k)` reads one line and applies `k` once to `Some[String](line)`, or to `None[String]` at end of input. It removes only the terminating LF or CRLF. A blank line gives an empty string. A final unterminated line is returned once.
- `Write(c, s, k)` writes `s` followed by a newline to channel `c`, then calls `k()` once.
- `Fail(s)` stops with runtime error `s`. Earlier output remains visible.

The executor continues with the value returned by each call. The last field of `Write` is a function because Core evaluates constructor fields strictly. Even if the next computation diverges, the executor writes the current line first.

## Sequencing

Two ordinary Core functions suffice to return a value and to pass a result to the next computation.

```hulk-core
def pure[A](x: A): IO[A] = Done[A](x)

def bind[A, B](m: IO[A], f: (A) → IO[B]): IO[B] =
    match m {
        Done(x) ⇒ f(x)
        Fail(s) ⇒ Fail[B](s)
        Read(k) ⇒ Read[B](
            λ(line: Option[String]): IO[B] ⇒
                bind[A, B](k(line), f)
        )
        Write(c, s, k) ⇒ Write[B](
            c, s,
            λ(): IO[B] ⇒ bind[A, B](k(), f)
        )
    }
```

Translation sequences required operands once in source order. In `bind(m, f)`, only a successful result reaches `f`. Each pending request keeps its place and receives a new continuation. A block can ignore an earlier result by giving the continuation an unused parameter.

For example, the following value describes a prompt followed by an echo of the line extracted with postfix `!`.

```hulk-core
Write[Unit](Stdout, "Name?",
    λ(): IO[Unit] ⇒ Read[Unit](
        λ(line: Option[String]): IO[Unit] ⇒
            match line {
                None ⇒ Fail[Unit]("Unexpected end of input")
                Some(s) ⇒ Write[Unit](Stdout, s,
                    λ(): IO[Unit] ⇒ Done[Unit](MkUnit))
            }
    )
)
```

With input `Ada`, the executor writes two lines, `Name?` and `Ada`, and returns `MkUnit`, displayed as `()`. With empty input it writes only the prompt before failing. The selection implements the explicit extraction. Reading `None` alone succeeds.

For `debug(80 + 91)`, the executor writes `80 + 91 = 171` to standard error and returns 171. The translator retains the source text and binds the result once, using `bind` when the argument requests input.

```hulk-core
(λ(x: Number): IO[Number] ⇒
    Write[Number](Stderr, concat("80 + 91 = ", showNumber(x)),
        λ(): IO[Number] ⇒ Done[Number](x))
)(add(80, 91))
```
