use leptos::html::Span;
use leptos::prelude::*;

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

fn tone_at(index: usize, is_still: bool) -> StatusOrbTone {
    if is_still {
        return SETTLED_TONE;
    }
    TONES[index]
}

#[component]
pub fn StateChip(word: &'static str) -> impl IntoView {
    let chip = NodeRef::<Span>::new();
    let turn = use_chip_turn(chip, TONES.len());
    let tone = Signal::derive(move || tone_at(turn.index.get(), turn.is_still.get()));
    view! {
        <span node_ref=chip class=TITLE_CHIP>
            <StatusOrb tone class=TITLE_CHIP_ORB />
            {word}
        </span>
    }
}
