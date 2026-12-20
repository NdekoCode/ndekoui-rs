/// Where the eyes look.
#[derive(Clone, Copy)]
pub struct Gaze {
    /// From -1 (far left) to 1 (far right).
    pub x: f64,
    /// From -1 (up) to 1 (down).
    pub y: f64,
}

/// The phrase on show and how much of it is typed.
#[derive(Clone)]
pub struct PhraseView {
    pub index: usize,
    pub typed: String,
}

pub struct Hero {
    pub title_start: &'static str,
    pub description: &'static str,
    pub primary_action: &'static str,
    pub secondary_action: &'static str,
    pub agent_name: &'static str,
    pub agent_role: &'static str,
}

pub const HERO: Hero = Hero {
    title_start: "Hi, I'm Ida. I make",
    description: "Pip is my assistant. Ask it about my work, my rates, or when I am free to start something with you.",
    primary_action: "Ask Pip",
    secondary_action: "See the work",
    agent_name: "Pip",
    agent_role: "My assistant",
};

pub const PHRASES: [&str; 4] = [
    "short films about rivers",
    "zines for night owls",
    "small tools for writers",
    "podcasts about maps",
];

/// The first phrase, typed in full.
pub fn initial_view() -> PhraseView {
    let typed = PHRASES[0].to_string();
    PhraseView { index: 0, typed }
}

pub const GLANCES: [Gaze; 6] = [
    Gaze { x: 1.0, y: -0.3 },
    Gaze { x: 0.7, y: 0.9 },
    Gaze { x: 0.0, y: 0.0 },
    Gaze { x: -0.8, y: 0.2 },
    Gaze { x: 0.2, y: -0.9 },
    Gaze { x: 0.0, y: 0.0 },
];
