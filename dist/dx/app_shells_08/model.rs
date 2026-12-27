use super::data::{Entry, WORKSPACES, Workspace};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Today,
    Projects,
    Calendar,
    People,
}

pub const PAGES: [Page; 4] = [Page::Today, Page::Projects, Page::Calendar, Page::People];

impl Page {
    pub fn label(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::Projects => "Projects",
            Self::Calendar => "Calendar",
            Self::People => "People",
        }
    }

    pub fn empty_hint(self) -> &'static str {
        match self {
            Self::Today => "Nothing is planned for the rest of the day.",
            Self::Projects => "Projects you start in this workspace appear here.",
            Self::Calendar => "Dates you add to this workspace appear here.",
            Self::People => "You are the only one in this workspace.",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shell {
    workspace_id: &'static str,
    pub page: Page,
    done: Vec<&'static str>,
    pub room: Option<&'static str>,
    pub spoken: String,
}

impl Shell {
    pub fn new() -> Self {
        Self {
            workspace_id: WORKSPACES[0].id,
            page: Page::Today,
            done: vec!["Proof the catalog cover"],
            room: None,
            spoken: String::new(),
        }
    }

    pub fn workspace(&self) -> &'static Workspace {
        let mut workspaces = WORKSPACES.iter();
        let found = workspaces.find(|workspace| workspace.id == self.workspace_id);
        found.unwrap_or(&WORKSPACES[0])
    }

    pub fn change_workspace(&mut self, id: &str) {
        let mut workspaces = WORKSPACES.iter();
        let Some(workspace) = workspaces.find(|workspace| workspace.id == id) else {
            return;
        };
        self.workspace_id = workspace.id;
        self.page = Page::Today;
        self.room = None;
        self.spoken = format!("{} is open", workspace.name);
    }

    pub fn open(&mut self, page: Page) {
        self.page = page;
        self.room = None;
    }

    pub fn open_room(&mut self, room: &'static str) {
        self.page = Page::Today;
        self.room = Some(room);
    }

    pub fn title(&self) -> &'static str {
        self.room.unwrap_or(self.page.label())
    }

    pub fn entries(&self) -> Vec<&'static Entry> {
        let entries = self.workspace().entries.iter();
        let shown = entries.filter(|entry| {
            let is_here = entry.page == self.page;
            let is_in_room = self.room.is_none_or(|room| entry.hint == room);
            is_here && is_in_room
        });
        shown.collect()
    }

    pub fn is_done(&self, title: &str) -> bool {
        self.done.contains(&title)
    }

    pub fn toggle_done(&mut self, title: &'static str) {
        if self.is_done(title) {
            self.done.retain(|done| *done != title);
            return;
        }
        self.done.push(title);
    }

    pub fn left_today(&self) -> usize {
        let entries = self.workspace().entries.iter();
        let left = entries.filter(|entry| {
            let is_today = entry.page == Page::Today;
            is_today && !self.is_done(entry.title)
        });
        left.count()
    }
}
