use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::client_mark::{client_mark_of, tile_colour_of};
use super::content::featured_clients;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::site::chip_turn::use_chip_turn;
use crate::site::title_chip::{TITLE_CHIP, TITLE_CHIP_ORB};

const CHIP_ID: &str = "mcp-editor-chip";

const CHIP_SELECTOR: &str = "#mcp-editor-chip";

// NOTE: the chip keeps a line of the title to itself, so a longer name never moves the text.
const OWN_LINE: &str = "mt-[0.12em] flex w-fit";

const WHITE_MARK: &str = "[&_svg]:text-white!";

#[component]
pub fn EditorChip() -> Element {
    let editors = featured_clients();
    let names: Vec<_> = editors.iter().map(|editor| editor.name).collect();
    let names = names.join(", ");
    let turn = use_chip_turn(CHIP_SELECTOR, editors.len());
    let shown = editors[(turn.index)()];
    let chip_class = cn(&[TITLE_CHIP, OWN_LINE]);
    let orb_class = cn(&[TITLE_CHIP_ORB, WHITE_MARK]);
    rsx! {
        span { class: "sr-only", "{names}" }
        span { id: CHIP_ID, "aria-hidden": "true", class: chip_class,
            for editor in [shown] {
                StatusOrb {
                    key: "{editor.id}",
                    tone: StatusOrbTone::Brand,
                    glyph: client_mark_of(editor.mark),
                    style: "--orb:{tile_colour_of(editor.mark)}",
                    class: orb_class.clone(),
                }
            }
            WordRoll { text: shown.name }
        }
    }
}
