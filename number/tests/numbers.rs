use hulk_number::{Error, MAX_INTEGER_BITS, Number};
use std::cmp::Ordering;

fn n(text: &str) -> Result<Number, Error> {
    let zero = Number::from(0);
    match text {
        "NaN" => zero.divide(&zero),
        "Infinity" => Number::from(1).divide(&zero),
        _ => match text.strip_prefix('-') {
            Some(magnitude) => Ok(-n(magnitude)?),
            None => text.parse(),
        },
    }
}

#[test]
fn numerals_and_display() -> Result<(), Error> {
    for (input, expected) in [
        ("00.0e400", "0"),
        ("-0e400", "-0"),
        ("0012.30E+1", "123"),
        ("0.000001", "0.000001"),
        ("0.0000001", "1e-7"),
        ("1e20", "100000000000000000000"),
        ("1e21", "1e21"),
        ("-1234000000000000000000", "-1.234e21"),
        ("1e400", "1e400"),
        ("9007199254740993", "9007199254740993"),
        ("9007199254740993.0", "9007199254740993"),
        ("9.007199254740993e15", "9007199254740993"),
        ("4503599627370495.75", "4503599627370496"),
        ("4503599627370496.5", "4503599627370496"),
        ("4503599627370497.5", "4503599627370498"),
        ("18014398509481983.49999", "18014398509481983"),
        ("18014398509481983.5", "18014398509481984"),
        ("2.2250738585072014e-308", "2.2250738585072014e-308"),
        ("2.225073858507201e-308", "2.225073858507201e-308"),
        ("9007199254740991.5", "9007199254740992"),
        ("9007199254740992.500001", "9007199254740993"),
        (
            "1.00000000000000011102230246251565404236316680908203125",
            "1",
        ),
        (
            "1.00000000000000033306690738754696212708950042724609375",
            "1.0000000000000004",
        ),
        ("5e-324", "5e-324"),
        ("-2e-324", "-0"),
        ("2.4703282292062327e-324", "0"),
        ("2.4703282292062328e-324", "5e-324"),
    ] {
        let value = n(input)?;
        assert_eq!(value.to_string(), expected, "{input}");
        assert_eq!(n(expected)?, value);
    }
    for bad in [
        "", "-1", "+0", ".", ".1", "1.", "1e", "1e--1", "0E+", "NaN", "inf", "1 0", "1_2", "0x1",
        "1@2",
    ] {
        assert_eq!(bad.parse::<Number>(), Err(Error::InvalidNumeral), "{bad}");
    }
    Ok(())
}

#[test]
fn exact_arithmetic() -> Result<(), Error> {
    let huge = n("1e400")?;
    let one = Number::from(1);
    assert_eq!(huge.divide(&huge)?, one);
    assert_eq!(huge.plus(&one)?.minus(&huge)?, one);
    assert_eq!(huge.times(&n("0.5")?)?.to_string(), "5e399");
    assert_eq!(
        n("0.1")?.plus(&n("0.2")?)?.to_string(),
        "0.30000000000000004"
    );
    assert_eq!(one.divide(&n("0.1")?)?, Number::from(10));
    assert_eq!(
        one.remainder(&n("0.1")?)?.to_string(),
        "0.09999999999999995"
    );
    assert_eq!(
        n("18014398509481985")?.remainder(&n("3")?)?,
        Number::from(2)
    );
    assert_eq!(
        n("-18014398509481985")?.remainder(&n("-3")?)?,
        Number::from(-2)
    );
    assert_eq!(
        n("18014398509481985")?.divide(&n("2")?)?,
        n("9007199254740992")?
    );
    assert_eq!(
        n("-18014398509481987")?.times(&n("0.5")?)?,
        n("-9007199254740994")?
    );
    assert_eq!(
        n("9007199254740993")?.minus(&n("0.5")?)?,
        n("9007199254740992")?
    );
    assert_eq!(n("5e-324")?.divide(&n("2")?)?.to_string(), "0");
    assert_eq!(n("-5e-324")?.times(&n("0.5")?)?.to_string(), "-0");
    assert_eq!(n("1.5e-323")?.divide(&n("2")?)?, n("1e-323")?);
    Ok(())
}

