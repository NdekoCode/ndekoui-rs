pub mod agent_face;
pub mod data;
pub mod typed_phrase;
pub mod use_gaze;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::wash::Wash;

use self::agent_face::AgentFace;
use self::data::{HERO, PHRASES, PhraseView, initial_view};
use self::typed_phrase::TypedPhrase;

const HOLD_MS: u64 = 1800;

const ERASE_MS: u64 = 22;

const BEFORE_TYPING_MS: f64 = 350.0;

const TYPE_MS: f64 = 55.0;

/// The phrase at `index` loses one key at a time, down to nothing.
fn erasing_steps(index: usize, view: Signal<PhraseView>) -> Vec<AutoplayStep> {
    let mut remaining = prefixes_of(PHRASES[index]);
    remaining.pop();
    remaining.reverse();
    remaining.push(String::new());
    let mut steps = Vec::new();
    for (position, typed) in remaining.into_iter().enumerate() {
        let after = key_delay_of(position, HOLD_MS, ERASE_MS);
        let mut shown_view = view;
        let step = AutoplayStep::new(after as f64, move || {
            let shown = PhraseView {
                index,
                typed: typed.clone(),
            };
            shown_view.set(shown);
        });
        steps.push(step);
    }
    steps
}

fn writing_steps(index: usize, view: Signal<PhraseView>) -> Vec<AutoplayStep> {
    let options = TypingOptions {
        start_after: BEFORE_TYPING_MS,
        character_ms: TYPE_MS,
    };
    let mut shown_view = view;
    let write = move |typed: String| {
        let shown = PhraseView { index, typed };
        shown_view.set(shown);
    };
    typing_steps(PHRASES[index], write, options)
}

/// Each phrase is erased and the next one typed; the last one types the
/// first again, so a round ends where it began.
fn phrase_steps(view: Signal<PhraseView>) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for index in 0..PHRASES.len() {
        let following = index + 1;
        let next = following % PHRASES.len();
        steps.extend(erasing_steps(index, view));
        steps.extend(writing_steps(next, view));
    }
    steps
}

fn shown_text_of(is_autoplaying: bool, typed: String, phrase: &'static str) -> String {
    if is_autoplaying {
        return typed;
    }
    phrase.to_string()
}

/// A personal hero: the assistant's drawn face, whose eyes follow the
/// pointer, beside a headline that erases and types what the person
/// makes, one phrase after another.
#[component]
pub fn Heroes12() -> Element {
    let mut view = use_signal(initial_view);
    let start_over = move || view.set(initial_view());
    let steps = use_hook(move || phrase_steps(view));
    let autoplay = use_autoplay(
        steps,
        AutoplayOptions::new()
            .loop_after(f64::from(0))
            .on_reset(start_over),
    );
    let is_autoplaying = autoplay.is_autoplaying();
    let shown = view();
    let phrase = PHRASES[shown.index];
    let typed = shown_text_of(is_autoplaying, shown.typed, phrase);
    let spoken_phrases = PHRASES.join(", ");
    rsx! {
        section { class: "@container",
            div {
                "data-ndekoui-autoplay": autoplay.mark(),
                onmounted: move |event| autoplay.on_mounted(event),
                class: "relative isolate",
                Wash { class: "h-[26rem]" }
                div { class: "mx-auto grid max-w-5xl items-center gap-8 px-4 py-16 @2xl:px-6 @2xl:py-24 @3xl:grid-cols-[auto_minmax(0,1fr)] @3xl:gap-14",
                    AgentFace {}
                    div { class: "flex min-w-0 flex-col items-start gap-6",
                        h1 { class: "text-4xl font-semibold text-balance @2xl:text-5xl @4xl:text-6xl",
                            "{HERO.title_start}"
                            " "
                            span { class: "sr-only", "{spoken_phrases}" }
                            span { class: "block",
                                TypedPhrase {
                                    phrase,
                                    typed,
                                    has_caret: is_autoplaying,
                                    is_live: autoplay.is_in_view(),
                                }
                            }
                        }
                        p { class: "text-muted-foreground max-w-xl text-base text-pretty",
                            "{HERO.description}"
                        }
                        div { class: "flex flex-wrap gap-2",
                            Button { size: ButtonSize::Lg, href: "#",
                                "{HERO.primary_action}"
                                ArrowRightIcon {}
                            }
                            Button {
                                size: ButtonSize::Lg,
                                variant: ButtonVariant::Outline,
                                href: "#",
                                "{HERO.secondary_action}"
                            }
                        }
                    }
                }
            }
        }
    }
}
