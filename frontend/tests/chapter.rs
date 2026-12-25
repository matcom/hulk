use hulk_core::{ExecutionError, Type, Value, show_number};
use hulk_frontend::compile;
use serde_json::{Value as Json, json};

fn observe(source: &str, input: &str) -> Json {
    let program = match compile(source) {
        Ok(p) => p,
        Err(e) => {
            return json!({"status":"rejected","phase":e.phase,"error":e.code,"stdout":"","stderr":""});
        }
    };
    let Ok(Type::Data(io, args)) = program.check() else {
        panic!("expected a checked IO action")
    };
    assert_eq!(io, "IO");
    let [Type::Data(ty, params)] = args.as_slice() else {
        panic!("missing type argument")
    };
    assert!(params.is_empty());
    let (mut out, mut err) = (vec![], vec![]);
    let mut observation = match program.execute(&mut input.as_bytes(), &mut out, &mut err) {
        Ok(value) => {
            // The chapter reports the payload of the selected alternative.
            let value = match &value {
                Value::Tag(name, fields)
                    if program.data.iter().any(|d| {
                        d.name == *ty && d.constructors.iter().any(|(k, _)| k == name)
                    }) =>
                {
                    let [payload] = fields.as_ref() else {
                        panic!("expected unary injection")
                    };
                    payload
                }
                other => other,
            };
            let rendered = match value {
                Value::Range(r) => r.to_string(),
                Value::Number(x) => show_number(x),
                Value::Tag("True", _) => "true".into(),
                Value::Tag("False", _) => "false".into(),
                Value::Tag("MkUnit", _) => "()".into(),
                _ => panic!("unexpected chapter result"),
            };
            json!({"status":"ok","type":ty,"value":rendered})
        }
        Err(ExecutionError::Failure(s)) if s.contains(": runtime empty_option: ") => {
            json!({"status":"failed","type":ty,"error":"empty_option"})
        }
        Err(ExecutionError::Failure(s)) if s.contains(": runtime zero_step: ") => {
            json!({"status":"failed","type":ty,"error":"zero_step"})
        }
        Err(e) => panic!("{e:?}"),
    };
    observation["stdout"] = json!(std::str::from_utf8(&out).unwrap_or_else(|e| panic!("{e}")));
    observation["stderr"] = json!(std::str::from_utf8(&err).unwrap_or_else(|e| panic!("{e}")));
    observation
}

#[test]
fn published_expressions() -> Result<(), Box<dyn std::error::Error>> {
    examples(
        include_str!("../../spec/chapters/01-expressions.md"),
        serde_json::from_str(include_str!("../../spec/examples/01-expressions.json"))?,
        11,
    )
}

#[test]
fn published_bindings_and_conditionals() -> Result<(), Box<dyn std::error::Error>> {
    examples(
        include_str!("../../spec/chapters/02-variables-and-conditionals.md"),
        serde_json::from_str(include_str!(
            "../../spec/examples/02-variables-and-conditionals.json"
        ))?,
        15,
    )
}

#[test]
fn published_loops() -> Result<(), Box<dyn std::error::Error>> {
    examples(
        include_str!("../../spec/chapters/03-loops.md"),
        serde_json::from_str(include_str!("../../spec/examples/03-loops.json"))?,
        15,
    )
}

fn examples(
    chapter: &str,
    mut cases: serde_json::Map<String, Json>,
    expected: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut count = 0;
    for block in chapter.split("```hulk {id=").skip(1) {
        let (id, body) = block.split_once("}\n").ok_or("missing id")?;
        let (source, _) = body.split_once("\n```").ok_or("missing closing fence")?;
        let runs = cases
            .remove(id)
            .ok_or("unregistered or duplicate example")?;
        for run in runs.as_array().ok_or("missing runs")? {
            assert_eq!(
                observe(source, run["stdin"].as_str().ok_or("missing stdin")?),
                run["expect"],
                "{id}"
            );
            count += 1;
        }
    }
    assert!(cases.is_empty());
    assert_eq!(count, expected);
    Ok(())
}
