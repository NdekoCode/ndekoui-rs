use super::data::{ARRIVALS, HOME, STORAGE_KB, first_items};

const STEP_SHARE: f64 = 0.04;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Folder,
    Image,
    Document,
    Sheet,
    Audio,
    Video,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Folder(u32),
    Starred,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Appearance {
    Grid,
    List,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Name,
    Kind,
    Largest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: u32,
    pub parent: u32,
    pub name: String,
    pub kind: Kind,
    pub size: u32,
    pub changed: &'static str,
    pub excerpt: &'static str,
    pub is_starred: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Upload {
    pub id: u32,
    pub parent: u32,
    pub name: String,
    pub kind: Kind,
    pub size: u32,
    pub share: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cabinet {
    pub items: Vec<Item>,
    pub place: Place,
    pub look: Appearance,
    pub order: Order,
    pub query: String,
    pub selected: Vec<u32>,
    pub renaming: Option<u32>,
    pub is_moving: bool,
    pub moving: Vec<u32>,
    pub uploads: Vec<Upload>,
    pub is_nav_open: bool,
    pub is_preview_open: bool,
    pub message: String,
    next_id: u32,
}

pub const KINDS: [Kind; 5] = [
    Kind::Video,
    Kind::Audio,
    Kind::Image,
    Kind::Document,
    Kind::Sheet,
];

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Folder => "Folder",
            Kind::Image => "Picture",
            Kind::Document => "Document",
            Kind::Sheet => "Spreadsheet",
            Kind::Audio => "Sound",
            Kind::Video => "Video",
        }
    }

    pub fn plural(self) -> &'static str {
        match self {
            Kind::Folder => "Folders",
            Kind::Image => "Pictures",
            Kind::Document => "Documents",
            Kind::Sheet => "Spreadsheets",
            Kind::Audio => "Sounds",
            Kind::Video => "Videos",
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            Kind::Folder => "var(--primary)",
            Kind::Video => "var(--series-1)",
            Kind::Audio => "var(--series-2)",
            Kind::Image => "var(--series-3)",
            Kind::Document => "var(--series-4)",
            Kind::Sheet => "var(--series-5)",
        }
    }
}

pub fn size_words_of(size: u32) -> String {
    let megabytes = f64::from(size) / 1000.0;
    if size < 1000 {
        return format!("{size} KB");
    }
    if megabytes < 1000.0 {
        return format!("{megabytes:.1} MB");
    }
    format!("{:.2} GB", megabytes / 1000.0)
}

pub fn first_cabinet() -> Cabinet {
    Cabinet {
        items: first_items(),
        place: Place::Folder(1),
        look: Appearance::Grid,
        order: Order::Name,
        query: String::new(),
        selected: vec![20],
        renaming: None,
        is_moving: false,
        moving: Vec::new(),
        uploads: Vec::new(),
        is_nav_open: false,
        is_preview_open: false,
        message: String::new(),
        next_id: 200,
    }
}

impl Cabinet {
    fn new_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    pub fn item(&self, id: u32) -> Option<&Item> {
        self.items.iter().find(|item| item.id == id)
    }

    fn item_mut(&mut self, id: u32) -> Option<&mut Item> {
        self.items.iter_mut().find(|item| item.id == id)
    }

    pub fn is_selected(&self, id: u32) -> bool {
        self.selected.contains(&id)
    }

    pub fn only_selected(&self) -> Option<&Item> {
        let [id] = self.selected[..] else {
            return None;
        };
        self.item(id)
    }

    pub fn folder(&self) -> u32 {
        match self.place {
            Place::Folder(id) => id,
            Place::Starred => HOME,
        }
    }

    pub fn name_of(&self, folder: u32) -> String {
        let name = self.item(folder).map(|item| item.name.clone());
        name.unwrap_or_else(|| "My files".to_string())
    }

    pub fn title(&self) -> String {
        if !self.query.trim().is_empty() {
            return format!("Results for {}", self.query.trim());
        }
        match self.place {
            Place::Folder(id) => self.name_of(id),
            Place::Starred => "Starred".to_string(),
        }
    }

    pub fn trail(&self) -> Vec<u32> {
        let mut trail = Vec::new();
        let mut folder = self.folder();
        while folder != HOME {
            trail.push(folder);
            folder = self.item(folder).map_or(HOME, |item| item.parent);
        }
        trail.push(HOME);
        trail.reverse();
        trail
    }

