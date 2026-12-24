use json_text_tool::json::{escape, format, minify, unescape};

#[test]
fn formats_with_two_spaces_and_preserves_key_order() {
    let result = format(r#"{"z":1,"a":[true,null]}"#).unwrap();
    assert_eq!(
        result,
        "{\n  \"z\": 1,\n  \"a\": [\n    true,\n    null\n  ]\n}"
    );
}

#[test]
fn formats_empty_containers_and_root_scalars() {
    for (input, expected) in [
        ("{}", "{}"),
        ("[ ]", "[]"),
        (" null ", "null"),
        (r#" "中文" "#, r#""中文""#),
        (" true ", "true"),
    ] {
        assert_eq!(format(input).unwrap(), expected);
    }
}

#[test]
fn minifies_without_changing_spaces_inside_strings() {
    assert_eq!(
        minify("{ \"text\": \"a b\\n c\" }").unwrap(),
        r#"{"text":"a b\n c"}"#
    );
}

#[test]
fn preserves_arbitrary_precision_numbers_and_unicode() {
    let input = r#"{"大数":123456789012345678901234567890}"#;
    assert_eq!(minify(input).unwrap(), input);
    assert_eq!(
        format(input).unwrap(),
        "{\n  \"大数\": 123456789012345678901234567890\n}"
    );
}

#[test]
fn preserves_arbitrary_precision_at_root_and_in_arrays() {
    for input in [
        "123456789012345678901234567890",
        "[1.23456789012345678901234567890,-123456789012345678901234567890]",
    ] {
        assert_eq!(minify(input).unwrap(), input);
    }
}

#[test]
fn escaping_produces_a_json_string_and_round_trips() {
    let original = "{\"a\":1}\n中文\t\\";
    let escaped = escape(original);
    assert!(escaped.starts_with('"') && escaped.ends_with('"'));
    assert_eq!(unescape(&escaped).unwrap(), original);
}

#[test]
fn unescapes_a_json_string_literal_exactly() {
    let input = r#""{\"a\":1}\n中文\t\\""#;
    let expected = "{\"a\":1}\n中文\t\\";
    assert_eq!(unescape(input).unwrap(), expected);
}

#[test]
fn unescape_rejects_missing_quotes_and_invalid_escapes() {
    for input in [r#"{"a":1}"#, r#""\x20""#] {
        assert!(unescape(input).is_err(), "input should fail: {input}");
    }
}

#[test]
fn unescape_rejects_non_string_json_with_a_clear_error() {
    for input in [r#"{"a":1}"#, "[1]", "1", "true", "null"] {
        let error = unescape(input).unwrap_err();
        assert!(error.message.contains("JSON 字符串"));
    }
}

#[test]
fn invalid_json_reports_a_location() {
    let error = format("{\n  \"a\": 1,\n}").unwrap_err();
    assert_eq!(error.line, 3);
    assert!(error.column >= 1);
    assert!(error.to_string().contains("第 3 行"));
}

#[test]
fn repeated_members_and_their_spelling_survive_format_and_minify() {
    for input in [
        r#"{"fdsaf":"fsaf","fdsaf":123}"#,
        r#"{"outer":[{"a":1,"a":2}]}"#,
        r#"{"a":1,"\u0061":2}"#,
        r#"{"a":"[ } , \" x","a":[{},[]]}"#,
    ] {
        assert_eq!(minify(&format(input).unwrap()).unwrap(), input);
    }
}

#[test]
fn equal_keys_in_different_objects_remain_valid() {
    let input = r#"{"first":{"id":1},"second":{"id":2}}"#;
    assert_eq!(minify(input).unwrap(), input);
    assert_eq!(
        format(input).unwrap(),
        "{\n  \"first\": {\n    \"id\": 1\n  },\n  \"second\": {\n    \"id\": 2\n  }\n}"
    );
}
