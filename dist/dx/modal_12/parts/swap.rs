use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::motion::{SwapKind, swap_variants_of};

const SWAP: &str = "relative inline-flex items-center";

const CONTENT: &str = "inline-flex items-center gap-[inherit] whitespace-nowrap";

#[derive(Clone, PartialEq)]
struct SwapContent {
    key: String,
    element: Element,
}

fn key_of_content(content: &SwapContent) -> String {
    content.key.clone()
}

#[component]
pub fn Swap(
    #[props(into)] swap_key: String,
    #[props(default)] kind: SwapKind,
    #[props(into)] class: Option<String>,
    #[props(into)] content_class: Option<String>,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_variants_of(should_reduce_motion(), kind);
    let content = SwapContent {
        key: swap_key,
        element: children,
    };
    let list = use_swap(&content, key_of_content);
    let rows = list.rows();
    let caller_classes = class.unwrap_or_default();
    let swap_class = cn(&[SWAP, &caller_classes]);
    let content_classes = content_class.unwrap_or_default();
    let row_class = cn(&[CONTENT, &content_classes]);
    rsx! {
        span { class: swap_class,
            for row in rows {
                SwapRow {
                    key: "{row.key}",
                    content: row.item,
                    presence: row.presence,
                    motion,
                    class: row_class.clone(),
                }
            }
        }
    }
}

#[component]
fn SwapRow(
    content: SwapContent,
    presence: PresenceRow,
    motion: PresenceMotion,
    class: String,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content.element}
        }
    }
}
