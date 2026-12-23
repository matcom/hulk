# Pattern Matching

A *pattern* describes a set of values and can bind names to their components. A `match` expression evaluates its subject once and tries its branches in order. It returns the value of the first branch whose pattern matches and whose guard, if present, is true.

## The match expression

The expression in parentheses after `match` is its *subject*. Each branch, called an *arm*, consists of a pattern, an optional guard and a body. The arrow `=>` separates the body from the pattern and guard.

Here the subject is `readLine()`. Its type is `Option<String>`, so its value is either `Some(s)`, where `s` is the line just read, or `None` at the end of the input.

```hulk {id=greeting}
match (readLine()) {
    Some("") => "Hello, stranger";
    Some(?name) => "Hello" @@ name;
    None => "Goodbye";
}
```

HULK evaluates the subject once and tries the arms in order. With `Ada` on the first line, the subject has value `Some("Ada")`. The first pattern fails because `"Ada"` differs from `""`. The second pattern matches and binds `name` to `"Ada"`. Its body returns `"{{case.greeting.1.value}}"`.

A blank line gives `Some("")`. Both of the first two patterns match this value. HULK evaluates only the body of the first, so the result is `"{{case.greeting.2.value}}"`. At the end of the input, only the last pattern matches and the result is `"{{case.greeting.3.value}}"`.

## Constructor patterns

`Some` and `None` are the *constructors* of `Option`. A constructor pattern matches a value built with the same constructor if each argument matches the corresponding pattern inside the parentheses.

In `Some("")`, the inner pattern is a string literal. A literal matches by equality. In `Some(?name)`, the inner pattern binds any string to `name`. The constructor `None` takes no arguments.

The distinction between `Some("")` and `None` also determines whether extraction succeeds.

```hulk {id=one-greeting}
print("Hello" @@ readLine()!);
```

For a blank line, `!` extracts the empty string and `print` displays `Hello` followed by a space. At the end of the input, extraction fails before `print` runs.

A function that takes an `Option<String>` can handle both cases. The caller passes the result of `readLine()` directly.

```hulk {id=two-greetings}
function greet(line: Option<String>) =>
    match (line) {
        Some("") => "Hello, stranger";
        Some(?name) => "Hello" @@ name;
        None => "Goodbye";
    };

{
    print(greet(readLine()));
    print(greet(readLine()));
}
```

**Input**

```text {id=two-greetings-1-stdin}
{{case.two-greetings.1.stdin}}
```

**Output**

```text {id=two-greetings-1-stdout}
{{case.two-greetings.1.stdout}}
```

The first call to `greet` tries two patterns against the same line. The second line is still available to the next call. If the input ends just after `Ada`, the second `print` displays `Goodbye`.

## Names and guards

A *guard* is a Boolean expression that restricts the values accepted by a pattern. Here the guard compares the string bound by `?name` with the parameter `guest`.

```hulk {id=guest}
function greet(guest: String) =>
    match (readLine()) {
        Some("") => "Hello, stranger";
        Some(?name) if name == guest =>
            "Welcome back" @@ name;
        Some(?name) => "Hello" @@ name;
        None => "Goodbye";
    };

{
    print(greet("Lin"));
    print(greet("Lin"));
}
```

**Input**

```text {id=guest-1-stdin}
{{case.guest.1.stdin}}
```

**Output**

```text {id=guest-1-stdout}
{{case.guest.1.stdout}}
```

HULK evaluates the guard after `if` only when the pattern matches. The first call binds `name` to `"Ada"`. The guard is false, so HULK tries the next arm against `Some("Ada")`. In the second call the guard succeeds and the search ends there.

A bare name in a pattern denotes a constructor, as in `None`. The pattern `Some(guest)` would require a constructor named `guest`. The pattern `Some(?guest)` would introduce a new binding and hide the parameter. In `Some(?name) if name == guest`, both names are in scope for the comparison.

Each binding belongs to one arm. It is available in that arm’s guard and body. The two occurrences of `?name` above introduce separate bindings.

```hulk {id=missing-name}
match (readLine()) {
    Some(?name) => name;
    None => name;
}
```

HULK rejects the use of `name` in the last arm. Even if the first line contains a name, HULK checks both arms before reading it.

