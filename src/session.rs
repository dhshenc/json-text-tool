use json_text_tool::{folding::FoldState, tabs::Tabs};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io, os::unix::fs::OpenOptionsExt, path::Path};

#[derive(Serialize, Deserialize)]
struct Session {
    active: u64,
    tabs: Vec<SavedTab>,
}

#[derive(Serialize, Deserialize)]
struct SavedTab {
    id: u64,
    text: String,
    path: Option<std::path::PathBuf>,
    collapsed: Option<Vec<usize>>,
}

pub fn save(path: &Path, tabs: &Tabs, folds: &HashMap<u64, FoldState>) -> io::Result<()> {
    let session = Session {
        active: tabs.active_id(),
        tabs: tabs
            .iter()
            .map(|tab| SavedTab {
                id: tab.id(),
                path: tab.path().map(Path::to_owned),
                text: tab.workspace().text().to_owned(),
                collapsed: folds
                    .get(&tab.id())
                    .filter(|state| !state.regions().is_empty())
                    .map(|state| state.collapsed().collect()),
            })
            .collect(),
    };
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)?;
    let result = (|| {
        let mut writer = io::BufWriter::new(&mut file);
        serde_json::to_writer(&mut writer, &session)?;
        io::Write::flush(&mut writer)?;
        drop(writer);
        file.sync_all()?;
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub fn load(path: &Path) -> io::Result<(Tabs, HashMap<u64, FoldState>)> {
    let session: Session = serde_json::from_slice(&fs::read(path)?)?;
    let mut folds = HashMap::new();
    let mut paths = Vec::new();
    let mut entries = Vec::with_capacity(session.tabs.len());
    for tab in session.tabs {
        if let Some(collapsed) = tab.collapsed {
            let mut state = FoldState::default();
            state.rebuild(&tab.text);
            for region in collapsed {
                state.toggle(region);
            }
            folds.insert(tab.id, state);
        }
        if let Some(path) = tab.path {
            paths.push((tab.id, path));
        }
        entries.push((tab.id, tab.text));
    }
    let mut tabs = Tabs::from_texts(entries, session.active)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "标签页数据无效"))?;
    for (id, path) in paths {
        tabs.associate_file(id, path);
    }
    Ok((tabs, folds))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restores_exact_text_active_tab_and_folds_across_saves() {
        let dir = std::env::temp_dir().join(format!("json-session-test-{}", std::process::id()));
        let path = dir.join("session.json");
        let mut tabs = Tabs::new();
        let unfinished = "  {'文字':\r\n";
        tabs.active_workspace_mut().set_text(unfinished.into());
        let id = tabs.add_tab();
        let nested = "{\n  \"a\": [\n1\n]\n}";
        tabs.active_workspace_mut().set_text(nested.into());
        let mut state = FoldState::default();
        state.rebuild(nested);
        state.collapse_all();
        let folds = HashMap::from([(id, state)]);
        save(&path, &tabs, &folds).unwrap();
        let (mut restored, folds) = load(&path).unwrap();
        assert_eq!(restored.active_id(), id);
        assert_eq!(restored.active_workspace().text(), nested);
        assert!(folds[&id].is_active());
        restored.close_tab(id);
        assert_eq!(restored.active_workspace().text(), unfinished);
        save(&path, &restored, &folds).unwrap();
        assert_eq!(load(&path).unwrap().0.len(), 1);
        assert!(restored.close_tab(restored.active_id()));
        save(&path, &restored, &HashMap::new()).unwrap();
        let (blank, _) = load(&path).unwrap();
        assert_eq!(blank.active_tab().title(), "标签 1");
        assert_eq!(blank.active_workspace().text(), "");
        fs::remove_dir_all(dir).unwrap();
    }
}
