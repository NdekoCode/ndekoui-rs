use dioxus::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::format_tokens;

use super::data::{CONTEXT_LIMIT_TOKENS, TILES};
use super::tile::Tile;

const RING_LENGTH: i32 = 100;

#[component]
pub fn ContextTile(percent: i32) -> Element {
    let offset = RING_LENGTH - percent;
    let used_tokens = f64::from(percent) / 100.0 * f64::from(CONTEXT_LIMIT_TOKENS);
    let used = format_tokens(used_tokens);
    let limit = format_tokens(f64::from(CONTEXT_LIMIT_TOKENS));
    let copy = &TILES.context;
    let percent_value = f64::from(percent);
    rsx! {
        Tile { copy, stage_class_name: "items-center gap-3",
            div {
                role: "img",
                aria_label: "Context window {percent} percent full",
                class: "relative size-28",
                svg {
                    "viewBox": "0 0 100 100",
                    "aria-hidden": "true",
                    class: "size-full",
                    circle {
                        "cx": "50",
                        "cy": "50",
                        "r": "44",
                        "fill": "none",
                        "stroke-width": "8",
                        class: "stroke-foreground/10",
                    }
                    circle {
                        "cx": "50",
                        "cy": "50",
                        "r": "44",
                        "fill": "none",
                        "stroke-width": "8",
                        "stroke-linecap": "round",
                        "pathLength": "{RING_LENGTH}",
                        "stroke-dasharray": "{RING_LENGTH}",
                        "stroke-dashoffset": "{offset}",
                        "transform": "rotate(-90 50 50)",
                        class: "stroke-primary transition-[stroke-dashoffset] duration-700 ease-(--ease-out-strong) motion-reduce:transition-none",
                    }
                }
                span {
                    aria_hidden: "true",
                    class: "absolute inset-0 flex items-center justify-center text-2xl font-semibold",
                    MotionNumber { value: percent_value, suffix: "%" }
                }
            }
            p { class: "text-muted-foreground text-xs tabular-nums",
                "{used}"
                " of "
                "{limit}"
                " tokens"
            }
        }
    }
}
