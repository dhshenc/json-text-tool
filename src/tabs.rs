use crate::Workspace;

#[derive(Debug)]
pub struct JsonTab {
    id: u64,
    title: String,
    workspace: Workspace,
}

impl JsonTab {
    fn new(id: u64) -> Self {
        Self {
            id,
            title: format!("标签 {id}"),
            workspace: Workspace::new(),
        }
    }

    pub fn id(&self) -> u64 {
        self.id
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

    pub fn add_tab(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.tabs.push(JsonTab::new(id));
        self.active = self.tabs.len() - 1;
        id
    }

    pub fn close_tab(&mut self, id: u64) -> bool {
        if self.tabs.len() == 1 {
            return false;
        }
        let Some(index) = self.tabs.iter().position(|tab| tab.id == id) else {
            return false;
        };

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
