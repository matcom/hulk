use hulk_reference::{Value, compile, run};

#[test]
fn execute_at_the_tree_height_limit() -> Result<(), Box<dyn std::error::Error>> {
    for (prefix, leaf, suffix, levels, expected) in [
        ("!", "true", "", 95, Value::Boolean(false)),
        (
            "-",
            "1",
            "",
            95,
            Value::Number(hulk_number::Number::from(-1).into()),
        ),
        (
            "(",
            "1",
            ")",
            95,
            Value::Number(hulk_number::Number::from(1).into()),
        ),
        (
            "if (true) ",
            "1",
            " else 2",
            95,
            Value::Number(hulk_number::Number::from(1).into()),
        ),
        (
            "let x = 1 in ",
            "x",
            "",
            94,
            Value::Number(hulk_number::Number::from(1).into()),
        ),
        (
            "for (i in range(0, 1)) ",
            "true",
            "",
            94,
            Value::Boolean(true),
        ),
        ("while (false) ", "true", "", 95, Value::Unit),
    ] {
        let source = |n| prefix.repeat(n) + leaf + &suffix.repeat(n);
        let program = compile(&source(levels))?;
        let actual = run(&program, &mut &b""[..], &mut Vec::new(), &mut Vec::new())?;
        assert_eq!(actual, expected);
        let diagnostic = compile(&source(levels + 1))
            .err()
            .ok_or("accepted height 97")?;
        assert_eq!(diagnostic.code, "nesting_limit");
    }
    Ok(())
}

#[test]
fn identifiers_use_letters_and_decimal_digits() -> Result<(), Box<dyn std::error::Error>> {
    for name in ["ñ", "ñ٢", "字٣", "under_score"] {
        compile(&format!("let {name} = 1 in {name}"))?;
    }
    for (name, offset) in [("x½", 5), ("\u{0345}", 4), ("x\u{0345}", 5), ("٢x", 4)] {
        let program = format!("let {name} = 1 in {name}");
        let d = compile(&program)
            .err()
            .ok_or("accepted invalid identifier")?;
        assert_eq!((d.phase, d.code), ("lex", "unexpected_character"));
        assert_eq!(d.span.start.offset..d.span.end.offset, offset..offset + 2);
        assert_eq!(
            d.span.start.column..d.span.end.column,
            offset + 1..offset + 2
        );
    }
    Ok(())
}