## Exhaustiveness and unreachable arms

The pattern `_` matches any value without binding a name. The function `count` counts lines regardless of their contents.

```hulk {id=count-lines}
function count(): Int =>
    match (readLine()) {
        Some(_) => 1 + count();
        None => 0;
    };

count()
```

For input consisting of `Ada`, a blank line and `Lin`, all three lines match `Some(_)`. The fourth call gets `None` and returns zero. The waiting additions give `{{case.count-lines.1.value}}`. Empty input gives `{{case.count-lines.2.value}}`.

A match is *exhaustive* if its patterns cover every possible value of the subject’s type. Here `Some(_)` and `None` cover all of `Option<String>`. Adding a guard to the first arm changes which lines it accepts.

```hulk {id=missing-blank}
function count(): Int =>
    match (readLine()) {
        Some(?s) if s != "" => 1 + count();
        None => 0;
    };

count()
```

A blank line produces `Some("")`. The guard fails and the pattern `None` cannot match this value. HULK rejects the program before execution.

Only unguarded arms count toward coverage. Even with a second arm of the form `Some(?s) if s == "" => count();`, HULK rejects the match. The two guards account for every string, but neither arm contributes to the coverage check.

A literal pattern handles the blank line directly.

```hulk {id=count-names}
function count(): Int =>
    match (readLine()) {
        Some("") => count();
        Some(_) => 1 + count();
        None => 0;
    };

count()
```

On the same three lines the result is now `{{case.count-names.1.value}}`. For a blank line, the first arm returns the count of the remaining lines. The second counts every nonempty line, including a line containing a single space.

Reversing the first two arms preserves coverage. It also makes the arm for `Some("")` unreachable because `Some(_)` already matches every line. HULK rejects the reordered match.

## Handling a failed division

In Chapter 3, Euclid’s algorithm tests the divisor before extracting the remainder with `!`. A function that accepts any divisor can return the result of the division directly.

```hulk {id=two-quotients}
function quotient(a: Int, b: Int) => div(a, b);

{
    print(quotient(0, 2));
    print(quotient(2, 0));
}
```

**Output**

```text {id=two-quotients-1-stdout}
{{case.two-quotients.1.stdout}}
```

The first quotient is exactly zero. The second division has no quotient. Returning zero for both would lose a distinction the caller may need.

The result type of `quotient` is `Result<Int, DivisionByZero>`. Its constructors are `Ok` and `Err`. Each takes one argument. The first carries the quotient and the second carries the reason the division failed.

```hulk {id=report-quotient}
function report(a: Int, b: Int) =>
    match (div(a, b)) {
        Ok(?q) => "quotient" @@ q;
        Err(_) => "zero divisor";
    };

{
    print(report(0, 2));
    print(report(2, 0));
}
```

**Output**

```text {id=report-quotient-1-stdout}
{{case.report-quotient.1.stdout}}
```

Both arms return strings, so `report` returns a `String`. As with an `if` expression, an expected type applies to every arm. Without an expected type, HULK keeps all the possible result types.

Returning `q` alone in the first arm gives the two arms different types.

```hulk {id=mixed-quotient}
function quotient(a: Int, b: Int) =>
    match (div(a, b)) {
        Ok(?q) => q;
        Err(_) => "zero divisor";
    };

quotient(0, 2)
```

This call returns the integer `{{case.mixed-quotient.1.value}}`. The function’s result type is `Int | String`. A call with a zero divisor would return a string. Adding an `Int` result annotation would make the second arm an error, even for the call shown here.

The first version of `quotient` left the choice to its caller. One caller could display a message. Another could ask for a new divisor. Both could use the same function because it returned the division result intact.

## Patterns and parameter types

A pattern constrains the subject even when its arm has a guard. The guard must have type `Boolean`. A guarded arm alone cannot cover all the values its pattern describes.

```hulk {id=checked-remainder}
function even(x) => match (x % 2) {
    Ok(?r) if r == 0 => true;
    _ => false;
};

even(4)
```

The pattern `Ok(?r)` requires a checked remainder. Only the integer operation supplies one, so `x` and `r` both have type `Int`. The guard succeeds and the call returns `{{case.checked-remainder.1.value}}`. The second arm covers every other outcome.
