use eframe::egui;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutAction {
    NewTab,
    CloseTab,
    Save,
    PreviousTab,
    NextTab,
    Format,
    Compress,
    Copy,
    CopyMinified,
    Escape,
    Unescape,
    CollapseAll,
    ExpandAll,
    Find,
    Replace,
    FindNext,
    FindPrevious,
}

pub fn consume_actions(context: &egui::Context) -> Vec<ShortcutAction> {
    context.input_mut(|input| consume_events(&mut input.events))
}

fn consume_events(events: &mut Vec<egui::Event>) -> Vec<ShortcutAction> {
    let mut actions = Vec::new();
    events.retain(|event| {
        let egui::Event::Key {
            key,
            modifiers,
            pressed: true,
            repeat: false,
            ..
        } = event
        else {
            return true;
        };
        if let Some(action) = action_for(*key, *modifiers) {
            actions.push(action);
            false
        } else {
            true
        }
    });
    actions
}

fn action_for(key: egui::Key, modifiers: egui::Modifiers) -> Option<ShortcutAction> {
    let command = egui::Modifiers::COMMAND;
    let alt = egui::Modifiers::ALT;
    let shift = egui::Modifiers::SHIFT;
    let shortcuts = [
        (egui::Key::T, command, ShortcutAction::NewTab),
        (egui::Key::S, command, ShortcutAction::Save),
        (egui::Key::W, command, ShortcutAction::CloseTab),
        (
            egui::Key::OpenBracket,
            command | shift,
            ShortcutAction::PreviousTab,
        ),
        (
            egui::Key::CloseBracket,
            command | shift,
            ShortcutAction::NextTab,
        ),
        (egui::Key::F, command | shift, ShortcutAction::Format),
        (egui::Key::M, command | alt, ShortcutAction::Compress),
        (egui::Key::C, command | alt, ShortcutAction::Copy),
        (
            egui::Key::C,
            command | alt | shift,
            ShortcutAction::CopyMinified,
        ),
        (egui::Key::E, command | alt, ShortcutAction::Escape),
        (egui::Key::U, command | alt, ShortcutAction::Unescape),
        (
            egui::Key::OpenBracket,
            command | alt,
            ShortcutAction::CollapseAll,
        ),
        (
            egui::Key::CloseBracket,
            command | alt,
            ShortcutAction::ExpandAll,
        ),
        (egui::Key::F, command, ShortcutAction::Find),
        (egui::Key::H, command, ShortcutAction::Replace),
        (egui::Key::G, command, ShortcutAction::FindNext),
        (egui::Key::G, command | shift, ShortcutAction::FindPrevious),
    ];

    shortcuts
        .into_iter()
        .find(|(shortcut_key, shortcut_modifiers, _)| {
            *shortcut_key == key && modifiers.matches_exact(*shortcut_modifiers)
        })
        .map(|(_, _, action)| action)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_event(key: egui::Key, modifiers: egui::Modifiers, repeat: bool) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat,
            modifiers,
        }
    }

    #[test]
    fn consumes_every_registered_shortcut_once() {
        let command = egui::Modifiers::COMMAND;
        let alt = egui::Modifiers::ALT;
        let shift = egui::Modifiers::SHIFT;
        let cases = [
            (egui::Key::T, command, ShortcutAction::NewTab),
            (egui::Key::S, command, ShortcutAction::Save),
            (egui::Key::W, command, ShortcutAction::CloseTab),
            (
                egui::Key::OpenBracket,
                command | shift,
                ShortcutAction::PreviousTab,
            ),
            (
                egui::Key::CloseBracket,
                command | shift,
                ShortcutAction::NextTab,
            ),
            (egui::Key::F, command | shift, ShortcutAction::Format),
            (egui::Key::M, command | alt, ShortcutAction::Compress),
            (egui::Key::C, command | alt, ShortcutAction::Copy),
            (
                egui::Key::C,
                command | alt | shift,
                ShortcutAction::CopyMinified,
            ),
            (egui::Key::E, command | alt, ShortcutAction::Escape),
            (egui::Key::U, command | alt, ShortcutAction::Unescape),
            (
                egui::Key::OpenBracket,
                command | alt,
                ShortcutAction::CollapseAll,
            ),
            (
                egui::Key::CloseBracket,
                command | alt,
                ShortcutAction::ExpandAll,
            ),
            (egui::Key::F, command, ShortcutAction::Find),
            (egui::Key::H, command, ShortcutAction::Replace),
            (egui::Key::G, command, ShortcutAction::FindNext),
            (egui::Key::G, command | shift, ShortcutAction::FindPrevious),
        ];
        let mut events: Vec<egui::Event> = cases
            .iter()
            .map(|(key, modifiers, _)| key_event(*key, *modifiers, false))
            .collect();

        let actions = consume_events(&mut events);

        let expected: Vec<ShortcutAction> = cases.iter().map(|(_, _, action)| *action).collect();
        assert_eq!(actions, expected);
        assert!(events.is_empty());
    }

    #[test]
    fn ignores_repeats_and_unregistered_keys() {
        let mut events = vec![
            key_event(egui::Key::T, egui::Modifiers::COMMAND, true),
            key_event(egui::Key::Z, egui::Modifiers::COMMAND, false),
            key_event(egui::Key::C, egui::Modifiers::COMMAND, false),
        ];

        let actions = consume_events(&mut events);

        assert!(actions.is_empty());
        assert_eq!(events.len(), 3);
    }
}
