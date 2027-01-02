use super::data::{HOME, PAGES, Page};

#[derive(Clone, Debug, PartialEq)]
pub struct Shell {
    visits: Vec<&'static str>,
    place: usize,
    pub pinned: Vec<&'static str>,
    pub is_searching: bool,
    pub spoken: String,
}

pub fn page_of(id: &str) -> &'static Page {
    let found = PAGES.iter().find(|page| page.id == id);
    found.unwrap_or(&PAGES[0])
}

pub fn children_of(id: &str) -> Vec<&'static Page> {
    let pages = PAGES.iter();
    pages.filter(|page| page.parent == Some(id)).collect()
}

pub fn root_pages() -> Vec<&'static Page> {
    let pages = PAGES.iter();
    pages.filter(|page| page.parent.is_none()).collect()
}

pub fn trail_of(page: &'static Page) -> Vec<&'static Page> {
    let mut trail = vec![page];
    let mut next = page.parent;
    while let Some(id) = next {
        let parent = page_of(id);
        trail.insert(0, parent);
        next = parent.parent;
    }
    trail
}

pub fn path_text_of(page: &'static Page) -> String {
    let trail = trail_of(page);
    let labels: Vec<&str> = trail.iter().map(|page| page.label).collect();
    labels.join(", ")
}

impl Shell {
    pub fn new() -> Self {
        Self {
            visits: vec![HOME, "recipes", "soups", "leek"],
            place: 3,
            pinned: vec!["breads", "wedding"],
            is_searching: false,
            spoken: String::new(),
        }
    }

    pub fn page(&self) -> &'static Page {
        page_of(self.visits[self.place])
    }

    pub fn is_inside(&self, id: &str) -> bool {
        let trail = trail_of(self.page());
        trail.iter().any(|page| page.id == id)
    }

    pub fn open(&mut self, id: &'static str) {
        self.is_searching = false;
        let is_here = self.page().id == id;
        if is_here {
            return;
        }
        self.visits.truncate(self.place + 1);
        self.visits.push(id);
        self.place = self.visits.len() - 1;
    }

    pub fn can_go_back(&self) -> bool {
        self.place > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.place + 1 < self.visits.len()
    }

    pub fn go_back(&mut self) {
        self.place = self.place.saturating_sub(1);
    }

    pub fn go_forward(&mut self) {
        if self.can_go_forward() {
            self.place += 1;
        }
    }

    pub fn is_pinned(&self) -> bool {
        self.pinned.contains(&self.page().id)
    }

    pub fn toggle_pin(&mut self, id: &'static str) {
        let label = page_of(id).label;
        let is_pinned = self.pinned.contains(&id);
        if is_pinned {
            self.pinned.retain(|pinned| *pinned != id);
            self.spoken = format!("{label} removed from the pinned pages");
            return;
        }
        self.pinned.push(id);
        self.spoken = format!("{label} pinned");
    }

    pub fn toggle_search(&mut self) {
        self.is_searching = !self.is_searching;
    }
}

pub fn pin_label_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Unpin this page";
    }
    "Pin this page"
}
