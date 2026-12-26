#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PlusIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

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
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<Vec<String>>,
    #[prop(into)] on_value_change: Callback<Vec<String>>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    #[prop(into, optional)] hint: MaybeProp<String>,
    #[prop(optional)] max: Option<usize>,
    #[prop(into, optional)] suggestions: Signal<Vec<String>>,
    #[prop(into, optional)] validate: Option<Callback<String, Option<String>>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let field_id = use_id();
    let caption = label.clone();
    let hint_id = use_id();
    let draft = RwSignal::new(String::new());
    let problem = RwSignal::new(None::<String>);
    let announcement = RwSignal::new(String::new());
    let add = Callback::new(move |raw: String| {
        let tag = raw.trim().to_string();
        if tag.is_empty() {
            return true;
        }
        let mut tags = value.get_untracked();
        let own_problem = problem_of(&tags, &tag, max);
        let refusal =
            own_problem.or_else(|| validate.and_then(|validate| validate.run(tag.clone())));
        if refusal.is_some() {
            problem.set(refusal);
            return false;
        }
        announcement.set(format!("{tag} added"));
        problem.set(None);
        tags.push(tag);
        on_value_change.run(tags);
        true
    });
    let remove = Callback::new(move |index: usize| {
        let mut tags = value.get_untracked();
        let is_known = index < tags.len();
        if !is_known {
            return;
        }
        let gone = tags.remove(index);
        announcement.set(format!("{gone} removed"));
        problem.set(None);
        on_value_change.run(tags);
    });
    let type_text = move |event: ev::Event| {
        problem.set(None);
        let (pieces, rest) = pieces_of(&event_target_value(&event));
        let mut kept = rest;
        for piece in pieces {
            let is_added = add.run(piece.clone());
            if !is_added {
                kept = piece;
            }
        }
        draft.set(kept);
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let text = draft.get_untracked();
        if key == "Enter" {
            event.prevent_default();
            let is_added = add.run(text);
            if is_added {
                draft.set(String::new());
            }
            return;
        }
        let is_erasing = key == "Backspace" && text.is_empty();
        let count = value.with_untracked(Vec::len);
        if is_erasing && count > 0 {
            remove.run(count - 1);
        }
    };
    let offers = Memo::new(move |_| {
        let known = suggestions.get();
        let tags = value.get();
        offers_of(&known, &tags, &draft.get())
    });
    let has_offers = move || offers.with(|offers| !offers.is_empty());
    let is_invalid = move || problem.with(Option::is_some);
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["flex w-full flex-col gap-1.5", &caller_classes])
    };
    let box_class = move || cn(&[CONTROL_RECIPE, BOX, state_of(is_invalid(), disabled.get())]);
    let tag_view = move |tag: String| {
        let own_tag = tag.clone();
        let remove_label = format!("Remove {tag}");
        let drop_tag = move |event: ev::MouseEvent| {
            event.prevent_default();
            let index = value.with_untracked(|tags| tags.iter().position(|held| *held == own_tag));
            if let Some(index) = index {
                remove.run(index);
            }
        };
        view! {
            <span class=TAG>
                <span class="truncate">{tag}</span>
                <button
                    type="button"
                    disabled=move || disabled.get()
                    aria-label=remove_label
                    class=REMOVE
                    on:click=drop_tag
                >
                    <XIcon class="size-3" />
                </button>
            </span>
        }
    };
    let offer_view = move |offer: String| {
        let own_offer = offer.clone();
        let take = move |_: ev::MouseEvent| {
            let is_added = add.run(own_offer.clone());
            if is_added {
                draft.set(String::new());
            }
        };
        view! {
            <button type="button" disabled=move || disabled.get() class=SUGGESTION on:click=take>
                <PlusIcon class="size-3" />
                {offer}
            </button>
        }
    };
    let note = move || {
        let refusal = problem.get();
        if let Some(refusal) = refusal {
            let line = view! {
                <p role="alert" class=PROBLEM>
                    {refusal}
                </p>
            };
            return Some(line.into_any());
        }
        let text = hint.get()?;
        let line = view! { <p class=HINT>{text}</p> };
        Some(line.into_any())
    };
    view! {
        <div data-slot="tags-input" class=classes>
            <Label attr:r#for=field_id.clone()>{caption}</Label>
            <label for=field_id.clone() class=box_class>
                <For each=move || value.get() key=|tag| tag.clone() children=tag_view />
                <input
                    id=field_id.clone()
                    type="text"
                    autocomplete="off"
                    disabled=move || disabled.get()
                    placeholder=move || placeholder.get()
                    prop:value=move || draft.get()
                    aria-label=label
                    aria-describedby=hint_id.clone()
                    aria-invalid=move || is_invalid().to_string()
                    class=FIELD
                    on:input=type_text
                    on:keydown=press_key
                />
            </label>
            <div id=hint_id>{note}</div>
            <Show when=has_offers>
                <div role="group" aria-label="Suggestions" class="flex flex-wrap gap-1">
                    <For each=move || offers.get() key=|offer| offer.clone() children=offer_view />
                </div>
            </Show>
            <LiveRegion message=announcement />
        </div>
    }
}
