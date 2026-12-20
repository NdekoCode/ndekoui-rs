use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, FileTextIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::spinner::Spinner;
use crate::components::ui::streamed_text::StreamedText;

use super::data::{MEMO, MEMO_TITLE, RECEIVERS, memo_words};
use super::session::{Stage, WORD_MS};
use super::share_request::people_of;

const KEYCAP: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

const SECTION_TOGGLE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 -mx-1.5 flex h-8 flex-1 cursor-pointer items-center gap-1.5 rounded-md px-1.5 text-start text-[13px] font-medium transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

fn status_of(stage: Stage, sections_started: usize, sections_done: usize) -> String {
    if sections_started == 0 {
        return "Written while the agent reads".to_string();
    }
    let is_writing = sections_started > sections_done;
    if is_writing {
        let writing_index = sections_started - 1;
        let section = &MEMO[writing_index];
        return format!("Writing {}", section.heading);
    }
    let is_complete = sections_done == MEMO.len();
    if !is_complete {
        return "Reading the next source".to_string();
    }
    if stage == Stage::Shared {
        let people = people_of(RECEIVERS.len());
        return format!("Shared with {people}");
    }
    let words = count_of(memo_words(), "word", None);
    format!("Draft ready, {words}")
}

fn chevron_turn_of(is_folded: bool) -> &'static str {
    if is_folded {
        return "-rotate-90";
    }
    "rotate-0"
}

/// Whether the demonstration presses the heading of section `id`.
fn is_pressed_in(pressed: Option<&'static str>, id: &str) -> bool {
    let press_key = format!("section-{id}");
    pressed == Some(press_key.as_str())
}

/// One section of the memo: its heading folds it, its text streams in
/// while it is written.
#[component]
fn SectionBlock(
    index: usize,
    is_streaming: bool,
    is_folded: bool,
    is_pressed: bool,
    is_active: bool,
    on_toggle: EventHandler<&'static str>,
) -> Element {
    let body_id = use_id();
    let section = &MEMO[index];
    let id = section.id;
    let toggle_class = cn(&[SECTION_TOGGLE, pressed_quiet_of(is_pressed)]);
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(is_folded)]);

    let controls = body_id.clone();

    rsx! {
        section { class: "flex flex-col transition-opacity duration-300 starting:opacity-0",
            h3 { class: "flex",
                button {
                    r#type: "button",
                    "aria-expanded": "{!is_folded}",
                    "aria-controls": controls,
                    onclick: move |_| on_toggle.call(id),
                    class: toggle_class,
                    ChevronDownIcon { class: chevron_class }
                    "{section.heading}"
                }
            }
            Fold { open: !is_folded, id: body_id,
                p { class: "text-foreground/85 ps-5 pb-2 text-[13px] leading-relaxed",
                    StreamedText {
                        text: section.text,
                        is_streaming,
                        is_active,
                        word_ms: WORD_MS,
                    }
                }
            }
        }
    }
}

/// The memo the agent writes as it reads: a status line, the step that
/// runs when the thread is out of sight, and the sections as they arrive.
#[component]
pub fn MemoPanel(
    stage: Stage,
    sections_started: usize,
    sections_done: usize,
    folded_sections: Vec<&'static str>,
    #[props(!optional)] step_in_progress: Option<&'static str>,
    #[props(!optional)] pressed: Option<&'static str>,
    is_active: bool,
    on_toggle_section: EventHandler<&'static str>,
    class: &'static str,
) -> Element {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let status = status_of(stage, sections_started, sections_done);
    let is_empty = sections_started == 0;
    let classes = cn(&["flex min-h-0 flex-col gap-3", class]);
    let started = MEMO.iter().take(sections_started);
    let sections = started.enumerate();

    rsx! {
        div { class: classes,
            header { class: "flex items-center gap-2.5",
                span { "aria-hidden": "true", class: KEYCAP,
                    FileTextIcon { class: "size-3.5" }
                }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    h2 { class: "truncate text-sm font-medium", "{MEMO_TITLE}" }
                    Swap {
                        swap_key: status.clone(),
                        class: "text-muted-foreground text-xs",
                        "{status}"
                    }
                }
            }

            if let Some(step) = step_in_progress {
                p { class: "bg-foreground/[0.04] text-muted-foreground flex h-8 shrink-0 items-center gap-2 overflow-hidden rounded-lg px-2.5 text-xs",
                    Spinner { aria_hidden: "true", class: "[&_svg]:size-3.5" }
                    Swap { swap_key: step, "{step}" }
                }
            }

            div {
                onmounted: move |event| follow.on_mounted(event),
                onscroll: move |event| follow.update_pinned(event),
                class: "-mx-1.5 min-h-0 flex-1 overflow-y-auto px-1.5",
                div {
                    onresize: move |_| follow.follow(),
                    class: "flex flex-col gap-1",
                    if is_empty {
                        p { class: "text-muted-foreground text-[13px] leading-relaxed",
                            "Nothing written yet. Each section appears here as the agent reads the source it comes from."
                        }
                    }
                    for (index, section) in sections {
                        SectionBlock {
                            key: "{section.id}",
                            index,
                            is_streaming: index >= sections_done,
                            is_folded: folded_sections.contains(&section.id),
                            is_pressed: is_pressed_in(pressed, section.id),
                            is_active,
                            on_toggle: on_toggle_section,
                        }
                    }
                }
            }

            footer { class: "flex shrink-0 items-center gap-2",
                Badge { variant: BadgeVariant::Secondary, "Illustrative figures" }
            }
        }
    }
}
