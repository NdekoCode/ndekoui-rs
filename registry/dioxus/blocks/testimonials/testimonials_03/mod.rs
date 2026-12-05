pub mod data;
pub mod feature_note;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronDownIcon, QuoteIcon};
use ndekoui_dioxus::use_id;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, pressed_quiet_of, use_press};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::wash::Wash;

use self::data::{FEATURE, QUOTE, SECTION};
use self::feature_note::FeatureNote;

#[derive(Clone, Copy, PartialEq, Eq)]
enum NoteState {
    Rest,
    Open,
    Closed,
}

const OPEN_AFTER_MS: i32 = 2400;

const READ_MS: i32 = 4600;

const LOOP_AFTER_MS: i32 = 2800;

fn is_note_open(state: NoteState, should_reduce_motion: bool) -> bool {
    if state == NoteState::Rest {
        return should_reduce_motion;
    }
    state == NoteState::Open
}

fn toggled_of(is_open: bool) -> NoteState {
    if is_open {
        return NoteState::Closed;
    }
    NoteState::Open
}

fn spoken_of(state: NoteState) -> String {
    if state == NoteState::Open {
        return format!("{} opened under the quote", FEATURE.name);
    }
    format!("{} closed", FEATURE.name)
}

fn phrase_tone_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-primary/10";
    }
    "hover:bg-primary/[0.06]"
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

/// One sample quote set large on the featured card, with the person, their role
/// and their company: the phrase it praises is a button whose chevron turns as
/// the feature it speaks of unfolds under the quote.
#[component]
pub fn Testimonials03() -> Element {
    let mut note_state: Signal<NoteState> = use_signal(|| NoteState::Rest);
    let mut message = use_signal(|| "".to_string());
    let (pressed, press) = use_press::<String>();
    let note_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_open = is_note_open(note_state(), should_reduce_motion());
    let autoplay = use_autoplay(
        vec![
            AutoplayStep::new(f64::from(OPEN_AFTER_MS), move || {
                press.call("phrase".to_string())
            }),
            AutoplayStep::new(PRESS_LEAD_MS as f64, move || {
                note_state.set(NoteState::Open)
            }),
            AutoplayStep::new(f64::from(READ_MS), move || press.call("phrase".to_string())),
            AutoplayStep::new(PRESS_LEAD_MS as f64, move || {
                note_state.set(NoteState::Closed)
            }),
        ],
        AutoplayOptions::new()
            .loop_after(f64::from(LOOP_AFTER_MS))
            .on_reset(move || note_state.set(NoteState::Rest)),
    );
    let kept = use_kept_height();
    let class = cn(&[
        "text-primary-ink decoration-primary/35 focus-visible:ring-ring/25 -mx-1 cursor-pointer rounded-md px-1 text-start underline decoration-2 underline-offset-[0.18em] transition-[background-color,color,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px]",
        phrase_tone_of(is_open),
        pressed_quiet_of(pressed().as_deref() == Some("phrase")),
    ]);
    let icon_class = cn(&[
        "ms-1 inline size-[0.6em] align-[-0.02em] transition-[rotate] duration-200 ease-(--ease-out-strong)",
        chevron_turn_of(is_open),
    ]);
    let id = note_id.clone();
    let toggle_note = move |_| {
        let next = toggled_of(is_open);
        note_state.set(next);
        message.set(spoken_of(next));
    };
    rsx! {
        section {
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "@container min-h-[42rem]",
            div { class: "mx-auto max-w-5xl px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8",
                figure { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] relative isolate flex flex-col rounded-2xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:p-10 @4xl:p-14",
                    Wash {
                    }
                    div { class: "mb-8 flex flex-wrap items-center justify-between gap-3",
                        p { class: "text-primary-ink flex items-center gap-1.5 text-[13px] font-medium",
                            QuoteIcon { class: "size-4" }
                            "{SECTION.label}"
                        }
                        Badge { variant: BadgeVariant::Secondary, "Sample quote" }
                    }
                    blockquote { class: "text-2xl leading-snug font-medium text-pretty @3xl:text-[2.5rem] @3xl:leading-[1.2]",
                        p {
                            "{QUOTE.before}"
                            button {
                                r#type: "button",
                                aria_expanded: "{is_open}",
                                aria_controls: "{note_id}",
                                onclick: toggle_note,
                                class,
                                "{QUOTE.phrase}"
                                ChevronDownIcon { class: icon_class }
                            }
                            "{QUOTE.after}"
                        }
                    }
                    FeatureNote { id, is_open }
                    figcaption { class: "mt-10 flex flex-wrap items-center gap-x-4 gap-y-3",
                        Avatar { seed: QUOTE.person.name, class: "size-12" }
                        span { class: "flex min-w-0 flex-col",
                            span { class: "text-base font-medium", "{QUOTE.person.name}" }
                            span { class: "text-muted-foreground text-sm", "{QUOTE.person.role}" }
                        }
                        span { class: "text-muted-foreground flex items-center gap-2 text-sm @xl:ms-auto",
                            CompanyMark {
                                seed: QUOTE.person.company,
                                size: CompanyMarkSize::Lg,
                            }
                            "{QUOTE.person.company}"
                        }
                    }
                }
            }
            LiveRegion { message: "{message()}" }
        }
    }
}