    pub fn shown(&self) -> Vec<Item> {
        let query = self.query.trim().to_lowercase();
        let is_searching = !query.is_empty();
        let items = self.items.iter().filter(|item| {
            if is_searching {
                return item.name.to_lowercase().contains(&query);
            }
            match self.place {
                Place::Folder(id) => item.parent == id,
                Place::Starred => item.is_starred,
            }
        });
        let mut items: Vec<Item> = items.cloned().collect();
        items.sort_by_key(|item| item.name.to_lowercase());
        match self.order {
            Order::Name => {}
            Order::Kind => items.sort_by_key(|item| item.kind.name()),
            Order::Largest => {
                items.sort_by_key(|item| std::cmp::Reverse(self.weight_of(item)));
            }
        }
        items.sort_by_key(|item| item.kind != Kind::Folder);
        items
    }

    pub fn folders_in(&self, parent: u32) -> Vec<Item> {
        let folders = self.items.iter();
        let folders = folders.filter(|item| item.parent == parent && item.kind == Kind::Folder);
        let mut folders: Vec<Item> = folders.cloned().collect();
        folders.sort_by_key(|item| item.name.to_lowercase());
        folders
    }

    pub fn folder_tree(&self) -> Vec<(u32, usize)> {
        let mut tree = vec![(HOME, 0)];
        self.add_folders(HOME, 1, &mut tree);
        tree
    }

    fn add_folders(&self, parent: u32, depth: usize, tree: &mut Vec<(u32, usize)>) {
        for folder in self.folders_in(parent) {
            tree.push((folder.id, depth));
            self.add_folders(folder.id, depth + 1, tree);
        }
    }

    pub fn count_in(&self, folder: u32) -> usize {
        let items = self.items.iter();
        items.filter(|item| item.parent == folder).count()
    }

    fn is_inside(&self, id: u32, folder: u32) -> bool {
        let mut current = id;
        while current != HOME {
            if current == folder {
                return true;
            }
            current = self.item(current).map_or(HOME, |item| item.parent);
        }
        false
    }

    pub fn weight_of(&self, item: &Item) -> u32 {
        if item.kind != Kind::Folder {
            return item.size;
        }
        let inside = self.items.iter();
        let inside = inside.filter(|other| self.is_inside(other.id, item.id));
        inside.map(|other| other.size).sum()
    }

    pub fn used_by(&self, kind: Kind) -> u32 {
        let items = self.items.iter().filter(|item| item.kind == kind);
        items.map(|item| item.size).sum()
    }

    pub fn used(&self) -> u32 {
        self.items.iter().map(|item| item.size).sum()
    }

    pub fn share_of(&self, kind: Kind) -> f64 {
        let used = f64::from(self.used_by(kind));
        used / f64::from(STORAGE_KB) * 100.0
    }

    pub fn go_to(&mut self, place: Place) {
        self.place = place;
        self.query = String::new();
        self.selected.clear();
        self.renaming = None;
        self.is_nav_open = false;
        self.is_preview_open = false;
        self.message = format!("{} opened", self.title());
    }

    pub fn go_up(&mut self) {
        let parent = self.item(self.folder()).map(|item| item.parent);
        if let Some(parent) = parent {
            self.go_to(Place::Folder(parent));
        }
    }

    pub fn search(&mut self, query: String) {
        self.query = query;
        self.selected.clear();
        self.renaming = None;
    }

    pub fn select(&mut self, id: u32, adds: bool) {
        if !adds {
            self.selected = vec![id];
            return;
        }
        if self.is_selected(id) {
            self.selected.retain(|other| *other != id);
            return;
        }
        self.selected.push(id);
    }

    pub fn select_all(&mut self) {
        self.selected = self.shown().iter().map(|item| item.id).collect();
    }

    pub fn clear_selection(&mut self) {
        self.selected.clear();
        self.is_preview_open = false;
    }

    pub fn step(&mut self, by: i32) -> Option<u32> {
        let shown = self.shown();
        let last = shown.len().checked_sub(1)?;
        let current = self.selected.last();
        let current = current.and_then(|id| shown.iter().position(|item| item.id == *id));
        let next = match current {
            Some(current) => (current as i32 + by).clamp(0, last as i32),
            None => 0,
        };
        let id = shown.get(next as usize)?.id;
        self.selected = vec![id];
        Some(id)
    }

    pub fn open(&mut self, id: u32) {
        let is_folder = self.item(id).is_some_and(|item| item.kind == Kind::Folder);
        if is_folder {
            self.go_to(Place::Folder(id));
            return;
        }
        self.selected = vec![id];
        self.is_preview_open = true;
    }

    fn free_name(&self, folder: u32, name: &str) -> String {
        let is_taken = |name: &str| {
            let mut items = self.items.iter();
            items.any(|item| item.parent == folder && item.name == name)
        };
        if !is_taken(name) {
            return name.to_string();
        }
        let (stem, ending) = match name.rsplit_once('.') {
            Some((stem, ending)) => (stem, format!(".{ending}")),
            None => (name, String::new()),
        };
        let mut number = 2;
        loop {
            let name = format!("{stem} {number}{ending}");
            if !is_taken(&name) {
                return name;
            }
            number += 1;
        }
    }

