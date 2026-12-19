use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{TravelGroup, use_travel};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::chip::Chip;
use crate::components::ui::input::Input;
use crate::components::ui::settle::{Settle, SettleItem};

use super::data::{Direction, RESULT_COUNT, direction_of};
use super::direction_art::{DirectionArt, ResultDrawing};
use super::direction_tiles::{ART_STYLE, ART_TRAVEL};
use super::generate_bar::GenerateBar;
use super::session::{DirectionState, Phase};

/// Where a script takes the mark of the element it plays.
const MARK_SLOT: &str = "__MARK__";

/// The brief rises in after the art has started to travel, as
/// `{ duration: 0.3, ease: EASE_OUT_STRONG, delay: 0.18 }`.
const REVEAL: &str = r#"
const part = document.querySelector(`[data-ndekoui-reveal="__MARK__"]`);
const keyframes = [{ opacity: 0, transform: "translateY(6px)" }, { opacity: 1, transform: "none" }];
part?.animate?.(keyframes, { duration: 300, delay: 180, easing: "cubic-bezier(0.23, 1, 0.32, 1)", fill: "backwards" });
"#;

/// Under reduced motion the brief only fades in, as `{ duration: 0.2 }`.
const REVEAL_STILL: &str = r#"
const part = document.querySelector(`[data-ndekoui-reveal="__MARK__"]`);
const keyframes = [{ opacity: 0 }, { opacity: 1 }];
part?.animate?.(keyframes, { duration: 200, easing: "ease-in-out" });
"#;

const PANEL: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] @container flex flex-col gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @lg:p-5";

const GRID: &str = "grid grid-cols-2 gap-2 @lg:grid-cols-3";

const SLOT: &str = "bg-foreground/[0.04] overflow-hidden rounded-lg";

/// The number of the next part that rises in, for its mark.
static NEXT_REVEAL: AtomicU64 = AtomicU64::new(0);

fn next_mark() -> String {
    let number = NEXT_REVEAL.fetch_add(1, Ordering::Relaxed);
    number.to_string()
}

fn reveal_script_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return REVEAL_STILL;
    }
    REVEAL
}

/// A part of the brief that rises in each time it mounts, as a keyed
/// `motion.div` with an `initial`.
#[component]
fn Reveal(class: &'static str, children: Element) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mark = use_hook(next_mark);
    let held_mark = mark.clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let reduces = *should_reduce_motion.peek();
        let script = reveal_script_of(reduces);
        let source = script.replace(MARK_SLOT, &held_mark);
        let _ = document::eval(&source);
    });
    rsx! {
        div { class, "data-ndekoui-reveal": mark, {children} }
    }
}

#[component]
fn EmptySlot() -> Element {
    rsx! {
        div { class: "hairline-border border-foreground/20 flex min-h-48 flex-col items-start justify-center gap-1 rounded-xl border-dashed p-6",
            p { class: "text-sm font-medium", "No direction picked yet" }
            p { class: "text-muted-foreground max-w-sm text-[13px] text-pretty",
                "Its palette, type pair and three keywords land here as a brief you can change"
            }
        }
    }
}

#[component]
fn PaletteChips(direction: &'static Direction) -> Element {
    rsx! {
        ul { aria_label: "Palette", class: "flex flex-wrap gap-1.5",
            for swatch in direction.swatches.iter() {
                li { key: "{swatch.name}",
                    Chip { color: swatch.color, "{swatch.name}" }
                }
            }
        }
    }
}

#[component]
fn TypePair(direction: &'static Direction) -> Element {
    let display_class = cn(&[
        "text-xl leading-tight font-semibold",
        direction.display.class(),
    ]);
    let text_class = cn(&["text-[13px]", direction.text.class()]);
    let display_label = direction.display.label();
    let text_label = direction.text.label();
    rsx! {
        div { class: "flex flex-col gap-1",
            p { class: display_class, "{display_label} for headlines" }
            p { class: text_class, "{text_label} for the text that is read at length" }
        }
    }
}

#[component]
fn KeywordField(
    index: usize,
    keyword: String,
    is_locked: bool,
    on_edit: EventHandler<(usize, String)>,
) -> Element {
    let number = index + 1;
    rsx! {
        li {
            Input {
                size: ControlSize::Sm,
                aria_label: "Keyword {number}",
                autocomplete: "off",
                maxlength: "24",
                value: keyword,
                disabled: is_locked,
                on_value_change: move |text: String| on_edit.call((index, text)),
                class: "field-sizing-content w-auto min-w-20",
            }
        }
    }
}

