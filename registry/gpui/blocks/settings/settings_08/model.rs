use crate::components::ui::avatar_art::{
    ArtOptions, ArtShape, ArtStyle, FaceChoices, FaceFeature, PALETTES,
};

pub const BIO_LIMIT: usize = 160;

pub const ZONES: [(&str, &str); 5] = [
    ("lisbon", "Lisbon, UTC"),
    ("berlin", "Berlin, UTC plus 1"),
    ("nairobi", "Nairobi, UTC plus 3"),
    ("montreal", "Montreal, UTC minus 5"),
    ("tokyo", "Tokyo, UTC plus 9"),
];

const SEEDS: [&str; 8] = [
    "marlow", "cedar", "pepper", "wren", "atlas", "juniper", "otter", "saffron",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub name: String,
    pub role: String,
    pub bio: String,
    pub zone: String,
    pub style: ArtStyle,
    pub palette: usize,
    seed: usize,
    face: FaceChoices,
}

impl Profile {
    fn first() -> Self {
        Self {
            name: "Marlow Finch".to_string(),
            role: "Product designer".to_string(),
            bio: "Draws maps at work and gardens at home. Ask me about type.".to_string(),
            zone: "lisbon".to_string(),
            style: ArtStyle::Face,
            palette: 1,
            seed: 0,
            face: FaceChoices::default(),
        }
    }

    pub fn art(&self) -> ArtOptions {
        let seed = self.art_seed();
        ArtOptions::new(seed, self.style)
            .with_palette(self.palette)
            .with_shape(ArtShape::Circle)
            .with_face(self.face)
    }

    fn art_seed(&self) -> String {
        if self.style == ArtStyle::Initials {
            return self.name.clone();
        }
        SEEDS[self.seed].to_string()
    }

    pub fn has_face(&self) -> bool {
        self.style == ArtStyle::Face
    }

    pub fn zone_label(&self) -> &'static str {
        let mut zones = ZONES.iter();
        let found = zones.find(|(id, _)| *id == self.zone);
        found.map_or("", |(_, label)| *label)
    }

    pub fn bio_length(&self) -> usize {
        self.bio.chars().count()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Editor {
    saved: Profile,
    pub draft: Profile,
    pub name_error: Option<String>,
    pub bio_error: Option<String>,
    pub spoken: String,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            saved: Profile::first(),
            draft: Profile::first(),
            name_error: None,
            bio_error: None,
            spoken: String::new(),
        }
    }

    pub fn is_changed(&self) -> bool {
        self.saved != self.draft
    }

    pub fn change_name(&mut self, name: String) {
        self.draft.name = name;
        self.name_error = None;
    }

    pub fn change_bio(&mut self, bio: String) {
        self.draft.bio = bio;
        self.bio_error = None;
    }

    pub fn change_style(&mut self, label: &str) {
        let mut styles = ArtStyle::ALL.into_iter();
        if let Some(style) = styles.find(|style| style.label() == label) {
            self.draft.style = style;
        }
    }

    pub fn shuffle(&mut self) {
        self.draft.seed = (self.draft.seed + 1) % SEEDS.len();
        self.draft.face = FaceChoices::default();
        self.spoken = "Another picture is shown".to_string();
    }

    pub fn change_palette(&mut self, palette: usize) {
        self.draft.palette = palette.min(PALETTES.len() - 1);
    }

    pub fn next_choice(&mut self, feature: FaceFeature) {
        let seed = self.draft.art_seed();
        let current = self.draft.face.of(feature, &seed);
        let next = (current + 1) % feature.choices().len();
        self.draft.face = self.draft.face.with(feature, next);
    }

    pub fn choice_label(&self, feature: FaceFeature) -> &'static str {
        let seed = self.draft.art_seed();
        let index = self.draft.face.of(feature, &seed);
        let label = feature.choices().get(index);
        label.copied().unwrap_or_default()
    }

    pub fn save(&mut self) -> bool {
        let has_name = !self.draft.name.trim().is_empty();
        let has_room = self.draft.bio_length() <= BIO_LIMIT;
        if !has_name {
            self.name_error = Some("Write the name people should see".to_string());
        }
        if !has_room {
            self.bio_error = Some(format!("Keep it under {BIO_LIMIT} characters"));
        }
        let is_ready = has_name && has_room;
        if is_ready {
            self.saved = self.draft.clone();
            self.spoken = "Profile saved".to_string();
        }
        is_ready
    }

    pub fn discard(&mut self) {
        self.draft = self.saved.clone();
        self.name_error = None;
        self.bio_error = None;
        self.spoken = "Changes discarded".to_string();
    }
}