#[test]
fn exceptions_and_signs() -> Result<(), Error> {
    // Columns are +, -, *, /, %.
    for (a, b, expected) in [
        ("-0", "-0", ["-0", "0", "0", "NaN", "NaN"]),
        ("-0", "0", ["0", "-0", "-0", "NaN", "NaN"]),
        ("-0", "3", ["3", "-3", "-0", "-0", "-0"]),
        ("-6", "3", ["-3", "-9", "-18", "-2", "-0"]),
        ("1", "-0", ["1", "1", "-0", "-Infinity", "NaN"]),
        ("0", "Infinity", ["Infinity", "-Infinity", "NaN", "0", "0"]),
        (
            "-3",
            "Infinity",
            ["Infinity", "-Infinity", "-Infinity", "-0", "-3"],
        ),
        (
            "-Infinity",
            "-0",
            ["-Infinity", "-Infinity", "NaN", "Infinity", "NaN"],
        ),
        (
            "Infinity",
            "-2",
            ["Infinity", "Infinity", "-Infinity", "-Infinity", "NaN"],
        ),
        (
            "Infinity",
            "-Infinity",
            ["NaN", "Infinity", "-Infinity", "NaN", "NaN"],
        ),
        (
            "-Infinity",
            "-Infinity",
            ["-Infinity", "NaN", "Infinity", "NaN", "NaN"],
        ),
        ("NaN", "1", ["NaN"; 5]),
        ("0", "NaN", ["NaN"; 5]),
    ] {
        let (x, y) = (n(a)?, n(b)?);
        let answers = [
            x.plus(&y)?,
            x.minus(&y)?,
            x.times(&y)?,
            x.divide(&y)?,
            x.remainder(&y)?,
        ];
        assert_eq!(answers.map(|v| v.to_string()), expected, "{a} and {b}");
    }
    Ok(())
}

#[test]
fn powers() -> Result<(), Error> {
    for (a, b, expected) in [
        ("NaN", "-0", "1"),
        ("1", "NaN", "1"),
        ("NaN", "2", "NaN"),
        ("-1", "NaN", "NaN"),
        ("-1", "Infinity", "1"),
        ("-1", "-Infinity", "1"),
        ("-2", "Infinity", "Infinity"),
        ("0.5", "Infinity", "0"),
        ("-0.5", "-Infinity", "Infinity"),
        ("2", "-Infinity", "0"),
        ("-0", "-3", "-Infinity"),
        ("-0", "0.5", "0"),
        ("-0", "3", "-0"),
        ("0", "0", "1"),
        ("-Infinity", "-3", "-0"),
        ("-Infinity", "-2", "0"),
        ("-Infinity", "3", "-Infinity"),
        ("-Infinity", "0.5", "Infinity"),
        ("-2", "0.5", "NaN"),
        ("-2", "-3", "-0.125"),
        ("-1", "9007199254740993", "-1"),
        ("-0", "9007199254740993", "-0"),
        ("2", "-1075", "0"),
        ("-2", "-1075", "-0"),
        ("2", "-1074", "5e-324"),
        ("2", "0.5", "1.4142135623730951"),
        // Raising the two adjacent midpoints to the 64th power
        // brackets 12^9. Some host pow implementations return the next float.
        ("12", "0.140625", "1.4182730898679474"),
        ("10", "0.1", "1.2589254117941673"),
        ("3", "40.5", "21057694276511798811"),
        (
            "81129638414606699710187514626049",
            "0.5",
            "9007199254740993",
        ),
        (
            "9007199254740993",
            "2",
            "8.1129638414606699710187514626049e31",
        ),
        ("1e400", "0.5", "1e200"),
        ("10", "400", "1e400"),
        ("0.5", "1e400", "0"),
        ("2", "-1e400", "0"),
    ] {
        assert_eq!(n(a)?.power(&n(b)?)?.to_string(), expected, "{a} ^ {b}");
    }
    Ok(())
}

