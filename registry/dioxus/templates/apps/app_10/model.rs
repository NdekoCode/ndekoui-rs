use super::answers::{Request, answer_to};
use super::data::{
    FILES, MODELS, Model, PROJECTS, ProjectFile, starting_chats, starting_documents,
};
use super::format::{count_label_of, title_from, word_count_of};

const NEW_CHAT: &str = "New chat";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Heading,
    Text,
    Point,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub project: usize,
    pub versions: Vec<Vec<Block>>,
    pub place: usize,
}

impl Document {
    pub fn blocks(&self) -> &[Block] {
        self.versions.get(self.place).map_or(&[], Vec::as_slice)
    }

    fn save(&mut self, blocks: Vec<Block>) {
        self.versions.truncate(self.place + 1);
        self.versions.push(blocks);
        self.place = self.versions.len() - 1;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Author {
    Person,
    Model,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub author: Author,
    pub text: String,
    pub quote: Option<String>,
    pub files: Vec<u32>,
    pub version: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chat {
    pub id: u32,
    pub project: usize,
    pub title: String,
    pub turns: Vec<Turn>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stream {
    pub chat: u32,
    pub words: Vec<String>,
    pub shown: usize,
    pub blocks: Option<Vec<Block>>,
}

impl Stream {
    fn text(&self) -> String {
        self.words[..self.shown].join(" ")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatRow {
    pub id: u32,
    pub title: String,
    pub is_open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileRow {
    pub file: &'static ProjectFile,
    pub is_attached: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Studio {
    pub project: usize,
    pub chats: Vec<Chat>,
    pub chat: u32,
    pub documents: Vec<Document>,
    pub draft: String,
    pub attached: Vec<u32>,
    pub quote: Option<String>,
    pub model: &'static str,
    pub stream: Option<Stream>,
    pub is_side_open: bool,
    pub is_canvas_open: bool,
    pub editing: Option<usize>,
    pub edit_text: String,
    pub spoken: String,
}

impl Studio {
    pub fn new() -> Self {
        Self {
            project: 0,
            chats: starting_chats(),
            chat: 1,
            documents: starting_documents(),
            draft: String::new(),
            attached: Vec::new(),
            quote: None,
            model: MODELS[0].id,
            stream: None,
            is_side_open: false,
            is_canvas_open: false,
            editing: None,
            edit_text: String::new(),
            spoken: String::new(),
        }
    }

    pub fn open_project(&mut self, project: usize) {
        if project == self.project {
            return;
        }
        self.stop();
        self.project = project;
        self.attached.clear();
        self.quote = None;
        self.editing = None;
        let first = self.chats.iter().find(|chat| chat.project == project);
        if let Some(chat) = first {
            self.chat = chat.id;
        }
    }

    pub fn open_chat(&mut self, id: u32) {
        self.stop();
        self.chat = id;
        self.is_side_open = false;
    }

    pub fn start_chat(&mut self) {
        self.stop();
        self.is_side_open = false;
        let project = self.project;
        let empty = self.chats.iter().find(|chat| {
            let is_here = chat.project == project;
            is_here && chat.turns.is_empty()
        });
        if let Some(chat) = empty {
            self.chat = chat.id;
            return;
        }
        let ids = self.chats.iter().map(|chat| chat.id);
        let id = ids.max().unwrap_or(0) + 1;
        let chat = Chat {
            id,
            project,
            title: NEW_CHAT.to_string(),
            turns: Vec::new(),
        };
        self.chats.insert(0, chat);
        self.chat = id;
    }

    pub fn chat_rows(&self) -> Vec<ChatRow> {
        let own = self
            .chats
            .iter()
            .filter(|chat| chat.project == self.project);
        let rows = own.map(|chat| ChatRow {
            id: chat.id,
            title: chat.title.clone(),
            is_open: chat.id == self.chat,
        });
        rows.collect()
    }

    pub fn file_rows(&self) -> Vec<FileRow> {
        let own = FILES.iter().filter(|file| file.project == self.project);
        let rows = own.map(|file| FileRow {
            file,
            is_attached: self.attached.contains(&file.id),
        });
        rows.collect()
    }

    pub fn attached_files(&self) -> Vec<&'static ProjectFile> {
        let files = FILES.iter();
        files
            .filter(|file| self.attached.contains(&file.id))
            .collect()
    }

    pub fn toggle_file(&mut self, id: u32) {
        if self.attached.contains(&id) {
            self.attached.retain(|attached| *attached != id);
            return;
        }
        self.attached.push(id);
    }

    fn current_chat(&self) -> Option<&Chat> {
        self.chats.iter().find(|chat| chat.id == self.chat)
    }

    pub fn chat_title(&self) -> String {
        self.current_chat()
            .map_or_else(String::new, |chat| chat.title.clone())
    }

    pub fn turns(&self) -> Vec<Turn> {
        self.current_chat()
            .map_or_else(Vec::new, |chat| chat.turns.clone())
    }

    pub fn model(&self) -> &'static Model {
        let found = MODELS.iter().find(|model| model.id == self.model);
        found.unwrap_or(&MODELS[0])
    }

    pub fn change_model(&mut self, id: &str) {
        let found = MODELS.iter().find(|model| model.id == id);
        if let Some(model) = found {
            self.model = model.id;
        }
    }

    pub fn can_send(&self) -> bool {
        let has_words = !self.draft.trim().is_empty();
        has_words && self.stream.is_none()
    }

    pub fn use_suggestion(&mut self, text: &str) {
        self.draft = text.to_string();
        self.send();
    }

    pub fn send(&mut self) {
        if !self.can_send() {
            return;
        }
        self.save_editing();
        let prompt = self.draft.trim().to_string();
        let quote = self.quote.take();
        let files = std::mem::take(&mut self.attached);
        let answer = answer_to(&Request {
            prompt: &prompt,
            quote: quote.as_deref(),
            files: &files,
            project: self.project,
            blocks: self.document().blocks(),
        });
        let words = answer.text.split(' ').map(str::to_string);
        self.stream = Some(Stream {
            chat: self.chat,
            words: words.collect(),
            shown: 0,
            blocks: answer.blocks,
        });
        let id = self.chat;
        let mut chats = self.chats.iter_mut();
        if let Some(chat) = chats.find(|chat| chat.id == id) {
            if chat.turns.is_empty() {
                chat.title = title_from(&prompt);
            }
            chat.turns.push(Turn {
                author: Author::Person,
                text: prompt,
                quote,
                files,
                version: None,
            });
        }
        self.draft.clear();
    }

    pub fn is_streaming(&self) -> bool {
        self.stream.is_some()
    }

    pub fn streamed_text(&self) -> String {
        self.stream.as_ref().map_or_else(String::new, Stream::text)
    }

    pub fn beat(&mut self) {
        let step = self.model().words_per_beat;
        let Some(stream) = self.stream.as_mut() else {
            return;
        };
        let next = stream.shown + step;
        stream.shown = next.min(stream.words.len());
        let is_done = stream.shown == stream.words.len();
        if is_done {
            self.finish();
        }
    }

    fn finish(&mut self) {
        let Some(stream) = self.stream.take() else {
            return;
        };
        let text = stream.text();
        let mut version = None;
        if let Some(blocks) = stream.blocks {
            let project = self.project;
            self.document_mut(project).save(blocks);
            version = Some(self.document().place + 1);
        }
        self.add_answer(stream.chat, text, version);
        self.spoken = "The answer is complete".to_string();
    }

    fn add_answer(&mut self, id: u32, text: String, version: Option<usize>) {
        let mut chats = self.chats.iter_mut();
        let Some(chat) = chats.find(|chat| chat.id == id) else {
            return;
        };
        chat.turns.push(Turn {
            author: Author::Model,
            text,
            quote: None,
            files: Vec::new(),
            version,
        });
    }

    pub fn stop(&mut self) {
        let Some(stream) = self.stream.take() else {
            return;
        };
        if stream.shown == 0 {
            return;
        }
        let text = format!("{} (stopped)", stream.text());
        self.add_answer(stream.chat, text, None);
    }

    pub fn document(&self) -> &Document {
        let found = self
            .documents
            .iter()
            .find(|document| document.project == self.project);
        found.unwrap_or(&self.documents[0])
    }

    fn document_mut(&mut self, project: usize) -> &mut Document {
        &mut self.documents[project]
    }

    pub fn canvas_blocks(&self) -> Vec<Block> {
        self.document().blocks().to_vec()
    }

    pub fn canvas_line(&self) -> String {
        let document = self.document();
        let words = word_count_of(document.blocks());
        let count = count_label_of(words, "word", "words");
        let place = document.place + 1;
        let versions = document.versions.len();
        format!("Version {place} of {versions}, {count}")
    }

    pub fn has_older(&self) -> bool {
        self.document().place > 0
    }

    pub fn has_newer(&self) -> bool {
        let document = self.document();
        document.place + 1 < document.versions.len()
    }

    pub fn show_version(&mut self, version: usize) {
        let project = self.project;
        let document = self.document_mut(project);
        let last = document.versions.len();
        document.place = version.clamp(1, last) - 1;
        self.editing = None;
        self.is_canvas_open = true;
    }

    pub fn show_older(&mut self) {
        let place = self.document().place;
        self.show_version(place);
    }

    pub fn show_newer(&mut self) {
        let place = self.document().place;
        self.show_version(place + 2);
    }

    pub fn ask_about(&mut self, index: usize) {
        let blocks = self.document().blocks();
        self.quote = blocks.get(index).map(|block| block.text.clone());
        self.is_canvas_open = false;
        self.spoken = "Passage added to your message".to_string();
    }

    pub fn start_editing(&mut self, index: usize) {
        if self.is_streaming() {
            return;
        }
        let blocks = self.document().blocks();
        let text = blocks.get(index).map(|block| block.text.clone());
        self.edit_text = text.unwrap_or_default();
        self.editing = Some(index);
    }

    pub fn stop_editing(&mut self) {
        self.editing = None;
    }

    pub fn save_editing(&mut self) {
        let Some(index) = self.editing.take() else {
            return;
        };
        let text = self.edit_text.trim().to_string();
        let mut blocks = self.canvas_blocks();
        let Some(block) = blocks.get_mut(index) else {
            return;
        };
        let is_same = block.text == text;
        if is_same || text.is_empty() {
            return;
        }
        block.text = text;
        let project = self.project;
        self.document_mut(project).save(blocks);
        self.spoken = "Saved as a new version".to_string();
    }

    pub fn escape(&mut self) {
        if self.editing.is_some() {
            self.stop_editing();
            return;
        }
        if self.is_canvas_open || self.is_side_open {
            self.is_canvas_open = false;
            self.is_side_open = false;
            return;
        }
        self.stop();
    }

    pub fn project_name(&self) -> &'static str {
        PROJECTS[self.project].name
    }
}
