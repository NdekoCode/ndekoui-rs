#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlusIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::label::Label;
use crate::components::ui::live_region::LiveRegion;

const BOX: &str = "flex min-h-8 cursor-text flex-wrap items-center gap-1 px-1 py-1 focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:border-foreground/25 focus-within:ring-[3px]";

const BOX_INVALID: &str = "border-destructive/60 ring-destructive/20 dark:ring-destructive/40";

const BOX_DISABLED: &str = "pointer-events-none opacity-50";

const TAG: &str = "bg-foreground/[0.06] text-foreground inline-flex h-6 max-w-full items-center gap-0.5 rounded-sm ps-2 pe-0.5 text-[13px] transition-[scale,opacity] duration-150 ease-(--ease-out-strong) starting:scale-95 starting:opacity-0 motion-reduce:transition-none";

const REMOVE: &str = "text-muted-foreground hover:bg-foreground/10 hover:text-foreground focus-visible:ring-ring/40 flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-sm transition-colors duration-150 outline-none focus-visible:ring-2";

const FIELD: &str = "placeholder:text-muted-foreground/75 h-6 min-w-24 flex-1 bg-transparent px-1.5 text-base outline-none md:text-[13px]";

const HINT: &str = "text-muted-foreground text-xs";

const PROBLEM: &str = "text-destructive-ink text-xs";

const SUGGESTION: &str = "text-muted-foreground hairline-ring ring-border hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 inline-flex h-6 cursor-pointer items-center gap-1 rounded-sm px-1.5 text-xs transition-[color,background-color,scale] duration-150 outline-none focus-visible:ring-[3px] active:scale-[0.97]";

const SHOWN_SUGGESTIONS: usize = 5;

fn same_tag(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}

fn holds(tags: &[String], tag: &str) -> bool {
    tags.iter().any(|held| same_tag(held, tag))
}

fn problem_of(tags: &[String], tag: &str, max: Option<usize>) -> Option<String> {
    if holds(tags, tag) {
        return Some(format!("{tag} is already in the list."));
    }
    let limit = max?;
    if tags.len() < limit {
        return None;
    }
    Some(format!(
        "{limit} is the most you can add. Remove one first."
    ))
}

fn pieces_of(text: &str) -> (Vec<String>, String) {
    let mut pieces: Vec<String> = text.split(',').map(str::to_string).collect();
    let rest = pieces.pop().unwrap_or_default();
    (pieces, rest.trim_start().to_string())
}

fn offers_of(suggestions: &[String], tags: &[String], draft: &str) -> Vec<String> {
    let wanted = draft.trim().to_lowercase();
    let free = suggestions.iter().filter(|offer| !holds(tags, offer));
    let matching = free.filter(|offer| offer.to_lowercase().contains(&wanted));
    matching.take(SHOWN_SUGGESTIONS).cloned().collect()
}

fn state_of(is_invalid: bool, is_disabled: bool) -> &'static str {
    if is_disabled {
        return BOX_DISABLED;
    }
    if is_invalid {
        return BOX_INVALID;
    }
    ""
}

#[component]
pub fn TagsInput(
    #[props(into)] label: String,
    value: Vec<String>,
    on_value_change: EventHandler<Vec<String>>,
    #[props(into)] placeholder: Option<String>,
    #[props(into)] hint: Option<String>,
    max: Option<usize>,
    #[props(default)] suggestions: Vec<String>,
    validate: Option<Callback<String, Option<String>>>,
    #[props(default)] disabled: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let field_id = use_id();
    let hint_id = use_id();
    let mut draft = use_signal(String::new);
    let mut problem = use_signal(|| None::<String>);
    let mut announcement = use_signal(String::new);
    let mut latest = use_hook(|| CopyValue::new(Vec::<String>::new()));
    latest.set(value.clone());
    let add = use_callback(move |raw: String| {
        let tag = raw.trim().to_string();
        if tag.is_empty() {
            return true;
        }
        let mut tags = latest.cloned();
        let own_problem = problem_of(&tags, &tag, max);
        let refusal =
            own_problem.or_else(|| validate.and_then(|validate| validate.call(tag.clone())));
        if refusal.is_some() {
            problem.set(refusal);
            return false;
        }
        announcement.set(format!("{tag} added"));
        problem.set(None);
        tags.push(tag);
        latest.set(tags.clone());
        on_value_change.call(tags);
        true
    });
    let remove = use_callback(move |index: usize| {
        let mut tags = latest.cloned();
        let is_known = index < tags.len();
        if !is_known {
            return;
        }
        let gone = tags.remove(index);
        announcement.set(format!("{gone} removed"));
        problem.set(None);
        latest.set(tags.clone());
        on_value_change.call(tags);
    });
    let type_text = move |event: FormEvent| {
        problem.set(None);
        let (pieces, rest) = pieces_of(&event.value());
        let mut kept = rest;
        for piece in pieces {
            let is_added = add.call(piece.clone());
            if !is_added {
                kept = piece;
            }
        }
        draft.set(kept);
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
        let text = draft.cloned();
        if key == Key::Enter {
            event.prevent_default();
            let is_added = add.call(text);
            if is_added {
                draft.set(String::new());
            }
            return;
        }
        let is_erasing = key == Key::Backspace && text.is_empty();
        let count = latest.peek().len();
        if is_erasing && count > 0 {
            remove.call(count - 1);
        }
    };
    let offers = offers_of(&suggestions, &value, &draft.read());
    let has_offers = !offers.is_empty();
    let is_invalid = problem.read().is_some();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["flex w-full flex-col gap-1.5", &caller_classes]);
    let box_class = cn(&[CONTROL_RECIPE, BOX, state_of(is_invalid, disabled)]);
    rsx! {
        div { "data-slot": "tags-input", class: classes,
            Label { r#for: "{field_id}", "{label}" }
            label { r#for: "{field_id}", class: box_class,
                for (index , tag) in value.iter().enumerate() {
                    span { key: "{tag}", class: TAG,
                        span { class: "truncate", "{tag}" }
                        button {
                            r#type: "button",
                            disabled,
                            aria_label: "Remove {tag}",
                            class: REMOVE,
                            onclick: move |event: MouseEvent| {
                                event.prevent_default();
                                remove.call(index);
                            },
                            XIcon { class: "size-3" }
                        }
                    }
                }
                input {
                    id: "{field_id}",
                    r#type: "text",
                    autocomplete: "off",
                    disabled,
                    placeholder,
                    value: "{draft}",
                    aria_label: "{label}",
                    aria_describedby: "{hint_id}",
                    aria_invalid: "{is_invalid}",
                    class: FIELD,
                    oninput: type_text,
                    onkeydown: press_key,
                }
            }
            div { id: "{hint_id}",
                if let Some(problem) = problem() {
                    p { role: "alert", class: PROBLEM, "{problem}" }
                } else if let Some(hint) = hint {
                    p { class: HINT, "{hint}" }
                }
            }
            if has_offers {
                div { role: "group", aria_label: "Suggestions", class: "flex flex-wrap gap-1",
                    for offer in offers {
                        button {
                            key: "{offer}",
                            r#type: "button",
                            disabled,
                            class: SUGGESTION,
                            onclick: {
                                let offer = offer.clone();
                                move |_: MouseEvent| {
                                    let is_added = add.call(offer.clone());
                                    if is_added {
                                        draft.set(String::new());
                                    }
                                }
                            },
                            PlusIcon { class: "size-3" }
                            "{offer}"
                        }
                    }
                }
            }
            LiveRegion { message: announcement() }
        }
    }
}
