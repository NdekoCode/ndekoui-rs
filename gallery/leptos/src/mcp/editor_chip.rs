use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::client_mark::{client_mark_of, tile_colour_of};
use super::content::featured_clients;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::site::chip_turn::use_chip_turn;
use crate::site::title_chip::{TITLE_CHIP, TITLE_CHIP_ORB};

// NOTE: the chip keeps a line of the title to itself, so a longer name never moves the text.
const OWN_LINE: &str = "mt-[0.12em] flex w-fit";

const WHITE_MARK: &str = "[&_svg]:text-white!";

#[component]
pub fn EditorChip() -> impl IntoView {
    let chip = NodeRef::<Span>::new();
    let editors = featured_clients();
    let names: Vec<_> = editors.iter().map(|editor| editor.name).collect();
    let turn = use_chip_turn(chip, editors.len());
    let editors = StoredValue::new(editors);
    let editor_at = move |index: usize| editors.with_value(|editors| editors[index]);
    let name = Signal::derive(move || editor_at(turn.index.get()).name.to_string());
    let orb_of = move |index: usize| {
        let mark = editor_at(index).mark;
        let colour = tile_colour_of(mark);
        view! {
            <StatusOrb
                tone=StatusOrbTone::Brand
                glyph=move || client_mark_of(mark)
                style=format!("--orb:{colour}")
                class=cn(&[TITLE_CHIP_ORB, WHITE_MARK])
            />
        }
    };
    view! {
        <span class="sr-only">{names.join(", ")}</span>
        <span node_ref=chip aria-hidden="true" class=cn(&[TITLE_CHIP, OWN_LINE])>
            <For each=move || [turn.index.get()] key=|index| *index children=orb_of />
            <WordRoll text=name />
        </span>
    }
}
