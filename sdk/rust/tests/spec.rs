//! The cases every SDK shares, in `sdk/spec/transformations.json`.

use open_dam_sdk::{OpenDam, Transformation};
use serde_json::Value;

fn spec() -> Value {
    serde_json::from_str(include_str!("../../spec/transformations.json")).unwrap()
}

fn cases<'a>(spec: &'a Value, key: &str) -> &'a Vec<Value> {
    spec[key].as_array().unwrap()
}

/// Compares numbers by value, since the spec writes `2` where Rust serializes `2.0`.
fn numbers_as_floats(value: Value) -> Value {
    match value {
        Value::Number(number) => Value::from(number.as_f64().unwrap()),
        Value::Array(items) => items.into_iter().map(numbers_as_floats).collect(),
        Value::Object(fields) => fields
            .into_iter()
            .map(|(key, value)| (key, numbers_as_floats(value)))
            .collect(),
        other => other,
    }
}

#[test]
fn transformations_parse_into_their_steps_and_back() {
    let spec = spec();

    for case in cases(&spec, "transformations") {
        let input = case["transformation"].as_str().unwrap();
        let parsed = Transformation::parse(input).unwrap();

        assert_eq!(parsed.to_string(), input);
        assert_eq!(
            numbers_as_floats(serde_json::to_value(&parsed.steps).unwrap()),
            numbers_as_floats(case["steps"].clone()),
            "{input}"
        );
    }
}

#[test]
fn urls_are_built_from_their_parts() {
    let spec = spec();

    for case in cases(&spec, "urls") {
        let field = |key: &str| case[key].as_str().unwrap();
        let url =
            OpenDam::new(field("instance")).image_url(field("public_id"), field("extension"), field("transformation"));

        assert_eq!(url, field("url"));
    }
}