    pub fn add_folder(&mut self) {
        let parent = self.folder();
        self.place = Place::Folder(parent);
        self.query = String::new();
        let id = self.new_id();
        let name = self.free_name(parent, "New folder");
        self.items.push(Item {
            id,
            parent,
            name,
            kind: Kind::Folder,
            size: 0,
            changed: "Just now",
            excerpt: "",
            is_starred: false,
        });
        self.selected = vec![id];
        self.renaming = Some(id);
        self.message = "Folder created".to_string();
    }

    pub fn name_problem(&self, id: u32, name: &str) -> Option<&'static str> {
        let name = name.trim();
        if name.is_empty() {
            return Some("Type a name");
        }
        let parent = self.item(id)?.parent;
        let mut items = self.items.iter();
        let is_taken = items.any(|item| {
            let is_neighbour = item.parent == parent && item.id != id;
            is_neighbour && item.name.eq_ignore_ascii_case(name)
        });
        is_taken.then_some("That name is taken here")
    }

    pub fn start_renaming(&mut self) {
        self.renaming = self.only_selected().map(|item| item.id);
    }

    pub fn rename(&mut self, id: u32, name: &str) {
        let name = name.trim().to_string();
        self.renaming = None;
        if let Some(item) = self.item_mut(id) {
            item.name = name;
            item.changed = "Just now";
        }
    }

    pub fn toggle_star(&mut self, id: u32) {
        if let Some(item) = self.item_mut(id) {
            item.is_starred = !item.is_starred;
        }
    }

    pub fn start_moving(&mut self) {
        self.moving = self.selected.clone();
        self.is_moving = !self.moving.is_empty();
    }

    pub fn can_move_to(&self, folder: u32) -> bool {
        let mut moving = self.moving.iter();
        let is_blocked = moving.any(|id| self.is_inside(folder, *id));
        let mut moving = self.moving.iter();
        let is_there = moving.all(|id| {
            let item = self.item(*id);
            item.is_some_and(|item| item.parent == folder)
        });
        !is_blocked && !is_there
    }

    pub fn move_to(&mut self, folder: u32) -> Vec<Item> {
        self.is_moving = false;
        if !self.can_move_to(folder) {
            return Vec::new();
        }
        let mut origins = Vec::new();
        for id in self.moving.clone() {
            let Some(origin) = self.item(id).cloned() else {
                continue;
            };
            if origin.parent == folder {
                continue;
            }
            let name = self.free_name(folder, &origin.name);
            if let Some(item) = self.item_mut(id) {
                item.parent = folder;
                item.name = name;
            }
            origins.push(origin);
        }
        self.selected.clear();
        self.is_preview_open = false;
        self.message = format!("Moved to {}", self.name_of(folder));
        origins
    }

    pub fn delete_selected(&mut self) -> Vec<Item> {
        let selected = std::mem::take(&mut self.selected);
        let items = self.items.iter();
        let gone = items.filter(|item| {
            let mut selected = selected.iter();
            selected.any(|id| self.is_inside(item.id, *id))
        });
        let gone: Vec<Item> = gone.cloned().collect();
        self.items
            .retain(|item| !gone.iter().any(|other| other.id == item.id));
        self.is_preview_open = false;
        self.message = "Deleted".to_string();
        gone
    }

    pub fn restore(&mut self, items: Vec<Item>) {
        for item in items {
            self.items.retain(|other| other.id != item.id);
            self.items.push(item);
        }
        self.message = "Put back".to_string();
    }

    pub fn start_upload(&mut self) {
        let parent = self.folder();
        for arrival in &ARRIVALS {
            let id = self.new_id();
            self.uploads.push(Upload {
                id,
                parent,
                name: arrival.name.to_string(),
                kind: arrival.kind,
                size: arrival.size,
                share: 0.0,
            });
        }
        self.message = "Upload started".to_string();
    }

    pub fn cancel_upload(&mut self, id: u32) {
        self.uploads.retain(|upload| upload.id != id);
    }

    pub fn tick(&mut self) {
        let Some(upload) = self.uploads.first_mut() else {
            return;
        };
        upload.share += STEP_SHARE;
        if upload.share < 1.0 {
            return;
        }
        let upload = self.uploads.remove(0);
        let has_folder = self.item(upload.parent).is_some();
        let mut parent = HOME;
        if has_folder {
            parent = upload.parent;
        }
        let name = self.free_name(parent, &upload.name);
        self.message = format!("{name} uploaded");
        self.items.push(Item {
            id: upload.id,
            parent,
            name,
            kind: upload.kind,
            size: upload.size,
            changed: "Just now",
            excerpt: "",
            is_starred: false,
        });
    }
}
