#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
pub use ndekoui_dioxus::preview_card::{Align, OpenChangeReason, Side};
use ndekoui_dioxus::preview_card::{
    PreviewCardArrow, PreviewCardPopup, PreviewCardPortal, PreviewCardPositioner, PreviewCardRoot,
    PreviewCardTrigger,
};

use crate::components::lib::recipes::POPUP_TRANSITION;

const ARROW: &str = "fill-popover stroke-border flex data-[side=bottom]:-top-[6px] data-[side=left]:-right-[9px] data-[side=left]:rotate-90 data-[side=right]:-left-[9px] data-[side=right]:-rotate-90 data-[side=top]:-bottom-[6px] data-[side=top]:rotate-180";

/// A card that previews what a link points to.
#[component]
pub fn HoverCard(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    children: Element,
) -> Element {
    rsx! {
        PreviewCardRoot { open, default_open, on_open_change, {children} }
    }
}

/// The link that opens the card. Attributes the caller adds, such as its
/// `href`, land on it.
#[component]
pub fn HoverCardTrigger(
    #[props(into)] class: Option<String>,
    delay: Option<u32>,
    close_delay: Option<u32>,
    #[props(extends = GlobalAttributes, extends = a)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut attributes = attributes;
    attributes.push(Attribute::new(
        "data-slot",
        "hover-card-trigger",
        None,
        false,
    ));
    rsx! {
        PreviewCardTrigger {
            class,
            delay,
            close_delay,
            attributes,
            {children}
        }
    }
}

/// The card's arrow.
fn card_arrow() -> Element {
    rsx! {
        PreviewCardArrow { class: ARROW,
            svg {
                width: "12",
                height: "6",
                view_box: "0 0 12 6",
                "aria-hidden": "true",
                path { d: "M0 6 6 0l6 6Z", stroke: "none" }
                polyline { points: "0,6 6,0.5 12,6", fill: "none", stroke_width: "1" }
            }
        }
    }
}

/// The card, placed against its link, with an optional arrow.
#[component]
pub fn HoverCardContent(
    #[props(into)] class: Option<String>,
    #[props(default = Side::Bottom)] side: Side,
    #[props(default = 6.0)] side_offset: f64,
    #[props(default = Align::Center)] align: Align,
    #[props(default)] align_offset: f64,
    #[props(default)] show_arrow: bool,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let popup_classes = cn(&[
        "surface-raised w-64 rounded-xl p-4 text-[13px] outline-none",
        POPUP_TRANSITION,
        &caller_classes,
    ]);
    rsx! {
        PreviewCardPortal {
            PreviewCardPositioner {
                side,
                side_offset,
                align,
                align_offset,
                class: "z-50",
                PreviewCardPopup { class: popup_classes, "data-slot": "hover-card-content",
                    {children}
                    if show_arrow {
                        {card_arrow()}
                    }
                }
            }
        }
    }
}
