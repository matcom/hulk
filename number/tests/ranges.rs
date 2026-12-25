use hulk_number::{Index, MAX_INTEGER_BITS, Number, Range, RangeError};
use serde_json::{Value, json};

type Test = Result<(), Box<dyn std::error::Error>>;

fn n(text: &str) -> Result<Number, hulk_number::Error> {
    match text.strip_prefix('-') {
        Some(magnitude) => Ok(-magnitude.parse::<Number>()?),
        None => text.parse(),
    }
}

#[test]
fn validate_even_empty_ranges_in_argument_order() -> Test {
    let zero = Number::from(0);
    let infinity = Number::from(1).divide(&zero)?;
    let nan = zero.divide(&zero)?;
    for bad in [nan, infinity.clone(), -infinity] {
        assert_eq!(
            Range::validate(bad.clone(), bad.clone(), Some(zero.clone())),
            Err(RangeError::BadStart)
        );
        assert_eq!(
            Range::validate(0.into(), bad.clone(), Some(-zero.clone())),
            Err(RangeError::BadEnd)
        );
        assert_eq!(
            Range::validate(0.into(), bad.clone(), Some(bad.clone())),
            Err(RangeError::BadEnd)
        );
        assert_eq!(
            Range::validate(3.into(), 3.into(), Some(bad)),
            Err(RangeError::BadStep)
        );
    }
    for step in [zero.clone(), -zero] {
        assert_eq!(
            Range::validate(3.into(), 3.into(), Some(step)),
            Err(RangeError::ZeroStep)
        );
    }
    for (a, b, s) in [(1, 1, 1), (1, 1, -1), (1, 0, 1), (0, 1, -1)] {
        assert_eq!(
            Range::validate(a.into(), b.into(), Some(s.into()))?
                .iter()
                .next(),
            None
        );
    }
    Ok(())
}

#[test]
fn appendix_d_traces() -> Test {
    for (a, b, s, trace) in [
        ("1", "0", "-0.25", "1 0.75 0.5 0.25"),
        (
            "0",
            "1",
            "0.1",
            "0 0.1 0.2 0.30000000000000004 0.4 0.5 0.6000000000000001 0.7000000000000001 0.8 0.9",
        ),
        ("0", "0.9", "0.3", "0 0.3 0.6 0.8999999999999999"),
        (
            "9007199254740992",
            "9007199254740994",
            "0.5",
            "9007199254740992 9007199254740992 9007199254740993",
        ),
        (
            "-0.3",
            "4e-17",
            "0.1",
            "-0.3 -0.19999999999999998 -0.09999999999999998 2.7755575615628914e-17",
        ),
        ("-0", "-1.5", "-0.5", "-0 -0.5 -1"),
        ("-5e-324", "1e-323", "5e-324", "-5e-324 0 5e-324"),
    ] {
        let r = Range::validate(n(a)?, n(b)?, Some(n(s)?))?;
        let actual = r.iter().take(12).map(|v| v.to_string()).collect::<Vec<_>>();
        assert_eq!(actual.join(" "), trace, "{r}");
    }
    let tenth = n("0.1")?;
    let mut x = Number::from(0);
    for _ in 0..10 {
        x = x.plus(&tenth)?;
    }
    assert_eq!(x.to_string(), "0.9999999999999999");
    assert!(x.plus(&tenth)? > Number::from(1));
    let separate = n("-0.3")?.plus(&tenth.times(&3.into())?)?;
    assert_eq!(separate.to_string(), "5.551115123125783e-17");
    assert!(separate > n("4e-17")?);
    Ok(())
}

#[test]
fn independent_lazy_traversals() -> Test {
    let range = Range::validate(n("-0")?, n("1e400")?, None)?;
    assert_eq!(range.to_string(), "Range(-0, 1e400, 1)");
    let mut outer = range.iter();
    for i in 0..3 {
        assert_eq!(outer.next(), Some(i.into()));
        assert_eq!(
            range.iter().take(2).collect::<Vec<_>>(),
            [0.into(), 1.into()]
        );
    }
    assert_eq!(
        range.iter().next().map(|x| x.to_string()),
        Some("-0".into())
    );
    Ok(())
}

