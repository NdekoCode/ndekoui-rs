use super::data::{FIRST_FOLDERS, FIRST_NOTES, FirstBlock, FirstNote};

const LONGEST_NAME: usize = 32;

const SNIPPET_LEAD: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Text,
    Heading,
    Todo,
    Bullet,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum View {
    All,
    Folder(u32),
    Tag(String),
    Trash,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub id: u32,
    pub kind: BlockKind,
    pub text: String,
    pub is_done: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub id: u32,
    pub folder: Option<u32>,
    pub title: String,
    pub edited: String,
    pub tags: Vec<String>,
    pub is_pinned: bool,
    pub is_trashed: bool,
    pub blocks: Vec<Block>,
    order: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    pub id: u32,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doomed {
    Note(u32),
    Trash,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notebook {
    pub view: View,
    pub query: String,
    pub notes: Vec<Note>,
    pub folders: Vec<Folder>,
    pub open: Option<u32>,
    pub is_reading: bool,
    pub is_nav_open: bool,
    pub doomed: Option<Doomed>,
    pub message: String,
    next_id: u32,
}

pub const BLOCK_KINDS: [BlockKind; 4] = [
    BlockKind::Text,
    BlockKind::Heading,
    BlockKind::Todo,
    BlockKind::Bullet,
];

pub fn kind_name_of(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Text => "Text",
        BlockKind::Heading => "Heading",
        BlockKind::Todo => "Checklist",
        BlockKind::Bullet => "Bulleted list",
    }
}

pub fn title_of(note: &Note) -> String {
    let title = note.title.trim();
    if title.is_empty() {
        return "Untitled note".to_string();
    }
    title.to_string()
}

pub fn words_in(note: &Note) -> usize {
    let words = note.blocks.iter();
    let words = words.map(|block| block.text.split_whitespace().count());
    words.sum()
}

pub fn progress_of(note: &Note) -> Option<(usize, usize)> {
    let mut all = 0;
    let mut done = 0;
    for block in &note.blocks {
        if block.kind != BlockKind::Todo {
            continue;
        }
        all += 1;
        done += usize::from(block.is_done);
    }
    if all == 0 {
        return None;
    }
    Some((done, all))
}

pub fn snippet_of(note: &Note, query: &str) -> String {
    let query = query.trim().to_lowercase();
    let mut blocks = note.blocks.iter();
    if query.is_empty() {
        let first = blocks.find(|block| !block.text.trim().is_empty());
        let text = first.map(|block| block.text.clone());
        return text.unwrap_or_else(|| "No text yet".to_string());
    }
    let hit = blocks.find(|block| block.text.to_lowercase().contains(&query));
    let Some(hit) = hit else {
        return snippet_of(note, "");
    };
    let lowered = hit.text.to_lowercase();
    let before = lowered.split(&query).next().unwrap_or_default();
    let skipped = before.chars().count().saturating_sub(SNIPPET_LEAD);
    hit.text.chars().skip(skipped).collect()
}

fn split_at_unit(text: &str, unit: usize) -> (String, String) {
    let mut seen = 0;
    for (byte, letter) in text.char_indices() {
        if seen >= unit {
            let (before, after) = text.split_at(byte);
            return (before.to_string(), after.to_string());
        }
        seen += letter.len_utf16();
    }
    (text.to_string(), String::new())
}

fn typed_kind(text: &str) -> Option<(BlockKind, &str)> {
    let marks = [
        ("# ", BlockKind::Heading),
        ("- ", BlockKind::Bullet),
        ("[] ", BlockKind::Todo),
    ];
    for (mark, kind) in marks {
        if let Some(rest) = text.strip_prefix(mark) {
            return Some((kind, rest));
        }
    }
    None
}

fn first_block(block: &FirstBlock, id: u32) -> Block {
    Block {
        id,
        kind: block.kind,
        text: block.text.to_string(),
        is_done: block.is_done,
    }
}

fn first_note(note: &FirstNote, index: usize) -> Note {
    let id = index as u32 + 1;
    let ids = (id * 1000)..;
    let blocks = note.blocks.iter().zip(ids);
    let blocks = blocks.map(|(block, id)| first_block(block, id));
    let tags = note.tags.iter().map(|tag| tag.to_string());
    Note {
        id,
        folder: note.folder,
        title: note.title.to_string(),
        edited: note.edited.to_string(),
        tags: tags.collect(),
        is_pinned: note.is_pinned,
        is_trashed: note.is_trashed,
        blocks: blocks.collect(),
        order: 1000 - id,
    }
}

pub fn first_notebook() -> Notebook {
    let notes = FIRST_NOTES.iter().enumerate();
    let notes = notes.map(|(index, note)| first_note(note, index));
    let folders = FIRST_FOLDERS.iter().map(|(id, name)| Folder {
        id: *id,
        name: name.to_string(),
    });
    Notebook {
        view: View::All,
        query: String::new(),
        notes: notes.collect(),
        folders: folders.collect(),
        open: Some(1),
        is_reading: false,
        is_nav_open: false,
        doomed: None,
        message: String::new(),
        next_id: 50_000,
    }
}

impl Notebook {
    fn new_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    pub fn note(&self, id: u32) -> Option<&Note> {
        self.notes.iter().find(|note| note.id == id)
    }

    pub fn open_note(&self) -> Option<&Note> {
        self.note(self.open?)
    }

    fn note_mut(&mut self, id: u32) -> Option<&mut Note> {
        self.notes.iter_mut().find(|note| note.id == id)
    }

    fn touch(&mut self) -> Option<&mut Note> {
        let id = self.open?;
        let order = self.new_id();
        let note = self.note_mut(id)?;
        note.order = order;
        note.edited = "Just now".to_string();
        Some(note)
    }

    pub fn folder_name(&self, id: Option<u32>) -> String {
        let found = self.folders.iter().find(|folder| Some(folder.id) == id);
        let name = found.map(|folder| folder.name.clone());
        name.unwrap_or_else(|| "No folder".to_string())
    }

    pub fn view_name(&self) -> String {
        match &self.view {
            View::All => "All notes".to_string(),
            View::Folder(id) => self.folder_name(Some(*id)),
            View::Tag(tag) => format!("#{tag}"),
            View::Trash => "Trash".to_string(),
        }
    }

    fn is_in(&self, note: &Note, view: &View) -> bool {
        if note.is_trashed {
            return *view == View::Trash;
        }
        match view {
            View::All => true,
            View::Folder(id) => note.folder == Some(*id),
            View::Tag(tag) => note.tags.contains(tag),
            View::Trash => false,
        }
    }

    pub fn count_in(&self, view: &View) -> usize {
        let notes = self.notes.iter();
        notes.filter(|note| self.is_in(note, view)).count()
    }

    fn matches(&self, note: &Note, query: &str) -> bool {
        let in_title = note.title.to_lowercase().contains(query);
        let mut tags = note.tags.iter();
        let in_tags = tags.any(|tag| tag.to_lowercase().contains(query));
        let mut blocks = note.blocks.iter();
        let in_text = blocks.any(|block| block.text.to_lowercase().contains(query));
        in_title || in_tags || in_text
    }

    pub fn listed(&self) -> Vec<u32> {
        let query = self.query.trim().to_lowercase();
        let notes = self.notes.iter();
        let notes = notes.filter(|note| self.is_in(note, &self.view));
        let mut notes: Vec<&Note> = notes.filter(|note| self.matches(note, &query)).collect();
        notes.sort_by_key(|note| (!note.is_pinned, u32::MAX - note.order));
        notes.iter().map(|note| note.id).collect()
    }

    pub fn tags(&self) -> Vec<String> {
        let mut tags = Vec::new();
        for note in &self.notes {
            if !note.is_trashed {
                tags.extend(note.tags.iter().cloned());
            }
        }
        tags.sort();
        tags.dedup();
        tags
    }

    pub fn show(&mut self, view: View) {
        self.view = view;
        self.query = String::new();
        self.is_nav_open = false;
        self.is_reading = false;
        self.open = self.listed().first().copied();
    }

    pub fn read(&mut self, id: u32) {
        self.open = Some(id);
        self.is_reading = true;
    }

    pub fn step(&mut self, is_next: bool) {
        let listed = self.listed();
        let found = listed.iter().position(|id| Some(*id) == self.open);
        let Some(index) = found else {
            self.open = listed.first().copied();
            return;
        };
        let mut target = index.saturating_sub(1);
        if is_next {
            target = index + 1;
        }
        if let Some(id) = listed.get(target) {
            self.open = Some(*id);
        }
    }

    pub fn create(&mut self) {
        let id = self.new_id();
        let block = self.empty_block(BlockKind::Text);
        let mut folder = None;
        let mut tags = Vec::new();
        match self.view.clone() {
            View::Folder(id) => folder = Some(id),
            View::Tag(tag) => tags.push(tag),
            View::Trash => self.view = View::All,
            View::All => {}
        }
        let note = Note {
            id,
            folder,
            title: String::new(),
            edited: "Just now".to_string(),
            tags,
            is_pinned: false,
            is_trashed: false,
            blocks: vec![block],
            order: id,
        };
        self.notes.push(note);
        self.query = String::new();
        self.message = "New note created".to_string();
        self.read(id);
    }

    fn close(&mut self, id: u32) {
        let listed = self.listed();
        let index = listed.iter().position(|listed| *listed == id);
        let index = index.unwrap_or(0);
        let after = listed.get(index + 1).copied();
        let before = index.checked_sub(1).and_then(|index| listed.get(index));
        self.open = after.or(before.copied());
        self.is_reading = false;
    }

    pub fn trash(&mut self, id: u32) {
        self.close(id);
        if let Some(note) = self.note_mut(id) {
            note.is_trashed = true;
            note.is_pinned = false;
        }
        self.message = "Note moved to the trash".to_string();
    }

    pub fn restore(&mut self, id: u32) {
        let is_in_trash = self.view == View::Trash;
        if is_in_trash {
            self.close(id);
        }
        if let Some(note) = self.note_mut(id) {
            note.is_trashed = false;
        }
        self.message = "Note restored".to_string();
    }

    pub fn delete_doomed(&mut self) {
        match self.doomed.take() {
            Some(Doomed::Note(id)) => {
                self.close(id);
                self.notes.retain(|note| note.id != id);
                self.message = "Note deleted for good".to_string();
            }
            Some(Doomed::Trash) => {
                self.notes.retain(|note| !note.is_trashed);
                self.open = None;
                self.is_reading = false;
                self.message = "Trash emptied".to_string();
            }
            None => {}
        }
    }

    pub fn toggle_pin(&mut self, id: u32) {
        if let Some(note) = self.note_mut(id) {
            note.is_pinned = !note.is_pinned;
        }
    }

    pub fn move_to(&mut self, id: u32, folder: Option<u32>) {
        if let Some(note) = self.note_mut(id) {
            note.folder = folder;
        }
        let name = self.folder_name(folder);
        self.message = format!("Moved to {name}");
    }

    pub fn folder_problem(&self, name: &str) -> Option<&'static str> {
        let name = name.trim().to_lowercase();
        if name.is_empty() {
            return Some("Give the folder a name");
        }
        if name.chars().count() > LONGEST_NAME {
            return Some("Keep the name under 32 characters");
        }
        let mut folders = self.folders.iter();
        let is_taken = folders.any(|folder| folder.name.to_lowercase() == name);
        is_taken.then_some("A folder already has this name")
    }

    pub fn create_folder(&mut self, name: &str) {
        let id = self.new_id();
        let name = name.trim().to_string();
        self.folders.push(Folder { id, name });
        self.show(View::Folder(id));
    }

    pub fn rename_note(&mut self, title: String) {
        if let Some(note) = self.touch() {
            note.title = title;
        }
    }

    pub fn add_tag(&mut self, tag: &str) {
        let tag = tag.trim().trim_start_matches('#').to_lowercase();
        let tag = tag.replace(' ', "-");
        if tag.is_empty() {
            return;
        }
        let Some(note) = self.touch() else {
            return;
        };
        if !note.tags.contains(&tag) {
            note.tags.push(tag);
        }
    }

    pub fn remove_tag(&mut self, tag: &str) {
        if let Some(note) = self.touch() {
            note.tags.retain(|kept| kept != tag);
        }
    }

    fn empty_block(&mut self, kind: BlockKind) -> Block {
        Block {
            id: self.new_id(),
            kind,
            text: String::new(),
            is_done: false,
        }
    }

    pub fn block(&self, id: u32) -> Option<&Block> {
        let note = self.open_note()?;
        note.blocks.iter().find(|block| block.id == id)
    }

    fn block_mut(&mut self, id: u32) -> Option<&mut Block> {
        let note = self.touch()?;
        note.blocks.iter_mut().find(|block| block.id == id)
    }

    pub fn write(&mut self, id: u32, text: String) {
        let Some(block) = self.block_mut(id) else {
            return;
        };
        let is_plain = block.kind == BlockKind::Text;
        let typed = typed_kind(&text).filter(|_| is_plain);
        if let Some((kind, rest)) = typed {
            block.kind = kind;
            block.text = rest.to_string();
            return;
        }
        block.text = text;
    }

    pub fn toggle_done(&mut self, id: u32) {
        if let Some(block) = self.block_mut(id) {
            block.is_done = !block.is_done;
        }
    }

    pub fn change_kind(&mut self, id: u32, kind: BlockKind) {
        if let Some(block) = self.block_mut(id) {
            block.kind = kind;
            block.is_done = false;
        }
    }

    fn next_kind(kind: BlockKind) -> BlockKind {
        match kind {
            BlockKind::Heading => BlockKind::Text,
            other => other,
        }
    }

    pub fn split(&mut self, id: u32, unit: usize) -> u32 {
        let Some(block) = self.block(id).cloned() else {
            return id;
        };
        let is_list = matches!(block.kind, BlockKind::Todo | BlockKind::Bullet);
        let ends_list = is_list && block.text.is_empty();
        if ends_list {
            self.change_kind(id, BlockKind::Text);
            return id;
        }
        let (before, after) = split_at_unit(&block.text, unit);
        let mut added = self.empty_block(Self::next_kind(block.kind));
        added.text = after;
        let added_id = added.id;
        let Some(note) = self.touch() else {
            return id;
        };
        let found = note.blocks.iter().position(|block| block.id == id);
        let Some(index) = found else {
            return id;
        };
        note.blocks[index].text = before;
        note.blocks.insert(index + 1, added);
        added_id
    }

    pub fn append(&mut self, kind: BlockKind) -> Option<u32> {
        let added = self.empty_block(kind);
        let id = added.id;
        let note = self.touch()?;
        note.blocks.push(added);
        Some(id)
    }

    pub fn erase(&mut self, id: u32) -> Option<u32> {
        let kind = self.block(id)?.kind;
        if kind != BlockKind::Text {
            self.change_kind(id, BlockKind::Text);
            return Some(id);
        }
        self.remove_block(id)
    }

    pub fn remove_block(&mut self, id: u32) -> Option<u32> {
        let spare = self.empty_block(BlockKind::Text);
        let note = self.touch()?;
        let index = note.blocks.iter().position(|block| block.id == id)?;
        note.blocks.remove(index);
        if note.blocks.is_empty() {
            note.blocks.push(spare);
        }
        let above = index.saturating_sub(1);
        note.blocks.get(above).map(|block| block.id)
    }

    pub fn move_block(&mut self, id: u32, is_up: bool) {
        let Some(note) = self.touch() else {
            return;
        };
        let found = note.blocks.iter().position(|block| block.id == id);
        let Some(from) = found else {
            return;
        };
        let mut to = from + 1;
        if is_up {
            to = from.saturating_sub(1);
        }
        if to < note.blocks.len() {
            note.blocks.swap(from, to);
        }
    }

    pub fn neighbour(&self, id: u32, is_down: bool) -> Option<u32> {
        let note = self.open_note()?;
        let index = note.blocks.iter().position(|block| block.id == id)?;
        let mut target = index.checked_sub(1);
        if is_down {
            target = Some(index + 1);
        }
        note.blocks.get(target?).map(|block| block.id)
    }
}
