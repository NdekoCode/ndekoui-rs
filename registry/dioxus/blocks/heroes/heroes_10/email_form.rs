use std::rc::Rc;

use dioxus::prelude::*;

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

/// `readonly` once the form left its idle state, as React leaves it out
/// otherwise.
fn readonly_if(is_locked: bool) -> Option<bool> {
    if is_locked {
        return Some(true);
    }
    None
}

/// The waitlist form: one email field and the button that morphs from
/// joining to joined, with the note under them that turns into a way to
/// use another address once joined.
#[component]
pub fn EmailForm(
    email: String,
    status: MorphState,
    error: Option<&'static str>,
    is_pressed: bool,
    input_ref: Signal<Option<Rc<MountedData>>>,
    on_email_change: EventHandler<String>,
    on_submit: EventHandler<()>,
    on_use_another: EventHandler<()>,
) -> Element {
    let has_error = error.is_some();
    let is_done = status == MorphState::Done;
    let is_locked = status != MorphState::Idle;
    let note_key = note_key_of(is_done);
    let button_class = pressed_solid_of(is_pressed);
    let error_text = error.unwrap_or_default();
    let mut input_ref = input_ref;
    rsx! {
        form {
            novalidate: true,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                on_submit.call(());
            },
            class: "flex w-full max-w-md flex-col gap-2",
            Field { invalid: has_error,
                FieldLabel { class: "sr-only", "{HERO.email_label}" }
                div { class: "flex flex-col gap-2 @md:flex-row",
                    Input {
                        size: ControlSize::Lg,
                        r#type: "email",
                        name: "email",
                        autocomplete: "email",
                        placeholder: HERO.email_placeholder,
                        value: email,
                        on_value_change: move |text: String| on_email_change.call(text),
                        readonly: readonly_if(is_locked),
                        onmounted: move |event: MountedEvent| input_ref.set(Some(event.data())),
                    }
                    MorphButton {
                        r#type: "submit",
                        size: ButtonSize::Lg,
                        state: status,
                        labels: button_labels(),
                        class: button_class,
                    }
                }
                if has_error {
                    FieldError { matching: ErrorMatch::Always, "{error_text}" }
                }
            }
            Swap {
                swap_key: note_key,
                class: "text-muted-foreground min-h-5 justify-center text-xs",
                if !is_done {
                    span { "{HERO.note}" }
                }
                if is_done {
                    span { class: "flex flex-wrap items-center justify-center gap-x-2",
                        span { "{HERO.done_note}" }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Link,
                            onclick: move |_| on_use_another.call(()),
                            class: "h-auto p-0 text-xs",
                            "{HERO.use_another}"
                        }
                    }
                }
            }
        }
    }
}
