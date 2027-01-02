use super::data::{IDEAS, STARTING_CREDITS, starting_batches};
use super::picture::{PALETTES, RATIOS, Ratio, Recipe, STYLES, Style};

const PROGRESS_STEP: u32 = 4;

pub const COUNTS: [u32; 3] = [1, 2, 4];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shelf {
    Generations,
    Collection,
}

pub const SHELVES: [Shelf; 2] = [Shelf::Generations, Shelf::Collection];

impl Shelf {
    pub fn label(self) -> &'static str {
        match self {
            Self::Generations => "Generations",
            Self::Collection => "Collection",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub id: u32,
    pub seed: u32,
    pub is_saved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub id: u32,
    pub prompt: String,
    pub recipe: Recipe,
    pub images: Vec<Image>,
    pub progress: u32,
    pub parent: Option<u32>,
}

impl Batch {
    pub fn is_running(&self) -> bool {
        self.progress < 100
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub id: u32,
    pub seed: u32,
    pub prompt: String,
    pub recipe: Recipe,
    pub progress: u32,
    pub is_saved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchRow {
    pub id: u32,
    pub prompt: String,
    pub line: String,
    pub is_running: bool,
    pub pictures: Vec<Picture>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Studio {
    pub shelf: Shelf,
    pub batches: Vec<Batch>,
    pub prompt: String,
    pub prompt_error: Option<String>,
    pub recipe: Recipe,
    pub count: u32,
    pub credits: u32,
    pub open: Option<u32>,
    pub is_settings_open: bool,
    pub idea: usize,
    pub spoken: String,
    next_seed: u32,
}

impl Studio {
    pub fn new() -> Self {
        Self {
            shelf: Shelf::Generations,
            batches: starting_batches(),
            prompt: String::new(),
            prompt_error: None,
            recipe: Recipe {
                style: Style::Cutout,
                ratio: Ratio::Square,
                palette: 1,
                detail: 5,
            },
            count: 4,
            credits: STARTING_CREDITS,
            open: None,
            is_settings_open: false,
            idea: 0,
            spoken: String::new(),
            next_seed: 211,
        }
    }

    pub fn show_shelf(&mut self, label: &str) {
        let found = SHELVES.into_iter().find(|shelf| shelf.label() == label);
        self.shelf = found.unwrap_or(self.shelf);
        self.open = None;
    }

    pub fn change_style(&mut self, label: &str) {
        let found = STYLES.into_iter().find(|style| style.label() == label);
        self.recipe.style = found.unwrap_or(self.recipe.style);
    }

    pub fn change_ratio(&mut self, id: &str) {
        let found = RATIOS.into_iter().find(|ratio| ratio.id() == id);
        self.recipe.ratio = found.unwrap_or(self.recipe.ratio);
    }

    pub fn change_palette(&mut self, palette: usize) {
        self.recipe.palette = palette.min(PALETTES.len() - 1);
    }

    pub fn change_detail(&mut self, detail: f64) {
        self.recipe.detail = detail.round().clamp(1.0, 9.0) as u32;
    }

    pub fn change_count(&mut self, id: &str) {
        let found = COUNTS.into_iter().find(|count| count.to_string() == id);
        self.count = found.unwrap_or(self.count);
    }

    pub fn change_prompt(&mut self, text: String) {
        self.prompt = text;
        self.prompt_error = None;
    }

    pub fn take_idea(&mut self) {
        self.prompt = IDEAS[self.idea].to_string();
        self.prompt_error = None;
        self.idea = (self.idea + 1) % IDEAS.len();
    }

    pub fn is_running(&self) -> bool {
        self.batches.iter().any(Batch::is_running)
    }

    pub fn cost_label(&self) -> String {
        format!("{} of {} credits", self.count, self.credits)
    }

    pub fn generate(&mut self) {
        let prompt = self.prompt.trim().to_string();
        if prompt.is_empty() {
            self.prompt_error = Some("Describe the picture first".to_string());
            return;
        }
        let was_started = self.start(prompt, self.recipe, self.count, None);
        if was_started {
            self.prompt.clear();
            self.shelf = Shelf::Generations;
            self.open = None;
        }
    }

    fn start(&mut self, prompt: String, recipe: Recipe, count: u32, parent: Option<u32>) -> bool {
        if self.is_running() {
            return false;
        }
        if count > self.credits {
            self.prompt_error = Some(format!(
                "{} credits left, pick fewer pictures",
                self.credits
            ));
            return false;
        }
        self.credits -= count;
        let ids = self.batches.iter().map(|batch| batch.id);
        let id = ids.max().unwrap_or(0) + 1;
        let mut images = Vec::new();
        for place in 1..=count {
            self.next_seed += 17;
            images.push(Image {
                id: id * 10 + place,
                seed: self.next_seed,
                is_saved: false,
            });
        }
        let batch = Batch {
            id,
            prompt,
            recipe,
            images,
            progress: 0,
            parent,
        };
        self.batches.insert(0, batch);
        self.spoken = "Drawing started".to_string();
        true
    }

    pub fn beat(&mut self) {
        let running = self.batches.iter_mut().find(|batch| batch.is_running());
        let Some(batch) = running else {
            return;
        };
        let next = batch.progress + PROGRESS_STEP;
        batch.progress = next.min(100);
        if batch.progress == 100 {
            self.spoken = "Pictures are ready".to_string();
        }
    }

    pub fn cancel(&mut self) {
        let running = self.batches.iter().position(Batch::is_running);
        let Some(place) = running else {
            return;
        };
        let batch = self.batches.remove(place);
        self.credits += batch.images.len() as u32;
        self.spoken = "Drawing cancelled, credits returned".to_string();
    }

    pub fn batch_rows(&self) -> Vec<BatchRow> {
        self.batches.iter().map(batch_row_of).collect()
    }

    pub fn saved_pictures(&self) -> Vec<Picture> {
        let pictures = self.batches.iter().flat_map(pictures_of);
        pictures.filter(|picture| picture.is_saved).collect()
    }

    fn walked_pictures(&self) -> Vec<Picture> {
        if self.shelf == Shelf::Collection {
            return self.saved_pictures();
        }
        let done = self.batches.iter().filter(|batch| !batch.is_running());
        done.flat_map(pictures_of).collect()
    }

    pub fn open_picture(&self) -> Option<Picture> {
        let id = self.open?;
        let mut pictures = self.batches.iter().flat_map(pictures_of);
        pictures.find(|picture| picture.id == id)
    }

    pub fn show(&mut self, id: u32) {
        self.open = Some(id);
    }

    pub fn close(&mut self) {
        self.open = None;
        self.is_settings_open = false;
    }

    pub fn step(&mut self, step: i64) {
        let pictures = self.walked_pictures();
        let place = pictures
            .iter()
            .position(|picture| Some(picture.id) == self.open);
        let Some(place) = place else {
            return;
        };
        let last = pictures.len() as i64 - 1;
        let next = (place as i64 + step).clamp(0, last);
        self.open = Some(pictures[next as usize].id);
    }

    pub fn toggle_saved(&mut self, id: u32) {
        let mut images = self
            .batches
            .iter_mut()
            .flat_map(|batch| batch.images.iter_mut());
        let Some(image) = images.find(|image| image.id == id) else {
            return;
        };
        image.is_saved = !image.is_saved;
        let message = saved_message_of(image.is_saved);
        self.spoken = message.to_string();
    }

    pub fn make_variations(&mut self) {
        let Some(picture) = self.open_picture() else {
            return;
        };
        let was_started = self.start(picture.prompt, picture.recipe, 4, Some(picture.id));
        if was_started {
            self.shelf = Shelf::Generations;
            self.open = None;
        }
    }

    pub fn can_vary(&self) -> bool {
        !self.is_running() && self.credits >= 4
    }

    pub fn reuse(&mut self) {
        let Some(picture) = self.open_picture() else {
            return;
        };
        self.prompt = picture.prompt;
        self.recipe = picture.recipe;
        self.prompt_error = None;
        self.open = None;
        self.spoken = "Prompt and settings copied".to_string();
    }

    pub fn remove(&mut self) {
        let Some(id) = self.open else {
            return;
        };
        for batch in &mut self.batches {
            batch.images.retain(|image| image.id != id);
        }
        self.batches.retain(|batch| !batch.images.is_empty());
        self.open = None;
        self.spoken = "Picture deleted".to_string();
    }
}

fn saved_message_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Added to the collection";
    }
    "Removed from the collection"
}

fn pictures_of(batch: &Batch) -> Vec<Picture> {
    let images = batch.images.iter();
    let pictures = images.map(|image| Picture {
        id: image.id,
        seed: image.seed,
        prompt: batch.prompt.clone(),
        recipe: batch.recipe,
        progress: batch.progress,
        is_saved: image.is_saved,
    });
    pictures.collect()
}

fn batch_row_of(batch: &Batch) -> BatchRow {
    BatchRow {
        id: batch.id,
        prompt: batch.prompt.clone(),
        line: batch_line_of(batch),
        is_running: batch.is_running(),
        pictures: pictures_of(batch),
    }
}

fn batch_line_of(batch: &Batch) -> String {
    if batch.is_running() {
        return format!("Drawing, {}%", batch.progress);
    }
    let style = batch.recipe.style.label();
    let ratio = batch.recipe.ratio.id();
    let palette = PALETTES[batch.recipe.palette].0;
    let line = format!("{style}, {palette}, {ratio}");
    match batch.parent {
        Some(parent) => format!("{line}, variations of picture {parent}"),
        None => line,
    }
}
