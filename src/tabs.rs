use crate::Workspace;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct JsonTab {
    id: u64,
    title: String,
    path: Option<PathBuf>,
    workspace: Workspace,
}

impl JsonTab {
    fn new(id: u64) -> Self {
        Self {
            id,
            path: None,
            title: format!("标签 {id}"),
            workspace: Workspace::new(),
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn workspace(&self) -> &Workspace {
        &self.workspace
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    fn associate(&mut self, path: PathBuf) {
        self.title = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        self.path = Some(path);
    }

    pub fn title(&self) -> &str {
        &self.title
    }
}

#[derive(Debug)]
pub struct Tabs {
    tabs: Vec<JsonTab>,
    active: usize,
    next_id: u64,
}

impl Default for Tabs {
    fn default() -> Self {
        Self::new()
    }
}

impl Tabs {
    pub fn new() -> Self {
        let mut tabs = Self {
            tabs: Vec::new(),
            active: 0,
            next_id: 1,
        };
        tabs.add_tab();
        tabs
    }

    pub fn from_texts(entries: Vec<(u64, String)>, active_id: u64) -> Option<Self> {
        let mut tabs = Vec::with_capacity(entries.len());
        let mut highest = 0;
        for (id, text) in entries {
            if id <= highest {
                return None;
            }
            highest = id;
            let mut tab = JsonTab::new(id);
            tab.workspace.set_text(text);
            tabs.push(tab);
        }
        let active = tabs.iter().position(|tab| tab.id == active_id)?;
        Some(Self {
            tabs,
            active,
            next_id: highest.checked_add(1)?,
        })
    }

    pub fn associate_file(&mut self, id: u64, path: PathBuf) {
        if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.associate(path);
        }
    }

    pub fn file_tab(&self, path: &Path) -> Option<u64> {
        self.tabs
            .iter()
            .find(|tab| tab.path() == Some(path))
            .map(JsonTab::id)
    }

    pub fn add_tab(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(JsonTab::new(id));
        self.active = self.tabs.len() - 1;
        id
    }

    pub fn close_tab(&mut self, id: u64) -> bool {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == id) else {
            return false;
        };

        if self.tabs.len() == 1 {
            *self = Self::new();
            return true;
        }

        self.tabs.remove(index);
        if index < self.active {
            self.active -= 1;
        } else if index == self.active {
            self.active = index.min(self.tabs.len() - 1);
        }
        true
    }

    pub fn activate(&mut self, id: u64) -> bool {
        let Some(index) = self.tabs.iter().position(|tab| tab.id == id) else {
            return false;
        };
        self.active = index;
        true
    }

    pub fn active_id(&self) -> u64 {
        self.tabs[self.active].id
    }

    pub fn active_tab(&self) -> &JsonTab {
        &self.tabs[self.active]
    }

    pub fn active_workspace(&self) -> &Workspace {
        &self.tabs[self.active].workspace
    }

    pub fn active_workspace_mut(&mut self) -> &mut Workspace {
        &mut self.tabs[self.active].workspace
    }

    pub fn iter(&self) -> impl Iterator<Item = &JsonTab> {
        self.tabs.iter()
    }

    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }
}
