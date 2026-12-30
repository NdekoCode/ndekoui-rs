use dioxus::prelude::*;

use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::site::chip_turn::use_chip_turn;
use crate::site::title_chip::{TITLE_CHIP, TITLE_CHIP_ORB};

const TONES: [StatusOrbTone; 4] = [
    StatusOrbTone::Loading,
    StatusOrbTone::Warning,
    StatusOrbTone::Success,
    StatusOrbTone::Error,
];

const SETTLED_TONE: StatusOrbTone = StatusOrbTone::Success;

const CHIP_ID: &str = "home-state-chip";

const CHIP_SELECTOR: &str = "#home-state-chip";

fn tone_at(index: usize, is_still: bool) -> StatusOrbTone {
    if is_still {
        return SETTLED_TONE;
    }
    TONES[index]
}

#[component]
pub fn StateChip(word: &'static str) -> Element {
    let turn = use_chip_turn(CHIP_SELECTOR, TONES.len());
    let tone = tone_at((turn.index)(), (turn.is_still)());
    rsx! {
        span { id: CHIP_ID, class: TITLE_CHIP,
            StatusOrb { tone, class: TITLE_CHIP_ORB }
            {word}
        }
    }
}
