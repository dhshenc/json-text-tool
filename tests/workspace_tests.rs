use json_text_tool::Workspace;
use serde_json::json;

#[test]
fn failed_format_preserves_the_original_text() {
    let mut workspace = Workspace::with_text("{broken");
    let original = workspace.text().to_owned();

    assert!(workspace.format().is_err());

    assert_eq!(workspace.text(), original);
    assert!(workspace.document().is_none());
    assert!(workspace.error().is_some());
}

#[test]
fn duplicate_keys_survive_editor_actions() {
    let mut workspace = Workspace::with_text("{'fdsaf':'fsaf',\n\"fdsaf\":123,}");
    workspace.format().unwrap();
    assert_eq!(
        workspace.text(),
        "{\n  \"fdsaf\": \"fsaf\",\n  \"fdsaf\": 123\n}"
    );
    let compact = r#"{"fdsaf":"fsaf","fdsaf":123}"#;
    assert_eq!(workspace.minified().unwrap(), compact);
    workspace.compress().unwrap();
    assert_eq!(workspace.text(), compact);
}

#[test]
fn format_updates_the_document_without_changing_its_value() {
    let mut workspace = Workspace::with_text(r#"{"outer":[1,{"two":2}]}"#);

    workspace.format().unwrap();

    assert_eq!(
        workspace.document(),
        Some(&json!({"outer": [1, {"two": 2}]}))
    );
    assert!(workspace.error().is_none());
}

#[test]
fn minified_result_does_not_modify_the_editor() {
    let mut workspace = Workspace::with_text("{ \"a\": 1 }");
    let original = workspace.text().to_owned();

    assert_eq!(workspace.minified().unwrap(), "{\"a\":1}");
    assert_eq!(workspace.text(), original);

    workspace.format().unwrap();
    assert_eq!(workspace.text(), "{\n  \"a\": 1\n}");
}

#[test]
fn failed_minify_does_not_modify_the_editor() {
    let workspace = Workspace::with_text("[1,");
    let original = workspace.text().to_owned();

    assert!(workspace.minified().is_err());
    assert_eq!(workspace.text(), original);
}

#[test]
fn escaping_replaces_text_with_a_valid_json_string() {
    let mut workspace = Workspace::with_text("{\"a\":1}");

    workspace.escape();

    assert_eq!(workspace.text(), r#""{\"a\":1}""#);
    assert_eq!(workspace.document().unwrap().as_str(), Some("{\"a\":1}"));
}

#[test]
fn empty_editor_has_neither_document_nor_error() {
    let mut workspace = Workspace::with_text("null");
    workspace.set_text("  \n".into());

    assert!(workspace.document().is_none());
    assert!(workspace.error().is_none());
}

#[test]
fn line_count_tracks_empty_text_and_trailing_newlines() {
    let mut workspace = Workspace::new();
    assert_eq!(workspace.line_count(), 1);

    workspace.set_text("a\n".to_owned());
    assert_eq!(workspace.line_count(), 2);

    workspace.set_text("a\nb".to_owned());
    assert_eq!(workspace.line_count(), 2);

    workspace.set_text(String::new());
    assert_eq!(workspace.line_count(), 1);
}

#[test]
fn text_revision_increases_when_the_document_is_rebuilt() {
    let mut workspace = Workspace::new();
    assert_eq!(workspace.revision(), 0);

    workspace.set_text("null".to_owned());
    let first = workspace.revision();
    assert!(first > 0);

    workspace.reparse();
    assert!(workspace.revision() > first);

    let before_format = workspace.revision();
    workspace.format().unwrap();
    assert!(workspace.revision() > before_format);

    let before_escape = workspace.revision();
    workspace.escape();
    assert!(workspace.revision() > before_escape);
}

#[test]
fn new_workspace_starts_in_the_empty_state() {
    let workspace = Workspace::new();
    assert_eq!(workspace.text(), "");
    assert!(workspace.document().is_none());
    assert!(workspace.error().is_none());
}

#[test]
fn reparsing_editor_changes_replaces_the_current_document() {
    let mut workspace = Workspace::with_text("null");
    workspace.text_mut().replace_range(.., "{\"ready\":true}");
    workspace.reparse();

    assert_eq!(workspace.document(), Some(&json!({"ready": true})));
    assert!(workspace.error().is_none());
}

#[test]
fn unescape_replaces_the_editor_and_reparses_the_document() {
    let mut workspace = Workspace::with_text(r#""{\"a\":1}""#);

    workspace.unescape().unwrap();

    assert_eq!(workspace.text(), r#"{"a":1}"#);
    assert_eq!(workspace.document(), Some(&json!({"a": 1})));
    assert!(workspace.error().is_none());
}

#[test]
fn unescaped_plain_text_is_kept_and_reported_as_non_json() {
    let mut workspace = Workspace::with_text(r#""hello\n世界""#);

    workspace.unescape().unwrap();

    assert_eq!(workspace.text(), "hello\n世界");
    assert!(workspace.document().is_none());
    assert!(workspace.error().is_some());
}

#[test]
fn failed_unescape_preserves_text_and_current_parse_state() {
    let mut workspace = Workspace::with_text("{}");
    let original_document = workspace.document().cloned();

    let error = workspace.unescape().unwrap_err();

    assert!(error.message.contains("JSON 字符串"));
    assert_eq!(workspace.text(), "{}");
    assert_eq!(workspace.document(), original_document.as_ref());
    assert!(workspace.error().is_none());
}

#[test]
fn automatic_parsing_preserves_strings_and_outputs_standard_json() {
    let input = r#"{'text':'it\'s "ok",]', 'items':[1,],}"#;
    let mut workspace = Workspace::with_text(input);
    assert!(workspace.error().is_none());
    assert_eq!(workspace.text(), input);
    assert_eq!(
        workspace.minified().unwrap(),
        r#"{"text":"it's \"ok\",]","items":[1]}"#
    );
    workspace.format().unwrap();
    assert!(workspace.error().is_none());
}

#[test]
fn automatic_parsing_still_rejects_missing_values() {
    for input in ["[,]", "[1,,]", "{'x':,}"] {
        let workspace = Workspace::with_text(input);
        assert!(workspace.error().is_some(), "{input}");
    }
}
