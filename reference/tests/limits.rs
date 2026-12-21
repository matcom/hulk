use hulk_reference::{Value, compile, run};

#[test]
fn execute_at_the_tree_height_limit() -> Result<(), Box<dyn std::error::Error>> {
    for (prefix, leaf, suffix, levels, expected) in [
        ("!", "true", "", 95, Value::Boolean(false)),
        ("-", "1", "", 95, Value::Number(-1.0)),
        ("(", "1", ")", 95, Value::Number(1.0)),
        ("if (true) ", "1", " else 2", 95, Value::Number(1.0)),
        ("let x = 1 in ", "x", "", 94, Value::Number(1.0)),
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
