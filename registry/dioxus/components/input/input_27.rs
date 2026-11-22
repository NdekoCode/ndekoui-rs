use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{LoaderCircleIcon, MicIcon, SearchIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const SEARCH_DELAY_MS: u64 = 500;

const FIELD_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 absolute inset-y-0 end-1 my-auto flex size-6 items-center justify-center rounded-md outline-none transition-[color,background-color,box-shadow] focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn search_glyph_of(is_searching: bool) -> &'static str {
    if is_searching {
        return "searching";
    }
    "idle"
}

fn search_glyph_icon(key: &str) -> Element {
    match key {
        "searching" => rsx! {
            LoaderCircleIcon { class: "size-4 animate-spin" }
        },
        _ => rsx! {
            SearchIcon { class: "size-4" }
        },
    }
}

fn text_when(is_shown: bool, text: &'static str) -> &'static str {
    if is_shown {
        return text;
    }
    ""
}

/// The search icon turns into a spinner while results load.
#[component]
pub fn Input27() -> Element {
    let mut query = use_signal(|| "".to_string());
    let mut is_searching = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = swap_variants_of(should_reduce_motion());
    let glyph = search_glyph_of(is_searching());
    let swap = use_swap(&glyph, |glyph: &&'static str| *glyph);
    let swap_rows = swap.rows();
    let text = text_when(is_searching(), "Searching");
    let change_query = move |value: String| {
        let next_query = value.clone();
        query.set(next_query.clone());
        is_searching.set(!next_query.is_empty());
    };
    use_cleanup_effect(move || {
        let _ = query.read();
        if !is_searching() {
            return;
        }
        let timeout = start_timeout(move || is_searching.set(false), SEARCH_DELAY_MS);
        on_cleanup(move || timeout.clear());
    });
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Search" }
            div { class: "relative",
                Input {
                    class: "peer ps-8 pe-8",
                    r#type: "search",
                    placeholder: "Search messages",
                    value: "{query()}",
                    on_value_change: change_query,
                }
                span { class: "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex w-8 items-center justify-center peer-disabled:opacity-50",
                    for row in swap_rows {
                        SwapRow {
                            key: "{row.key}",
                            glyph: row.item,
                            presence: row.presence,
                            motion: swap_variants,
                        }
                    }
                }
                span { class: "sr-only", role: "status", {text} }
                button {
                    r#type: "button",
                    class: FIELD_BUTTON,
                    aria_label: "Search by voice",
                    MicIcon { class: "size-4" }
                }
            }
        }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(glyph: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {search_glyph_icon(glyph)}
        }
    }
}
