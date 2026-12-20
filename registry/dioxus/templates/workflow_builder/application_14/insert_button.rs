use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;

use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger, Side,
};

use super::capitalized::capitalized;
use super::catalog::PaletteEntry;
use super::palette::Palette;

const TRIGGER: &str = "bg-card text-muted-foreground ring-foreground/15 hover:text-foreground hover:ring-foreground/30 focus-visible:ring-ring data-popup-open:bg-primary data-popup-open:text-primary-foreground data-popup-open:ring-primary hairline-ring absolute -top-2 -left-2 flex size-4 cursor-pointer items-center justify-center rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[color,background-color,box-shadow] duration-150 outline-none after:absolute after:-inset-2 focus-visible:ring-2";

/// A small plus on an edge. It opens the palette beside it, and a pick adds the step right there.
/// The point sits on a zero-size anchor, so centring it never widens the plane. `x` and `y` place
/// it from the corner of the step it follows; `placement` says where a step added here goes, in
/// words that follow "Add a step".
#[component]
pub fn InsertButton(
    x: f64,
    y: f64,
    placement: String,
    on_pick: EventHandler<PaletteEntry>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let anchor_style = format!("translate:{x}px {y}px");
    let label = format!("Add a step {placement}");
    let shown_placement = capitalized(&placement);
    let pick = move |entry: PaletteEntry| {
        is_open.set(false);
        on_pick.call(entry);
    };
    rsx! {
        span { class: "absolute top-0 left-0 size-0", style: "{anchor_style}",
            Popover {
                open: is_open(),
                on_open_change: move |(next, _reason): (bool, OpenChangeReason)| is_open.set(next),
                PopoverTrigger { aria_label: label, class: TRIGGER,
                    PlusIcon { class: "size-2.5", stroke_width: 2.5 }
                }
                PopoverContent {
                    side: Side::Right,
                    align: Align::Start,
                    side_offset: 10.0,
                    class: "flex max-h-80 w-64 flex-col p-2",
                    Palette {
                        placement: shown_placement,
                        pressed: None,
                        on_pick: pick,
                    }
                }
            }
        }
    }
}
