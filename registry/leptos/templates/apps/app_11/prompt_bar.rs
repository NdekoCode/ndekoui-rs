use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{DiceIcon, SlidersIcon};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::textarea::Textarea;

use super::model::Studio;

#[component]
pub fn PromptBar(studio: RwSignal<Studio>) -> impl IntoView {
    let prompt = Signal::derive(move || studio.with(|studio| studio.prompt.clone()));
    let error = Signal::derive(move || studio.with(|studio| studio.prompt_error.clone()));
    let has_error = move || error.get().is_some().to_string();
    let is_running = Memo::new(move |_| studio.with(Studio::is_running));
    let cost = Memo::new(move |_| studio.with(Studio::cost_label));
    let send_on_enter = move |event: ev::KeyboardEvent| {
        let is_enter = event.key() == "Enter";
        let is_new_line = event.shift_key();
        if !is_enter || is_new_line {
            return;
        }
        event.prevent_default();
        studio.update(Studio::generate);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        studio.update(Studio::generate);
    };
    let action = move || {
        if is_running.get() {
            return view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    on_click=move |_| studio.update(Studio::cancel)
                >
                    "Cancel"
                </Button>
            }
            .into_any();
        }
        view! { <Button r#type="submit">"Draw"</Button> }.into_any()
    };
    view! {
        <form
            novalidate=true
            on:submit=submit
            class="surface-raised mx-auto flex w-full max-w-2xl flex-col gap-1 rounded-2xl p-2"
        >
            <div on:keydown=send_on_enter>
                <Textarea
                    value=prompt
                    attr:rows="2"
                    attr:aria-label="Describe the picture"
                    attr:aria-invalid=has_error
                    attr:placeholder="Describe the picture"
                    on_value_change=move |text: String| {
                        studio.update(|studio| studio.change_prompt(text));
                    }
                    class="min-h-14 resize-none border-0 bg-transparent px-2 py-1.5 shadow-none ring-0 focus-visible:ring-0 dark:bg-transparent"
                />
            </div>
            <div class="px-2">
                <ErrorPresence error=error />
            </div>
            <div class="flex items-center gap-1">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label="Settings"
                    on_click=move |_| studio.update(|studio| studio.is_settings_open = true)
                    class="@4xl:hidden"
                >
                    <SlidersIcon />
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label="Fill in an idea"
                    on_click=move |_| studio.update(Studio::take_idea)
                >
                    <DiceIcon />
                </Button>
                <span class="text-muted-foreground min-w-0 flex-1 truncate px-1 text-xs tabular-nums">
                    {move || cost.get()}
                </span>
                {action}
            </div>
        </form>
    }
}
