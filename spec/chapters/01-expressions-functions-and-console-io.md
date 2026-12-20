# Programming in HULK {.part #part-i}

### From console input to file reports {#intro-from-console-input-to-file-reports .outline}

[01 · Expressions, Functions and Console I/O](#chap-expressions-functions-and-console-io){.part-chapter}

[02 · Variables, Loops and Vectors](#chap-variables-loops-and-vectors){.part-chapter}

[03 · Files and Error Handling](#chap-files-and-error-handling){.part-chapter}

[04 · Strings, Maps and Sets](#chap-strings-maps-and-sets){.part-chapter}

\newpage

# Expressions, Functions and Console I/O {#chap-expressions-functions-and-console-io}

## Programs and expressions {#sec-program-results-and-printed-output}

```hulk {id=hello}
print("Hello world")
```

That's a complete HULK program. It writes one line to standard output.

```text {id=hello-1-stdout}
Hello world
```

Now remove the call to `print`.

```hulk {id=silent}
"Hello world"
```

This program runs in silence. Its result is `"Hello world"`, a value of type `String`.

A HULK program has one *entry expression*. Its value is the program's
result. You can put a semicolon after the expression. Either way, HULK
leaves it to you to decide what to print.

### What does print return? {#rule-print}

```hulk {id=nested-print}
print(print("Hello world"))
```

```text {id=nested-print-1-stdout}
Hello world
()
```

The inner call writes the greeting and returns `()`, the only value of
type `Unit`. The outer call receives that value, writes the second line
and returns `()` in turn. There's no third line.

By the end of this chapter we'll read a line, check whether it reads the
same backwards after lowercasing, and print just `Yes` or `No`.

## Numbers and operators {#sec-numbers-and-operators}

Replace the greeting with a calculation. Two test scores, 80 and 90,
have a mean of 85.

```hulk {id=average}
print((80 + 90) / 2)
```

Remove the inner parentheses and the program prints 125.

```hulk {id=precedence}
print(80 + 90 / 2)
```

Multiplication and division bind more tightly than addition and
subtraction. Operators in each pair group from the left. Both `80` and
`80.0` have type `Number` here. Division can give a fractional result.

### Comparing values

```hulk {id=compare}
print((80 + 91) / 2 >= 85.5)
```

The mean is exactly 85.5, so the program prints `true`. A comparison
produces a `Boolean`, either `true` or `false`. Use `<`, `<=`, `>` and
`>=` to compare numbers, `==` to test equality and `!=` to test inequality.

### When a program fails to type-check {#rule-checking}

```hulk {id=unit-addition}
print(80) + 90
```

Does this print 80 before the addition fails? HULK checks the whole
program before it runs. The left operand has type `Unit` and `+`
requires two numbers, so HULK rejects the program. Nothing is printed.

## Strings and methods {#sec-strings-and-methods}

```hulk {id=string-addition}
print("Hello" + "world")
```

The `+` operator rejects these two strings. To join them
with a space, use `@@`.

```hulk {id=join}
print("Hello" @@ "world")
```

For a direct join, use `@`. Both operators use the same text as
`print`, without the final newline.

```hulk {id=report}
print("Mean:" @@ ((80 + 91) / 2) @ "%")
```

```text {id=report-1-stdout}
Mean: 85.5%
```

### Reversing a word {#rule-reversal}

```hulk {id=reverse}
print("Racecar".reversed())
```

The method call returns a new string, `"racecaR"`. The capital R
moves to the end. String equality compares the exact sequence of
Unicode scalar values, so the following program prints `false`.

```hulk {id=exact}
print("Racecar" == "Racecar".reversed())
```

Lowercase the word first. Each method acts on the result of the
expression to its left.

```hulk {id=lowered}
print("Racecar".lower() == "Racecar".lower().reversed())
```

Now both sides are `"racecar"` and the program prints `true`. The same
test works for a whole line. Spaces and punctuation count.

`lower()` uses full Unicode lowercasing regardless of the machine's
locale. `reversed()` reverses Unicode scalar values. Neither method
normalizes the text.

## Console input and end of input {#sec-console-input-and-end-of-input}

```hulk {id=echo-reversed}
print(readLine()!.lower().reversed())
```

Give this program the line `Hello` and it prints `olleh`. Give it a
blank line and it prints a blank line. What if the input contains no
lines at all?

### Reading a line {#rule-read-line}

`readLine()` returns an `Option<String>`. It holds either a line of
text, written `Some(text)`, or `None` at end of input. Here `\n`
stands for a line feed and `\r` for a carriage return.

| Input | First call | Second call |
|---|---|---|
| `"one\ntwo"` | `Some("one")` | `Some("two")` |
| `" one \r\n"` | `Some(" one ")` | `None` |
| `"one\r"` | `Some("one\r")` | `None` |
| `"\n"` | `Some("")` | `None` |
| `""` | `None` | `None` |

A call removes a final LF or CRLF and preserves everything else.
It returns a final unterminated line once. Console text uses UTF-8.
Malformed input or an I/O error causes a runtime failure.

### Requiring a value {#rule-expect}

The postfix `!` evaluates its operand once. It extracts the string from
`Some`. On `None` it stops the program at runtime and reports the
expression and its location. You can supply your own message instead.

```hulk {id=expect-line}
print(readLine().expect("Expected a word"))
```

Both versions accept an empty string. They check only that a line exists.

## Bindings and conditional expressions {#sec-bindings-and-conditional-expressions}

Substitute `readLine()!` for each occurrence of `"Racecar"`
in our comparison.

```hulk {id=two-reads}
print(readLine()!.lower() == readLine()!.lower().reversed())
```

With just one line, the second `!` fails. With `dog` on the first
line and `god` on the second, the program prints `true`. Neither word
is a palindrome. HULK evaluates the left operand first, then the right.
Each call reads its own line.

### Read once, use twice {#rule-let}

```hulk {id=bind-once}
let word = readLine()!.lower() in
    print(word == word.reversed())
```

`let` evaluates the expression after `=` once and binds its value to a
name. That name is in scope in the expression after `in`. The whole
`let` has the type and value of that expression.

### Choosing what to print {#rule-if}

```hulk {id=answer}
let word = readLine()!.lower() in
    print(if (word == word.reversed()) "Yes" else "No")
```

An `if` is an expression, so it fits inside the call to `print`.
The condition must be a `Boolean`. Both branches are required and both
are checked. Only the selected branch runs. Here each yields a `String`.

### Inspecting the input {#rule-debug}

```hulk {id=inspect}
let word = debug(readLine()!.lower()) in
    print(if (word == word.reversed()) "Yes" else "No")
```

For `Racecar`, standard output still gets `Yes`. Standard error gets
a separate line.

```text {id=inspect-1-stderr}
readLine()!.lower() = "racecar"
```

`debug` shows the expression and the value it returned. It evaluates
the expression once and passes its value through with the same type.

\newpage

## Functions and type inference {#sec-functions-and-type-inference}

Move the comparison into a function. Leave lowercasing to the caller
so the same function can also test a word exactly as written.

```hulk {id=declared}
function isPalindrome(s: String): Boolean =>
    s == s.reversed();

print(isPalindrome("Racecar"))
```

This prints `false`. The call binds the parameter `s` to the original
string. The expression after `=>` supplies the result. The semicolon
ends the declaration. Execution starts at the entry expression below it.

A call needs one argument per parameter. Each argument must have a type
the parameter accepts. HULK evaluates the arguments once, left to right,
in the caller's scope before it runs the body.

### Which annotations can we omit? {#rule-inference}

HULK can infer the result type from the body. The equality test yields
a `Boolean`. Can it also infer the type of `s`?

```hulk {id=unknown-receiver}
function isPalindrome(s) => s == s.reversed();

print(isPalindrome("Racecar"))
```

HULK rejects this declaration. A method name alone cannot identify
the type of its receiver. Other types could also provide `reversed()`.
Calls outside the declaration cannot supply a missing parameter type.

### Is it a palindrome? {#rule-palindrome}

Read one line. Lowercase it, then print `Yes` if it reads the same
backwards and `No` otherwise.

```hulk {id=palindrome}
function isPalindrome(s: String) =>
    s == s.reversed();

let word = readLine()!.lower() in
    print(if (isPalindrome(word)) "Yes" else "No")
```

Now `Racecar` gives `Yes` because the caller passes `racecar`.
Both `HULK` and `A man a plan a canal Panama` give `No`. The latter
would be a palindrome if we removed the spaces.

A blank line gives `Yes`. The empty string is its own reverse. If input
ends before the first line, `!` fails before the program prints anything.
