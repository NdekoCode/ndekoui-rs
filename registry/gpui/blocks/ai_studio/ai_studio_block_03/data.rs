use ndekoui_gpui::prelude::*;

pub const STYLES: [&str; 4] = ["Watercolour", "Paper cut", "Photograph", "Ink"];

pub const RATIOS: [(&str, &str); 3] = [("square", "Square"), ("wide", "Wide"), ("tall", "Tall")];

pub const IDEAS: [&str; 3] = [
    "Hills behind a small harbour",
    "First snow on the pass",
    "Late summer over the fields",
];

#[derive(Clone, PartialEq)]
pub struct Shot {
    pub id: usize,
    pub seed: u32,
    pub prompt: String,
    pub style: String,
    pub ratio: String,
    pub is_kept: bool,
}

#[derive(Clone, PartialEq)]
pub struct Order {
    pub prompt: String,
    pub style: String,
    pub ratio: String,
    pub count: usize,
    pub seed: u32,
}

pub fn starting_order() -> Order {
    Order {
        prompt: IDEAS[0].to_string(),
        style: STYLES[0].to_string(),
        ratio: RATIOS[0].0.to_string(),
        count: 4,
        seed: 100,
    }
}

pub fn shots_of(order: &Order, first_id: usize) -> Vec<Shot> {
    let mut shots = Vec::new();
    for place in 0..order.count {
        shots.push(Shot {
            id: first_id + place,
            seed: order.seed + place as u32 * 17,
            prompt: order.prompt.clone(),
            style: order.style.clone(),
            ratio: order.ratio.clone(),
            is_kept: false,
        });
    }
    shots
}

pub fn starting_shots() -> Vec<Shot> {
    let mut shots = shots_of(&starting_order(), 0);
    if let Some(first) = shots.first_mut() {
        first.is_kept = true;
    }
    shots
}

pub fn next_id_of(shots: &[Shot]) -> usize {
    let highest = shots.iter().map(|shot| shot.id).max();
    highest.map_or(0, |highest| highest + 1)
}

pub fn ratio_look_of(ratio: &str) -> Look {
    match ratio {
        "wide" => Look::new().aspect_ratio(16.0 / 9.0),
        "tall" => Look::new().aspect_ratio(3.0 / 4.0),
        _ => Look::new().aspect_square(),
    }
}

pub fn ratio_label_of(ratio: &str) -> &'static str {
    let found = RATIOS.iter().find(|(value, _)| *value == ratio);
    found.map_or("Square", |(_, label)| label)
}

pub fn alt_of(shot: &Shot) -> String {
    format!("{}, {}, seed {}", shot.prompt, shot.style, shot.seed)
}

pub fn listed(shots: &[Shot], shows_kept: bool) -> Vec<Shot> {
    let wanted = shots.iter().filter(|shot| shot.is_kept || !shows_kept);
    wanted.rev().cloned().collect()
}

pub fn shot_with(shots: &[Shot], id: Option<usize>) -> Option<Shot> {
    let id = id?;
    let found = shots.iter().find(|shot| shot.id == id);
    found.cloned()
}

pub fn with_kept(shots: &[Shot], id: usize) -> Vec<Shot> {
    let mut next = shots.to_vec();
    for shot in next.iter_mut() {
        if shot.id == id {
            shot.is_kept = !shot.is_kept;
        }
    }
    next
}
