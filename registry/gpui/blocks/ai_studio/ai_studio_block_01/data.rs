use crate::components::lib::words::words_of;

pub const MODELS: [(&str, f64); 3] = [
    ("Alder Large", 9.0),
    ("Alder Small", 1.2),
    ("Birch Mini", 0.4),
];

#[derive(Clone, PartialEq)]
pub struct Prompt {
    pub name: &'static str,
    pub system: String,
    pub input: String,
}

#[derive(Clone, PartialEq)]
pub struct Settings {
    pub model: String,
    pub temperature: f64,
    pub longest: usize,
}

#[derive(Clone, PartialEq)]
pub struct Run {
    pub number: usize,
    pub prompt: usize,
    pub settings: Settings,
    pub text: String,
    pub is_stopped: bool,
}

const REPLIES: [(&str, &str); 3] = [
    (
        "The parcel left on Tuesday and is now in Bergen. It should reach you tomorrow before noon. If it does not, answer this message and we send a new one the same day.",
        "Good news from the road: your parcel slept in Bergen last night and travels again this morning. Expect it tomorrow before noon. If the door stays quiet, write to us and a second one leaves at once.",
    ),
    (
        "Decided: the show opens on the twelfth. To do: Mara sends the invitations, Jonas hangs the lights on the tenth. Left open: the music.",
        "The show opens on the twelfth, that much is settled. Mara takes the invitations and Jonas the lights. The music waits for next week, when everyone has slept.",
    ),
    (
        "A stoneware mug that keeps coffee warm for the length of a meeting. Holds 30 centilitres, goes in the dishwasher, made in small batches in Oslo.",
        "Heavy enough to feel like a friend, small enough for one hand. This mug is thrown in Oslo, thirty centilitres at a time, and forgives the dishwasher.",
    ),
];

pub fn starting_prompts() -> Vec<Prompt> {
    vec![
        Prompt {
            name: "Parcel reply",
            system: "You answer customers of a small shop. Be brief and exact.".to_string(),
            input: "Where is my parcel? I ordered on Monday.".to_string(),
        },
        Prompt {
            name: "Meeting notes",
            system: "Turn a transcript into decisions, actions and open points.".to_string(),
            input: "We open on the twelfth. Mara sends the invitations, Jonas hangs the lights."
                .to_string(),
        },
        Prompt {
            name: "Product text",
            system: "Describe products plainly. Two sentences at most.".to_string(),
            input: "Stoneware mug, 30 cl, made in Oslo.".to_string(),
        },
    ]
}

pub fn starting_settings() -> Settings {
    Settings {
        model: MODELS[1].0.to_string(),
        temperature: 0.4,
        longest: 40,
    }
}

pub fn reply_of(prompt: usize, settings: &Settings) -> Vec<String> {
    let (steady, loose) = REPLIES[prompt % REPLIES.len()];
    let text = match settings.temperature > 0.9 {
        true => loose,
        false => steady,
    };
    let mut words = words_of(text);
    words.truncate(settings.longest);
    words
}

pub fn is_cut(prompt: usize, settings: &Settings, words: usize) -> bool {
    let full = Settings {
        longest: usize::MAX,
        ..settings.clone()
    };
    words < reply_of(prompt, &full).len()
}

fn price_of(model: &str) -> f64 {
    let found = MODELS.iter().find(|(name, _)| *name == model);
    found.map_or(0.0, |(_, price)| *price)
}

pub fn cost_of(run: &Run) -> f64 {
    let tokens = run.text.len() as f64 / 4.0;
    tokens * price_of(&run.settings.model) / 1_000_000.0
}

pub fn cost_label_of(cost: f64) -> String {
    format!("${cost:.6}")
}

pub fn temperature_label_of(temperature: f64) -> String {
    format!("{temperature:.1}")
}
