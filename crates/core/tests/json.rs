//! JSON text as `JSON.stringify(value, null, 2)` writes it, and the tokens
//! json-view colours in it. The expected texts are the ones Node prints for
//! the same values.

use ndekoui_core::json::{
    JsonToken, JsonTokenKind, JsonValue, entries_of, format_value, json_text, json_text_of,
    json_tokens_of,
};

fn demo_result() -> JsonValue {
    JsonValue::object([
        ("vendor", "Brightmoor Supply".into()),
        ("lines", 1284.into()),
        ("aboveList", 6.into()),
        ("credit", 1840.2.into()),
        ("sent", true.into()),
    ])
}

fn token(kind: JsonTokenKind, text: &str) -> JsonToken {
    JsonToken {
        kind,
        text: text.to_string(),
    }
}

#[test]
fn an_object_prints_one_member_per_line_two_spaces_in() {
    let expected = "{\n  \"vendor\": \"Brightmoor Supply\",\n  \"lines\": 1284,\n  \"aboveList\": 6,\n  \"credit\": 1840.2,\n  \"sent\": true\n}";
    assert_eq!(json_text(&demo_result()), expected);
}

#[test]
fn no_value_prints_nothing() {
    assert_eq!(json_text_of(None), "");
    assert_eq!(json_text_of(Some(&JsonValue::Null)), "null");
}

#[test]
fn nesting_numbers_escapes_and_key_order_print_as_javascript_prints_them() {
    let inner = JsonValue::object([("d", JsonValue::Number(-0.5e-7))]);
    let list = JsonValue::Array(vec![
        1.into(),
        "x".into(),
        JsonValue::Null,
        false.into(),
        inner,
    ]);
    let value = JsonValue::object([
        ("a", JsonValue::Array(Vec::new())),
        ("b", JsonValue::Object(Vec::new())),
        ("c", list),
        ("2", "two".into()),
        ("1", 1.into()),
        ("e", "q\"\\\n\t\u{1}\u{1f}\u{2028}é".into()),
        ("big", 1e21.into()),
        ("huge", 123_456_789_012_345_680_000.0.into()),
        ("tiny", 0.000_001.into()),
        ("neg", JsonValue::Number(-0.0)),
        ("nan", JsonValue::Number(f64::NAN)),
    ]);
    let expected = "{\n  \"1\": 1,\n  \"2\": \"two\",\n  \"a\": [],\n  \"b\": {},\n  \"c\": [\n    1,\n    \"x\",\n    null,\n    false,\n    {\n      \"d\": -5e-8\n    }\n  ],\n  \"e\": \"q\\\"\\\\\\n\\t\\u0001\\u001f\u{2028}é\",\n  \"big\": 1e+21,\n  \"huge\": 123456789012345680000,\n  \"tiny\": 0.000001,\n  \"neg\": 0,\n  \"nan\": null\n}";
    assert_eq!(json_text(&value), expected);
}

#[test]
fn a_key_set_twice_keeps_its_first_place_and_its_last_value() {
    let value = JsonValue::object([("a", 1.into()), ("b", 2.into()), ("a", 3.into())]);
    assert_eq!(json_text(&value), "{\n  \"a\": 3,\n  \"b\": 2\n}");
}

#[test]
fn keys_that_are_not_array_indexes_keep_their_order() {
    let value = JsonValue::object([
        ("10", 1.into()),
        ("01", 2.into()),
        ("4294967295", 3.into()),
        ("4294967294", 4.into()),
        ("-1", 5.into()),
    ]);
    let expected =
        "{\n  \"10\": 1,\n  \"4294967294\": 4,\n  \"01\": 2,\n  \"4294967295\": 3,\n  \"-1\": 5\n}";
    assert_eq!(json_text(&value), expected);
}