#[test]
fn order() -> Result<(), Error> {
    let values = [
        "-Infinity",
        "-1e400",
        "-5e-324",
        "0",
        "5e-324",
        "9007199254740992",
        "9007199254740993",
        "1e400",
        "Infinity",
    ];
    let nan = n("NaN")?;
    for (i, a) in values.iter().enumerate() {
        let x = n(a)?;
        assert_eq!(x.partial_cmp(&nan), None);
        assert_eq!(nan.partial_cmp(&x), None);
        for (j, b) in values.iter().enumerate() {
            assert_eq!(x.partial_cmp(&n(b)?), Some(i.cmp(&j)));
            assert_eq!(x == n(b)?, i == j);
        }
    }
    assert_ne!(nan, n("NaN")?);
    assert_eq!(n("0")?.partial_cmp(&n("-0")?), Some(Ordering::Equal));
    assert_eq!(n("0")?, n("-0")?);
    Ok(())
}

#[test]
fn implementation_budget() -> Result<(), Error> {
    let exponent = "9".repeat(10000);
    assert_eq!(n(&format!("0e{exponent}"))?.to_string(), "0");
    assert_eq!(n(&format!("1e-{exponent}"))?.to_string(), "0");
    assert_eq!(n(&format!("1e{exponent}")), Err(Error::ResourceLimit));
    let two = Number::from(2);
    assert_eq!(two.power(&n("1e400")?), Err(Error::ResourceLimit));
    assert_eq!(
        two.power(&Number::from(MAX_INTEGER_BITS)),
        Err(Error::ResourceLimit)
    );
    let high = two.power(&Number::from(MAX_INTEGER_BITS - 1))?;
    assert_eq!(high.divide(&high)?, Number::from(1));
    let last = high.minus(&Number::from(1))?.plus(&high)?;
    assert_eq!(last.plus(&n("0.5")?), Err(Error::ResourceLimit));
    assert_eq!(high.plus(&high), Err(Error::ResourceLimit));
    Ok(())
}

#[test]
fn payloads() -> Result<(), Box<dyn std::error::Error>> {
    for (number, json) in [
        ("0", r#"{"integer":"0"}"#),
        ("-0", r#"{"binary64":"8000000000000000"}"#),
        ("-9007199254740993", r#"{"integer":"-9007199254740993"}"#),
        ("0.5", r#"{"binary64":"3fe0000000000000"}"#),
        ("5e-324", r#"{"binary64":"0000000000000001"}"#),
        ("Infinity", r#"{"binary64":"7ff0000000000000"}"#),
        ("-Infinity", r#"{"binary64":"fff0000000000000"}"#),
        ("NaN", r#"{"binary64":"7ff8000000000000"}"#),
    ] {
        assert_eq!(serde_json::to_string(&n(number)?)?, json);
        let value: Number = serde_json::from_str(json)?;
        assert_eq!(value.to_string(), number);
        assert_eq!(serde_json::to_string(&value)?, json);
    }
    let huge = n("1e400")?.plus(&Number::from(1))?;
    let encoded = format!(r#"{{"integer":"1{}1"}}"#, "0".repeat(399));
    assert_eq!(serde_json::to_string(&huge)?, encoded);
    assert_eq!(serde_json::from_str::<Number>(&encoded)?, huge);
    Ok(())
}

#[test]
fn malformed_payloads() {
    for json in [
        "1",
        "null",
        r#""0""#,
        r#"{"integer":1}"#,
        r#"{"integer":""}"#,
        r#"{"integer":"-0"}"#,
        r#"{"integer":"01"}"#,
        r#"{"integer":"-01"}"#,
        r#"{"integer":"+1"}"#,
        r#"{"integer":"1e2"}"#,
        r#"{"integer":"1.0"}"#,
        r#"{"integer":"1","x":0}"#,
        r#"{"integer":"1","integer":"2"}"#,
        r#"{"binary64":"0000000000000000"}"#,
        r#"{"binary64":"3ff0000000000000"}"#,
        r#"{"binary64":"ffefffffffffffff"}"#,
        r#"{"binary64":"7ff8000000000001"}"#,
        r#"{"binary64":"fff8000000000000"}"#,
        r#"{"binary64":"7ff0000000000001"}"#,
        r#"{"binary64":"3FE0000000000000"}"#,
        r#"{"binary64":"1"}"#,
        r#"{"binary64":"+000000000000001"}"#,
    ] {
        assert!(serde_json::from_str::<Number>(json).is_err(), "{json}");
    }
}
