use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::SearchIcon;
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::streamed_text::StreamedInk;

use super::data::{SUGGESTIONS, Suggestion, SuggestionId, answer_text_of};
use super::session::AnswerId;

const WORD_MS: u32 = 38;

/// The question field over the suggested questions, and the answer that
/// folds open under them, its words inking in one after the other.
#[component]
pub fn AskBar(
    #[prop(into)] question: Signal<String>,
    #[prop(into)] answer_id: Signal<Option<AnswerId>>,
    #[prop(into)] is_streaming: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
    on_type: Callback<String>,
    on_ask: Callback<()>,
    on_pick: Callback<SuggestionId>,
) -> impl IntoView {
    let field_id = use_id();
    let answer_region_id = use_id();
    let has_answer = Signal::derive(move || answer_id.get().is_some());
    let ask = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_ask.run(());
    };
    let ask_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("ask");
        cn(&["h-10 shrink-0", pressed_solid_of(is_pressed)])
    });
    let suggestion_item = move |suggestion: &'static Suggestion| {
        let id = suggestion.id;
        let pick = move |_| on_pick.run(id);
        view! {
            <li>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=pick
                >
                    {suggestion.label}
                </Button>
            </li>
        }
    };
    // The answer draws again for each new answer, as React keys it by its
    // id, so its words ink in again.
    let answer = move || {
        let id = answer_id.get()?;
        let text = answer_text_of(id);
        let shown = view! {
            <div class="bg-foreground/[0.04] flex flex-col gap-1 rounded-lg p-3">
                <p class="text-muted-foreground text-xs">"Answer"</p>
                <p class="max-w-prose text-[13px] leading-relaxed text-pretty">
                    <StreamedInk text=text is_streaming=is_streaming word_ms=WORD_MS />
                </p>
            </div>
        };
        Some(shown)
    };

    view! {
        <section aria-label="Ask" class="flex flex-col gap-3">
            <form on:submit=ask class="flex items-center gap-2">
                <div class="relative min-w-0 flex-1">
                    <label for=field_id.clone() class="sr-only">
                        "Ask about your runs, tasks and spend"
                    </label>
                    <SearchIcon class="text-muted-foreground pointer-events-none absolute start-3 top-1/2 size-4 -translate-y-1/2" />
                    <Input
                        id=field_id
                        attr:autocomplete="off"
                        attr:placeholder="Ask about your runs, tasks and spend"
                        value=question
                        attr:aria-controls=answer_region_id.clone()
                        on_value_change=on_type
                        class="h-10 rounded-lg ps-9"
                    />
                </div>
                <Button r#type="submit" size=ButtonSize::Lg class=ask_class>
                    "Ask"
                </Button>
            </form>
            <ul aria-label="Suggested questions" class="flex flex-wrap gap-1.5">
                {SUGGESTIONS.iter().map(suggestion_item).collect_view()}
            </ul>
            <Fold open=has_answer id=answer_region_id>
                {answer}
            </Fold>
        </section>
    }
}
