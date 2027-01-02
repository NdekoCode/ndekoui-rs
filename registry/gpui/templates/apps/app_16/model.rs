use crate::components::ui::avatar_art::{ArtOptions, ArtStyle, FaceChoices, FaceFeature, PALETTES};

use super::data::{SEEDS, SHAPES, SIZES, TABS};

const SHELF_LIMIT: usize = 12;

const PAST_LIMIT: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tab {
    Style,
    Colors,
    Shape,
    Feature(FaceFeature),
}

impl Tab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Style => "Style",
            Self::Colors => "Colors",
            Self::Shape => "Shape",
            Self::Feature(feature) => feature.label(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub index: usize,
    pub label: String,
    pub art: ArtOptions,
    pub is_chosen: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Keepsake {
    pub id: u32,
    pub art: ArtOptions,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Studio {
    art: ArtOptions,
    past: Vec<ArtOptions>,
    future: Vec<ArtOptions>,
    pub shelf: Vec<Keepsake>,
    next_keepsake: u32,
    rolls: usize,
    typing: bool,
    pub tab: Tab,
    pub size: u32,
    pub spoken: String,
}

fn drawn(seed: usize, style: ArtStyle, palette: usize) -> ArtOptions {
    ArtOptions::new(SEEDS[seed], style).with_palette(palette)
}

impl Studio {
    pub fn new() -> Self {
        let shelf = [
            drawn(3, ArtStyle::Critter, 2),
            drawn(6, ArtStyle::Pixel, 4),
            drawn(9, ArtStyle::Rings, 0),
        ];
        let shelf = shelf.into_iter().zip(1..);
        Self {
            art: drawn(0, ArtStyle::Face, 1),
            past: Vec::new(),
            future: Vec::new(),
            shelf: shelf.map(|(art, id)| Keepsake { id, art }).collect(),
            next_keepsake: 4,
            rolls: 0,
            typing: false,
            tab: Tab::Style,
            size: 256,
            spoken: String::new(),
        }
    }

    pub fn art(&self) -> ArtOptions {
        self.art.clone()
    }

    pub fn has_face(&self) -> bool {
        self.art.style == ArtStyle::Face
    }

    pub fn tabs(&self) -> Vec<Tab> {
        let tabs = TABS.into_iter();
        let shown = tabs.filter(|tab| {
            let is_general = !matches!(tab, Tab::Feature(_));
            is_general || self.has_face()
        });
        shown.collect()
    }

    fn change(&mut self, art: ArtOptions) {
        if art == self.art {
            return;
        }
        let before = std::mem::replace(&mut self.art, art);
        self.past.push(before);
        if self.past.len() > PAST_LIMIT {
            self.past.remove(0);
        }
        self.future.clear();
        self.typing = false;
        self.leave_hidden_tab();
    }

    fn leave_hidden_tab(&mut self) {
        let is_tab_shown = self.tabs().contains(&self.tab);
        if !is_tab_shown {
            self.tab = Tab::Style;
        }
    }

    pub fn rename(&mut self, name: String) {
        if self.typing {
            self.art.seed = name;
            return;
        }
        let mut art = self.art();
        art.seed = name;
        self.change(art);
        self.typing = true;
    }

    pub fn choices(&self) -> Vec<Choice> {
        match self.tab {
            Tab::Style => self.style_choices(),
            Tab::Colors => self.color_choices(),
            Tab::Shape => self.shape_choices(),
            Tab::Feature(feature) => self.feature_choices(feature),
        }
    }

    fn style_choices(&self) -> Vec<Choice> {
        let styles = ArtStyle::ALL.into_iter().enumerate();
        let choices = styles.map(|(index, style)| Choice {
            index,
            label: style.label().to_string(),
            art: self.with_style(style),
            is_chosen: self.art.style == style,
        });
        choices.collect()
    }

    fn with_style(&self, style: ArtStyle) -> ArtOptions {
        let mut art = self.art();
        art.style = style;
        art
    }

    fn color_choices(&self) -> Vec<Choice> {
        let palettes = PALETTES.iter().enumerate();
        let choices = palettes.map(|(index, palette)| Choice {
            index,
            label: palette.name.to_string(),
            art: self.art().with_palette(index),
            is_chosen: self.art.palette_index() == index,
        });
        choices.collect()
    }

    fn shape_choices(&self) -> Vec<Choice> {
        let shapes = SHAPES.into_iter().enumerate();
        let choices = shapes.map(|(index, (shape, label))| Choice {
            index,
            label: label.to_string(),
            art: self.art().with_shape(shape),
            is_chosen: self.art.shape == shape,
        });
        choices.collect()
    }

    fn feature_choices(&self, feature: FaceFeature) -> Vec<Choice> {
        let current = self.art.face.of(feature, &self.art.seed);
        let labels = feature.choices().iter().enumerate();
        let choices = labels.map(|(index, label)| Choice {
            index,
            label: (*label).to_string(),
            art: self.with_feature(feature, index),
            is_chosen: current == index,
        });
        choices.collect()
    }

    fn with_feature(&self, feature: FaceFeature, index: usize) -> ArtOptions {
        let face = self.art.face.with(feature, index);
        self.art().with_face(face)
    }

    pub fn choose(&mut self, index: usize) {
        let choices = self.choices();
        if let Some(choice) = choices.into_iter().nth(index) {
            self.spoken = format!("{}: {}", self.tab.label(), choice.label);
            self.change(choice.art);
        }
    }

    pub fn move_tab(&mut self, step: isize) {
        let tabs = self.tabs();
        let current = tabs.iter().position(|tab| *tab == self.tab);
        let place = current.unwrap_or(0) as isize + step;
        let count = tabs.len() as isize;
        let next = place.rem_euclid(count) as usize;
        self.tab = tabs[next];
    }

    pub fn roll(&mut self) {
        self.rolls += 1;
        let seed = self.rolls * 5 % SEEDS.len();
        let mut art = self.art().with_palette(self.rolls * 7 % PALETTES.len());
        art.seed = SEEDS[seed].to_string();
        art.face = self.rolled_face();
        self.change(art);
        self.spoken = format!("{} appears", SEEDS[seed]);
    }

    fn rolled_face(&self) -> FaceChoices {
        let features = FaceFeature::ALL.into_iter().zip(1..);
        let mut face = FaceChoices::default();
        for (feature, weight) in features {
            let count = feature.choices().len();
            face = face.with(feature, (self.rolls * weight + weight) % count);
        }
        face
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    fn step(&mut self, art: ArtOptions) -> ArtOptions {
        self.typing = false;
        let left = std::mem::replace(&mut self.art, art);
        self.leave_hidden_tab();
        left
    }

    pub fn undo(&mut self) {
        let Some(art) = self.past.pop() else {
            return;
        };
        let left = self.step(art);
        self.future.push(left);
        self.spoken = "Undone".to_string();
    }

    pub fn redo(&mut self) {
        let Some(art) = self.future.pop() else {
            return;
        };
        let left = self.step(art);
        self.past.push(left);
        self.spoken = "Done again".to_string();
    }

    pub fn is_kept(&self) -> bool {
        self.shelf.iter().any(|kept| kept.art == self.art)
    }

    pub fn keep(&mut self) {
        if self.is_kept() {
            return;
        }
        let id = self.next_keepsake;
        self.next_keepsake += 1;
        self.shelf.insert(
            0,
            Keepsake {
                id,
                art: self.art.clone(),
            },
        );
        self.shelf.truncate(SHELF_LIMIT);
        self.spoken = "Kept on the shelf".to_string();
    }

    pub fn take(&mut self, id: u32) {
        let mut shelf = self.shelf.iter();
        let found = shelf.find(|kept| kept.id == id).cloned();
        if let Some(kept) = found {
            self.change(kept.art);
        }
    }

    pub fn drop_kept(&mut self, id: u32) {
        self.shelf.retain(|kept| kept.id != id);
        self.spoken = "Removed from the shelf".to_string();
    }

    pub fn file_name(&self) -> String {
        let name = self.art.seed.trim().to_lowercase();
        if name.is_empty() {
            return "avatar.svg".to_string();
        }
        format!("{}.svg", name.replace(' ', "-"))
    }

    pub fn change_size(&mut self, label: &str) {
        let mut sizes = SIZES.into_iter();
        if let Some((_, size)) = sizes.find(|(name, _)| *name == label) {
            self.size = size;
        }
    }

    pub fn press_key(&mut self, key: &str) {
        match key {
            "r" | "R" => self.roll(),
            "s" | "S" => self.keep(),
            "[" => self.move_tab(-1),
            "]" => self.move_tab(1),
            _ => {}
        }
    }
}

pub fn keep_label_of(is_kept: bool) -> &'static str {
    if is_kept {
        return "On the shelf";
    }
    "Keep this one"
}

pub fn greeting_of(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        return "Hello".to_string();
    }
    format!("Hello from {name}")
}