#[test]
fn huge_indices_and_cancellation() -> Test {
    let huge = n("1e400")?;
    let range = Range::validate(-huge, 2.into(), None)?;
    let mut k: Index = serde_json::from_value(json!({"integer":format!("1{}", "0".repeat(400))}))?;
    assert_eq!(range.at(&k), Some(0.into()));
    k.advance();
    assert_eq!(range.at(&k), Some(1.into()));
    let encoded = serde_json::to_string(&k)?;
    assert_eq!(serde_json::from_str::<Index>(&encoded)?, k);
    k.advance();
    assert_eq!(range.at(&k), None);

    let high = Number::from(2).power(&Number::from(MAX_INTEGER_BITS - 1))?;
    let tiny = n("5e-324")?;
    let slow = Range::validate(-high.clone(), 1.into(), Some(tiny.clone()))?;
    // Even an index wider than a Number can land inside the range.
    let cancel = rug::Integer::from(1) << (MAX_INTEGER_BITS - 1 + 1074);
    let mut index: Index = serde_json::from_value(json!({"integer":cancel.to_string()}))?;
    assert_eq!(slow.at(&index), Some(0.into()));
    index.advance();
    assert_eq!(slow.at(&index), Some(tiny));
    let past = cancel << 2u32;
    let end: Index = serde_json::from_value(json!({"integer":past.to_string()}))?;
    assert_eq!(slow.at(&end), None);

    // The product alone exceeds the budget. The sum is still representable.
    let r = Range::validate(-high.clone(), high.plus(&1.into())?, Some(high.clone()))?;
    assert_eq!(
        r.iter().take(4).collect::<Vec<_>>(),
        [-high.clone(), 0.into(), high]
    );
    Ok(())
}

#[test]
fn canonical_payloads() -> Test {
    let r = Range::validate(n("-0")?, 2.into(), None)?;
    let doc = json!([{"binary64":"8000000000000000"},{"integer":"2"},{"integer":"1"}]);
    assert_eq!(serde_json::to_value(&r)?, doc);
    assert_eq!(
        serde_json::from_value::<Range>(doc.clone())?.to_string(),
        r.to_string()
    );
    for bad in [
        json!([doc[0], doc[1]]),
        json!([doc[0], doc[1], doc[2], doc[2]]),
        json!([doc[0], doc[1], doc[0]]),
        json!([doc[0],doc[1],{"integer":"0"}]),
        json!([doc[0],{"binary64":"7ff0000000000000"},doc[2]]),
    ] {
        assert!(serde_json::from_value::<Range>(bad).is_err());
    }
    assert_eq!(
        serde_json::to_value(Index::first())?,
        json!({"integer":"0"})
    );
    for bad in ["", "-1", "-0", "01", "+1", "0.1", "1e3", " 0"] {
        assert!(serde_json::from_value::<Index>(json!({"integer":bad})).is_err());
    }
    assert!(serde_json::from_value::<Index>(doc[0].clone()).is_err());
    Ok(())
}

// Exact rationals with denominator 2^55. The bounded cases stay within
// i128. Below 2^52 only the integer-to-double cast rounds, since the
// power-of-two scaling stays normal. Above it use integer ties to even.
const DEN: i128 = 1 << 55;

fn oracle(x: i128) -> Value {
    if x.abs() >= (1 << 52) * DEN {
        let q = x.div_euclid(DEN);
        let rem = x.rem_euclid(DEN);
        let up = rem > DEN / 2 || (rem == DEN / 2 && q % 2 != 0);
        json!({"integer":(q + i128::from(up)).to_string()})
    } else {
        let y = x as f64 / DEN as f64;
        if y.fract() == 0.0 {
            json!({"integer":(y as i64).to_string()})
        } else {
            json!({"binary64":format!("{:016x}",y.to_bits())})
        }
    }
}

#[test]
fn bounded_rational_oracle() -> Test {
    let tenth = 3_602_879_701_896_397;
    let three_tenths = 2 * 5_404_319_552_844_595;
    for start in [
        0,
        -three_tenths,
        DEN,
        (1 << 52) * DEN,
        (1 << 53) * DEN,
        -(1 << 53) * DEN,
    ] {
        for step in [tenth, three_tenths, DEN / 2, 3 * DEN / 2] {
            for sign in [1, -1] {
                let step = step * sign;
                let range = Range::validate(
                    serde_json::from_value(oracle(start))?,
                    Number::from(sign as i32).times(&n("1e30")?)?,
                    Some(serde_json::from_value(oracle(step))?),
                )?;
                let mut k = Index::first();
                for i in 0..64 {
                    assert_eq!(
                        serde_json::to_value(range.at(&k))?,
                        oracle(start + i * step),
                        "{range} at {i}"
                    );
                    k.advance();
                }
            }
        }
    }
    Ok(())
}
