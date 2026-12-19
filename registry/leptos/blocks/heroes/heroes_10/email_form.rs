use leptos::ev;
use leptos::html;
use leptos::prelude::*;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::field::{ErrorMatch, Field, FieldError, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphState};

use super::data::{HERO, button_labels};

fn note_key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "note"
}

/// The waitlist form: one email field and the button that morphs from
/// joining to joined, with the note under them that turns into a way to
/// use another address once joined.
#[component]
pub fn EmailForm(
    #[prop(into)] email: Signal<String>,
    #[prop(into)] status: Signal<MorphState>,
    #[prop(into)] error: Signal<Option<&'static str>>,
    is_pressed: Signal<bool>,
    input_ref: NodeRef<html::Input>,
    on_email_change: Callback<String>,
    on_submit: Callback<()>,
    on_use_another: Callback<()>,
) -> impl IntoView {
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let is_done = move || status.get() == MorphState::Done;
    let is_locked = move || status.get() != MorphState::Idle;
    let note_key = Signal::derive(move || note_key_of(is_done()).to_string());
    let button_class = Signal::derive(move || pressed_solid_of(is_pressed.get()).to_string());
    let error_text = move || error.get().unwrap_or_default();
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_submit.run(());
    };
    let note = move || {
        if is_done() {
            return view! {
                <span class="flex flex-wrap items-center justify-center gap-x-2">
                    <span>{HERO.done_note}</span>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Link
                        on_click=move |_| on_use_another.run(())
                        class="h-auto p-0 text-xs"
                    >
                        {HERO.use_another}
                    </Button>
                </span>
            }
            .into_any();
        }
        view! { <span>{HERO.note}</span> }.into_any()
    };
    view! {
        <form novalidate=true on:submit=submit class="flex w-full max-w-md flex-col gap-2">
            <Field invalid=has_error>
                <FieldLabel class="sr-only">{HERO.email_label}</FieldLabel>
                <div class="flex flex-col gap-2 @md:flex-row">
                    <Input
                        node_ref=input_ref
                        size=ControlSize::Lg
                        value=email
                        on_value_change=on_email_change
                        attr:r#type="email"
                        attr:name="email"
                        attr:autocomplete="email"
                        attr:placeholder=HERO.email_placeholder
                        attr:readonly=is_locked
                    />
                    <MorphButton
                        r#type="submit"
                        size=ButtonSize::Lg
                        state=status
                        labels=button_labels()
                        class=button_class
                    />
                </div>
                <Show when=move || has_error.get()>
                    <FieldError matching=ErrorMatch::Always>{error_text}</FieldError>
                </Show>
            </Field>
            <Swap swap_key=note_key class="text-muted-foreground min-h-5 justify-center text-xs">
                {note}
            </Swap>
        </form>
    }
}
