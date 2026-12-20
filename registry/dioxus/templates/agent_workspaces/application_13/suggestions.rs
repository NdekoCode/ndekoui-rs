use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CodeIcon, PencilIcon, SearchIcon, TableIcon};

use crate::components::lib::demonstration::pressed_quiet_of;

use super::data::{SUGGESTIONS, Suggestion, SuggestionKind};

const CARD: &str = "bg-card hairline-ring focus-visible:ring-ring dark:bg-foreground/[0.04] flex min-h-14 w-full cursor-pointer items-center gap-3 rounded-xl p-2.5 text-start shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[background-color,box-shadow,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-2 active:scale-[0.97]";

fn kind_icon_of(kind: SuggestionKind) -> Element {
    match kind {
        SuggestionKind::Data => rsx! {
            TableIcon { class: "size-4" }
        },
        SuggestionKind::Writing => rsx! {
            PencilIcon { class: "size-4" }
        },
        SuggestionKind::Search => rsx! {
            SearchIcon { class: "size-4" }
        },
        SuggestionKind::Code => rsx! {
            CodeIcon { class: "size-4" }
        },
    }
}

/// The card whose task sits in the prompt keeps a ring, so the pick stays
/// visible after the press.
fn picked_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "ring-primary/45";
    }
    "ring-border hover:bg-foreground/[0.03]"
}

fn is_pressed_in(pressed: Option<&str>, suggestion: &Suggestion) -> bool {
    let press_key = format!("suggestion-{}", suggestion.id);
    pressed == Some(press_key.as_str())
}

#[component]
fn SuggestionCard(
    suggestion: Suggestion,
    is_picked: bool,
    is_pressed: bool,
    on_pick: EventHandler<String>,
) -> Element {
    let picked = picked_of(is_picked);
    let pressed = pressed_quiet_of(is_pressed);
    let class = cn(&[CARD, picked, pressed]);
    rsx! {
        li { class: "flex",
            button {
                r#type: "button",
                "data-solid": "true",
                aria_pressed: "{is_picked}",
                onclick: move |_| on_pick.call(suggestion.prompt.to_string()),
                class,
                span {
                    aria_hidden: "true",
                    class: "keycap-3d text-muted-foreground inline-flex size-8 shrink-0 items-center justify-center rounded-lg",
                    {kind_icon_of(suggestion.kind)}
                }
                span { class: "flex min-w-0 flex-col leading-tight",
                    span { class: "truncate text-[13px] font-medium", "{suggestion.title}" }
                    span { class: "text-muted-foreground truncate text-xs", "{suggestion.hint}" }
                }
            }
        }
    }
}

/// The tasks a person can start from: a pick fills the prompt with the
/// card's task.
#[component]
pub fn Suggestions(
    draft: String,
    pressed: Option<&'static str>,
    on_pick: EventHandler<String>,
) -> Element {
    rsx! {
        ul {
            aria_label: "Suggested tasks",
            class: "grid grid-cols-1 gap-2 @md:grid-cols-2",
            for suggestion in SUGGESTIONS {
                SuggestionCard {
                    key: "{suggestion.id}",
                    suggestion,
                    is_picked: draft == suggestion.prompt,
                    is_pressed: is_pressed_in(pressed, &suggestion),
                    on_pick,
                }
            }
        }
    }
}