#[test]
fn the_demo_text_splits_into_keys_strings_numbers_literals_marks_and_spaces() {
    let text = json_text(&demo_result());
    let tokens = json_tokens_of(&text);
    let expected = vec![
        token(JsonTokenKind::Mark, "{"),
        token(JsonTokenKind::Space, "\n  "),
        token(JsonTokenKind::Key, "\"vendor\""),
        token(JsonTokenKind::Mark, ":"),
        token(JsonTokenKind::Space, " "),
        token(JsonTokenKind::String, "\"Brightmoor Supply\""),
        token(JsonTokenKind::Mark, ","),
        token(JsonTokenKind::Space, "\n  "),
        token(JsonTokenKind::Key, "\"lines\""),
        token(JsonTokenKind::Mark, ":"),
        token(JsonTokenKind::Space, " "),
        token(JsonTokenKind::Number, "1284"),
        token(JsonTokenKind::Mark, ","),
        token(JsonTokenKind::Space, "\n  "),
        token(JsonTokenKind::Key, "\"aboveList\""),
        token(JsonTokenKind::Mark, ":"),
        token(JsonTokenKind::Space, " "),
        token(JsonTokenKind::Number, "6"),
        token(JsonTokenKind::Mark, ","),
        token(JsonTokenKind::Space, "\n  "),
        token(JsonTokenKind::Key, "\"credit\""),
        token(JsonTokenKind::Mark, ":"),
        token(JsonTokenKind::Space, " "),
        token(JsonTokenKind::Number, "1840.2"),
        token(JsonTokenKind::Mark, ","),
        token(JsonTokenKind::Space, "\n  "),
        token(JsonTokenKind::Key, "\"sent\""),
        token(JsonTokenKind::Mark, ":"),
        token(JsonTokenKind::Space, " "),
        token(JsonTokenKind::Literal, "true"),
        token(JsonTokenKind::Space, "\n"),
        token(JsonTokenKind::Mark, "}"),
    ];
    assert_eq!(tokens, expected);
}

#[test]
fn characters_the_pattern_does_not_take_are_skipped() {
    let source = "\"a\" :1 -x 2.5e+3 1. \"b\\\"c\" nullx \u{a0}\u{feff}\u{85} \"open";
    let tokens = json_tokens_of(source);
    let expected = vec![
        token(JsonTokenKind::Key, "\"a\""),
        token(JsonTokenKind::Mark, " :"),
        token(JsonTokenKind::Number, "1"),
        token(JsonTokenKind::Space, " "),
        token(JsonTokenKind::Space, " "),
        token(JsonTokenKind::Number, "2.5e+3"),
        token(JsonTokenKind::Space, " "),
        token(JsonTokenKind::Number, "1"),
        token(JsonTokenKind::Space, " "),
        token(JsonTokenKind::String, "\"b\\\"c\""),
        token(JsonTokenKind::Space, " "),
        token(JsonTokenKind::Literal, "null"),
        token(JsonTokenKind::Space, " \u{a0}\u{feff}"),
        token(JsonTokenKind::Space, " "),
    ];
    assert_eq!(tokens, expected);
}

#[test]
fn a_value_shows_as_chat_tool_formats_it() {
    let list = JsonValue::Array(vec![1.into(), "a".into()]);
    let record = JsonValue::object([("query", "q".into()), ("limit", 5.into())]);
    assert_eq!(format_value(None), "undefined");
    assert_eq!(format_value(Some(&JsonValue::Null)), "null");
    assert_eq!(format_value(Some(&"Brightmoor".into())), "Brightmoor");
    assert_eq!(format_value(Some(&1.5.into())), "1.5");
    assert_eq!(format_value(Some(&JsonValue::Number(-0.0))), "0");
    assert_eq!(format_value(Some(&1e21.into())), "1e+21");
    assert_eq!(format_value(Some(&5e-7.into())), "5e-7");
    assert_eq!(format_value(Some(&JsonValue::Number(f64::NAN))), "NaN");
    assert_eq!(format_value(Some(&f64::NEG_INFINITY.into())), "-Infinity");
    assert_eq!(format_value(Some(&true.into())), "true");
    assert_eq!(format_value(Some(&list)), "[\n  1,\n  \"a\"\n]");
    assert_eq!(
        format_value(Some(&record)),
        "{\n  \"query\": \"q\",\n  \"limit\": 5\n}"
    );
    assert_eq!(format_value(Some(&JsonValue::Array(Vec::new()))), "[]");
    assert_eq!(format_value(Some(&JsonValue::Object(Vec::new()))), "{}");
}

#[test]
fn entries_come_as_object_entries_lists_them() {
    let members = vec![
        ("b".to_string(), 1.into()),
        ("2".to_string(), "x".into()),
        ("a".to_string(), 2.into()),
        ("1".to_string(), "y".into()),
    ];
    let entries = entries_of(&members);
    let keys: Vec<&str> = entries.iter().map(|(key, _)| *key).collect();
    assert_eq!(keys, vec!["1", "2", "b", "a"]);
    assert_eq!(entries[0].1, &JsonValue::from("y"));
    assert_eq!(entries[3].1, &JsonValue::from(2));
}
