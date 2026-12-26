use super::data::first_screens;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Title,
    Text,
    Note,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Middle,
    End,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    pub id: u32,
    pub kind: Kind,
    pub text: String,
    pub scale: Scale,
    pub align: Align,
    pub is_visible: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    pub id: u32,
    pub name: &'static str,
    pub layers: Vec<Layer>,
}

pub const KINDS: [Kind; 3] = [Kind::Title, Kind::Text, Kind::Note];

pub const SCALES: [Scale; 3] = [Scale::Small, Scale::Medium, Scale::Large];

pub const ALIGNS: [Align; 3] = [Align::Start, Align::Middle, Align::End];

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Title => "Title",
            Self::Text => "Text",
            Self::Note => "Note",
        }
    }
}

impl Scale {
    pub fn label(self) -> &'static str {
        match self {
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }
}

impl Align {
    pub fn label(self) -> &'static str {
        match self {
            Self::Start => "Left",
            Self::Middle => "Center",
            Self::End => "Right",
        }
    }
}

pub fn scale_named(label: &str) -> Scale {
    let mut scales = SCALES.into_iter();
    let found = scales.find(|scale| scale.label() == label);
    found.unwrap_or(Scale::Medium)
}

pub fn align_named(label: &str) -> Align {
    let mut aligns = ALIGNS.into_iter();
    let found = aligns.find(|align| align.label() == label);
    found.unwrap_or(Align::Start)
}

#[derive(Clone, Debug, PartialEq)]
struct Moment {
    screens: Vec<Screen>,
    screen_id: u32,
    selected: Option<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Editor {
    pub screens: Vec<Screen>,
    screen_id: u32,
    pub selected: Option<u32>,
    past: Vec<Moment>,
    typing: Option<u32>,
    next_id: u32,
    pub spoken: String,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            screens: first_screens(),
            screen_id: 1,
            selected: Some(1),
            past: Vec::new(),
            typing: None,
            next_id: 9,
            spoken: String::new(),
        }
    }

    fn index(&self) -> usize {
        let mut screens = self.screens.iter();
        let found = screens.position(|screen| screen.id == self.screen_id);
        found.unwrap_or(0)
    }

    pub fn screen(&self) -> Screen {
        self.screens[self.index()].clone()
    }

    pub fn is_open(&self, id: u32) -> bool {
        self.screen_id == id
    }

    pub fn open(&mut self, id: u32) {
        self.screen_id = id;
        self.typing = None;
        let screen = self.screen();
        self.selected = screen.layers.first().map(|layer| layer.id);
    }

    pub fn select(&mut self, id: u32) {
        self.selected = Some(id);
        self.typing = None;
    }

    pub fn layer(&self) -> Option<Layer> {
        let id = self.selected?;
        let screen = self.screen();
        screen.layers.into_iter().find(|layer| layer.id == id)
    }

    fn remember(&mut self) {
        self.past.push(Moment {
            screens: self.screens.clone(),
            screen_id: self.screen_id,
            selected: self.selected,
        });
        self.typing = None;
    }

    fn change(&mut self, id: u32, apply: impl FnOnce(&mut Layer)) {
        let index = self.index();
        let mut layers = self.screens[index].layers.iter_mut();
        if let Some(layer) = layers.find(|layer| layer.id == id) {
            apply(layer);
        }
    }

    fn change_selected(&mut self, apply: impl FnOnce(&mut Layer)) {
        let Some(id) = self.selected else {
            return;
        };
        self.remember();
        self.change(id, apply);
    }

    pub fn change_text(&mut self, text: String) {
        let Some(id) = self.selected else {
            return;
        };
        let is_same_run = self.typing == Some(id);
        if !is_same_run {
            self.remember();
            self.typing = Some(id);
        }
        self.change(id, |layer| layer.text = text);
    }

    pub fn change_scale(&mut self, scale: Scale) {
        self.change_selected(|layer| layer.scale = scale);
    }

    pub fn change_align(&mut self, align: Align) {
        self.change_selected(|layer| layer.align = align);
    }

    pub fn toggle_visible(&mut self, id: u32) {
        self.remember();
        self.change(id, |layer| layer.is_visible = !layer.is_visible);
    }

    fn place(&self) -> Option<usize> {
        let id = self.selected?;
        let layers = &self.screens[self.index()].layers;
        layers.iter().position(|layer| layer.id == id)
    }

    pub fn can_move_up(&self) -> bool {
        self.place().is_some_and(|place| place > 0)
    }

    pub fn can_move_down(&self) -> bool {
        let last = self.screens[self.index()].layers.len();
        self.place().is_some_and(|place| place + 1 < last)
    }

    fn swap(&mut self, from: usize, to: usize) {
        self.remember();
        let index = self.index();
        self.screens[index].layers.swap(from, to);
    }

    pub fn move_up(&mut self) {
        if !self.can_move_up() {
            return;
        }
        if let Some(place) = self.place() {
            self.swap(place, place - 1);
        }
    }

    pub fn move_down(&mut self) {
        if !self.can_move_down() {
            return;
        }
        if let Some(place) = self.place() {
            self.swap(place, place + 1);
        }
    }

    pub fn add(&mut self, kind: Kind) {
        self.remember();
        let id = self.next_id;
        self.next_id += 1;
        let index = self.index();
        self.screens[index].layers.push(Layer {
            id,
            kind,
            text: format!("New {}", kind.label().to_lowercase()),
            scale: Scale::Medium,
            align: Align::Start,
            is_visible: true,
        });
        self.selected = Some(id);
        self.spoken = format!("{} added", kind.label());
    }

    pub fn remove(&mut self) {
        let Some(id) = self.selected else {
            return;
        };
        self.remember();
        let index = self.index();
        self.screens[index].layers.retain(|layer| layer.id != id);
        self.selected = None;
        self.spoken = "Layer removed".to_string();
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn undo(&mut self) {
        let Some(moment) = self.past.pop() else {
            return;
        };
        self.screens = moment.screens;
        self.screen_id = moment.screen_id;
        self.selected = moment.selected;
        self.typing = None;
        self.spoken = "Last change undone".to_string();
    }
}