/// The brief's keywords, each one a field the person can change until the
/// options are being made.
#[component]
fn Keywords(
    keywords: Vec<String>,
    is_locked: bool,
    on_edit: EventHandler<(usize, String)>,
) -> Element {
    rsx! {
        ul { aria_label: "Keywords", class: "flex flex-wrap gap-1.5",
            for (index, keyword) in keywords.iter().enumerate() {
                KeywordField {
                    key: "{index}",
                    index,
                    keyword: keyword.clone(),
                    is_locked,
                    on_edit,
                }
            }
        }
    }
}

#[component]
fn ResultSlots() -> Element {
    rsx! {
        ul { "aria-hidden": "true", class: GRID,
            for index in 0..RESULT_COUNT {
                li { key: "{index}", class: SLOT,
                    span { class: "block aspect-[4/3]" }
                }
            }
        }
    }
}

#[component]
fn Results(direction: &'static Direction) -> Element {
    rsx! {
        ul { aria_label: "Options", class: GRID,
            for index in 0..RESULT_COUNT {
                li { key: "{index}", class: SLOT,
                    SettleItem {
                        ResultDrawing { direction, index }
                    }
                }
            }
        }
    }
}

/// The picked direction's art in the brief, which has travelled from its
/// tile, as motion's `layoutId`.
#[component]
fn BriefArt(direction: &'static Direction, group: TravelGroup) -> Element {
    let part = group.part(direction.id.key());
    let travel = use_travel(part, ART_TRAVEL);
    rsx! {
        span {
            style: ART_STYLE,
            class: "block overflow-hidden",
            "data-ndekoui-travel": travel.mark(),
            onmounted: move |event| travel.on_mounted(event),
            DirectionArt { direction }
        }
    }
}

/// The brief of the picked direction: its art, palette, type pair and
/// keywords to edit, the button that generates options, and the options
/// once they are made. Each new pick draws its art and brief anew. An empty
/// frame stands in until a direction is picked.
#[component]
pub fn BriefPanel(
    state: DirectionState,
    #[props(!optional)] pressed: Option<&'static str>,
    group: TravelGroup,
    on_keyword: EventHandler<(usize, String)>,
    on_generate: EventHandler<()>,
    on_start_over: EventHandler<()>,
) -> Element {
    let Some(picked_id) = state.picked_id else {
        return rsx! {
            EmptySlot {}
        };
    };
    let direction = direction_of(picked_id);
    let pick_key = picked_id.key();
    let is_generating = state.phase == Phase::Generating;
    let is_done = state.phase == Phase::Done;
    let has_results = is_generating || is_done;
    let is_generate_pressed = pressed == Some("generate");
    rsx! {
        section { aria_label: "Brief: {direction.name}", class: PANEL,
            div { class: "flex flex-col gap-4 @lg:flex-row @lg:items-start",
                div { class: "w-full max-w-72 shrink-0",
                    for key in [pick_key] {
                        BriefArt { key: "{key}", direction, group }
                    }
                }
                for key in [pick_key] {
                    Reveal {
                        key: "{key}-brief",
                        class: "flex min-w-0 flex-1 flex-col gap-4",
                        div { class: "flex flex-col gap-1",
                            h3 { class: "text-sm font-medium", "{direction.name}" }
                            p { class: "text-muted-foreground text-[13px] text-pretty",
                                "{direction.line}"
                            }
                        }
                        PaletteChips { direction }
                        TypePair { direction }
                    }
                }
            }
            for key in [pick_key] {
                Reveal { key: "{key}-keywords", class: "flex flex-col gap-2",
                    p { class: "text-muted-foreground text-xs", "Keywords" }
                    Keywords {
                        keywords: state.keywords.clone(),
                        is_locked: is_generating,
                        on_edit: on_keyword,
                    }
                }
            }
            GenerateBar {
                phase: state.phase,
                progress: state.progress,
                is_pressed: is_generate_pressed,
                on_generate,
                on_start_over,
            }
            Fold { open: has_results,
                if is_generating {
                    ResultSlots {}
                }
                if is_done {
                    Settle { is_shown: true,
                        Results { direction }
                    }
                }
            }
        }
    }
}
