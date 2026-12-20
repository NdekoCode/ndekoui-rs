use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CodeIcon, PencilIcon, SearchIcon, TableIcon};

use crate::components::lib::demonstration::pressed_quiet_of;

use super::data::{SUGGESTIONS, Suggestion, SuggestionKind};

const CARD: &str = "bg-card hairline-ring focus-visible:ring-ring dark:bg-foreground/[0.04] flex min-h-14 w-full cursor-pointer items-center gap-3 rounded-xl p-2.5 text-start shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[background-color,box-shadow,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-2 active:scale-[0.97]";

fn kind_icon_of(kind: SuggestionKind) -> AnyView {
    match kind {
        SuggestionKind::Data => view! { <TableIcon class="size-4" /> }.into_any(),
        SuggestionKind::Writing => view! { <PencilIcon class="size-4" /> }.into_any(),
        SuggestionKind::Search => view! { <SearchIcon class="size-4" /> }.into_any(),
        SuggestionKind::Code => view! { <CodeIcon class="size-4" /> }.into_any(),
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
    #[prop(into)] is_picked: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    on_pick: Callback<String>,
) -> impl IntoView {
    let pick = move |_| on_pick.run(suggestion.prompt.to_string());
    let aria_pressed = move || is_picked.get().to_string();
    let class = move || {
        let picked = picked_of(is_picked.get());
        let pressed = pressed_quiet_of(is_pressed.get());
        cn(&[CARD, picked, pressed])
    };
    view! {
        <li class="flex">
            <button
                type="button"
                data-solid="true"
                aria-pressed=aria_pressed
                on:click=pick
                class=class
            >
                <span
                    aria-hidden="true"
                    class="keycap-3d text-muted-foreground inline-flex size-8 shrink-0 items-center justify-center rounded-lg"
                >
                    {kind_icon_of(suggestion.kind)}
                </span>
                <span class="flex min-w-0 flex-col leading-tight">
                    <span class="truncate text-[13px] font-medium">{suggestion.title}</span>
                    <span class="text-muted-foreground truncate text-xs">{suggestion.hint}</span>
                </span>
            </button>
        </li>
    }
}

/// The tasks a person can start from: a pick fills the prompt with the
/// card's task.
#[component]
pub fn Suggestions(
    #[prop(into)] draft: Signal<String>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_pick: Callback<String>,
) -> impl IntoView {
    let cards = SUGGESTIONS.map(|suggestion| {
        let is_picked = Signal::derive(move || draft.with(|text| text == suggestion.prompt));
        let is_pressed = Signal::derive(move || is_pressed_in(pressed.get(), &suggestion));
        view! {
            <SuggestionCard
                suggestion=suggestion
                is_picked=is_picked
                is_pressed=is_pressed
                on_pick=on_pick
            />
        }
    });
    view! {
        <ul aria-label="Suggested tasks" class="grid grid-cols-1 gap-2 @md:grid-cols-2">
            {cards.into_iter().collect_view()}
        </ul>
    }
}
