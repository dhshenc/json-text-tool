use json_text_tool::tabs::Tabs;
use serde_json::json;

#[test]
fn new_tabs_start_with_one_empty_active_tab() {
    let tabs = Tabs::new();

    assert_eq!(tabs.len(), 1);
    assert!(!tabs.is_empty());
    assert_eq!(tabs.active_id(), 1);
    assert_eq!(tabs.active_tab().title(), "标签 1");
    assert_eq!(tabs.active_workspace().text(), "");
}

#[test]
fn adding_a_tab_activates_a_new_blank_workspace() {
    let mut tabs = Tabs::new();
    tabs.active_workspace_mut()
        .set_text(r#"{"original":true}"#.to_owned());

    let second = tabs.add_tab();

    assert_eq!(second, 2);
    assert_eq!(tabs.active_id(), second);
    assert_eq!(tabs.active_tab().title(), "标签 2");
    assert_eq!(tabs.active_workspace().text(), "");
    assert_eq!(tabs.len(), 2);
}

#[test]
fn ids_and_titles_are_not_reused_after_closing() {
    let mut tabs = Tabs::new();
    let second = tabs.add_tab();
    let third = tabs.add_tab();
    assert!(tabs.close_tab(second));
    assert_eq!(tabs.active_id(), third);

    let fourth = tabs.add_tab();

    assert_eq!(fourth, 4);
    let ids: Vec<u64> = tabs.iter().map(|tab| tab.id()).collect();
    let titles: Vec<&str> = tabs.iter().map(|tab| tab.title()).collect();
    assert_eq!(ids, vec![1, 3, 4]);
    assert_eq!(titles, vec!["标签 1", "标签 3", "标签 4"]);
}

#[test]
fn workspaces_are_isolated_between_tabs() {
    let mut tabs = Tabs::new();
    tabs.active_workspace_mut()
        .set_text(r#"{"child":{}}"#.to_owned());

    let second = tabs.add_tab();
    tabs.active_workspace_mut()
        .set_text(r#"{"other":2}"#.to_owned());
    assert_eq!(
        tabs.active_workspace().document(),
        Some(&json!({"other": 2}))
    );

    assert!(tabs.activate(1));
    assert_eq!(
        tabs.active_workspace().document(),
        Some(&json!({"child": {}}))
    );

    assert!(tabs.activate(second));
    assert!(!tabs.activate(999));
    assert_eq!(tabs.active_id(), second);
}

#[test]
fn parse_errors_are_retained_per_tab_across_switches() {
    let mut tabs = Tabs::new();
    tabs.active_workspace_mut().set_text("{broken".to_owned());
    assert!(tabs.active_workspace().error().is_some());

    let second = tabs.add_tab();
    tabs.active_workspace_mut()
        .set_text(r#"{"ok":1}"#.to_owned());
    assert!(tabs.active_workspace().error().is_none());
    assert_eq!(tabs.active_workspace().document(), Some(&json!({"ok": 1})));

    assert!(tabs.activate(1));
    assert!(tabs.active_workspace().error().is_some());
    assert_eq!(tabs.active_workspace().text(), "{broken");

    assert!(tabs.activate(second));
    assert!(tabs.active_workspace().error().is_none());
    assert_eq!(tabs.active_workspace().document(), Some(&json!({"ok": 1})));
}

#[test]
fn closing_an_active_tab_selects_the_next_then_previous_neighbor() {
    let mut tabs = Tabs::new();
    let second = tabs.add_tab();
    let third = tabs.add_tab();
    assert!(tabs.activate(second));

    assert!(tabs.close_tab(second));
    assert_eq!(tabs.active_id(), third);

    assert!(tabs.close_tab(third));
    assert_eq!(tabs.active_id(), 1);
}

#[test]
fn closing_the_active_first_tab_selects_the_next_neighbor() {
    let mut tabs = Tabs::new();
    let second = tabs.add_tab();
    let third = tabs.add_tab();
    assert!(tabs.activate(1));

    assert!(tabs.close_tab(1));

    assert_eq!(tabs.active_id(), second);
    let ids: Vec<u64> = tabs.iter().map(|tab| tab.id()).collect();
    assert_eq!(ids, vec![second, third]);
}

#[test]
fn closing_an_inactive_tab_after_the_active_one_keeps_the_same_workspace_active() {
    let mut tabs = Tabs::new();
    let second = tabs.add_tab();
    let third = tabs.add_tab();
    assert!(tabs.activate(second));

    assert!(tabs.close_tab(third));

    assert_eq!(tabs.active_id(), second);
    assert_eq!(tabs.len(), 2);
    let ids: Vec<u64> = tabs.iter().map(|tab| tab.id()).collect();
    assert_eq!(ids, vec![1, second]);
}

#[test]
fn closing_an_inactive_tab_keeps_the_same_workspace_active() {
    let mut tabs = Tabs::new();
    let second = tabs.add_tab();
    let third = tabs.add_tab();
    assert!(tabs.activate(third));

    assert!(tabs.close_tab(1));

    assert_eq!(tabs.active_id(), third);
    assert_eq!(tabs.len(), 2);
    assert!(!tabs.close_tab(999));
    assert_eq!(tabs.active_id(), third);
    assert!(tabs.activate(second));
}

#[test]
fn closing_the_last_tab_starts_again_at_tab_one() {
    let mut tabs = Tabs::new();
    let second = tabs.add_tab();
    assert!(tabs.close_tab(1));
    tabs.active_workspace_mut().set_text("未完成的文本".into());
    assert!(!tabs.close_tab(1));
    assert!(tabs.close_tab(second));
    assert_eq!(tabs.len(), 1);
    assert_eq!(tabs.active_tab().title(), "标签 1");
    assert_eq!(tabs.active_workspace().text(), "");
    assert_eq!(tabs.add_tab(), 2);
}
