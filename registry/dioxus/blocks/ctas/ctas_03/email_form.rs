use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::SECTION;
use super::session::FormStatus;

/// Where `NUDGE` takes the id of the field's input.
const ID_SLOT: &str = "__ID__";

/// `NUDGE`: shakes the field that holds the input once, as motion's `x`
/// keyframes over 0.3 seconds.
const NUDGE: &str = r#"
const frames = [
  { transform: "translateX(0px)", easing: "ease-in-out" },
  { transform: "translateX(-4px)", easing: "ease-in-out" },
  { transform: "translateX(4px)", easing: "ease-in-out" },
  { transform: "translateX(-2px)", easing: "ease-in-out" },
  { transform: "translateX(0px)" },
];
document.getElementById(__ID__)?.parentElement?.animate(frames, { duration: 300 });
"#;

const fn morph_state_of(form: FormStatus) -> MorphState {
    match form {
        FormStatus::Sending => MorphState::Busy,
        FormStatus::Sent => MorphState::Done,
        FormStatus::Idle | FormStatus::Invalid => MorphState::Idle,
    }
}

fn morph_labels() -> MorphLabels {
    MorphLabels::new("Get started", "Sending", "Sent")
}

fn described_by_of(is_invalid: bool, hint_id: &str) -> Option<String> {
    if is_invalid {
        return Some(hint_id.to_string());
    }
    None
}

fn readonly_if(is_locked: bool) -> Option<bool> {
    if is_locked {
        return Some(true);
    }
    None
}

/// The field shakes its head once each time an address is refused.
fn use_nudge_on_refusal(attempts: u32, input_id: String) {
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run once the page has the render, and never on the server.
    let nudge = use_reactive((&attempts,), move |(count,)| {
        let is_still = should_reduce_motion();
        let is_refusal = count > 0;
        if !is_refusal || is_still {
            return;
        }
        let id = format!("{input_id:?}");
        let source = NUDGE.replace(ID_SLOT, &id);
        let _ = document::eval(&source);
    });
    use_effect(nudge);
}

/// The work email field and the button that morphs from asking to sent,
/// with the refusal under them, or the address the link went to and a way
/// to use another one.
#[component]
pub fn EmailForm(
    email: String,
    form: FormStatus,
    attempts: u32,
    sent_to: String,
    is_pressed: bool,
    on_type: EventHandler<String>,
    on_submit: EventHandler<()>,
    on_reset: EventHandler<()>,
) -> Element {
    let hint_id = use_id();
    let input_id = use_id();
    use_nudge_on_refusal(attempts, input_id.clone());
    let is_invalid = form == FormStatus::Invalid;
    let is_sent = form == FormStatus::Sent;
    let is_sending = form == FormStatus::Sending;
    let is_locked = is_sending || is_sent;
    let described_by = described_by_of(is_invalid, &hint_id);
    let pressed = pressed_solid_of(is_pressed);
    let button_class = cn(&["shrink-0", pressed]);
    let label_for = input_id.clone();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_submit.call(());
    };
    rsx! {
        form {
            novalidate: true,
            onsubmit: submit,
            class: "@container flex flex-col gap-2",
            div { class: "flex flex-col gap-2 @md:flex-row",
                div { class: "min-w-0 flex-1",
                    label { r#for: label_for, class: "sr-only", "{SECTION.email_label}" }
                    Input {
                        id: input_id,
                        name: "email",
                        r#type: "email",
                        size: ControlSize::Lg,
                        autocomplete: "email",
                        placeholder: SECTION.placeholder,
                        value: email,
                        readonly: readonly_if(is_locked),
                        aria_invalid: "{is_invalid}",
                        aria_describedby: described_by,
                        on_value_change: on_type,
                    }
                }
                MorphButton {
                    r#type: "submit",
                    size: ButtonSize::Lg,
                    state: morph_state_of(form),
                    labels: morph_labels(),
                    idle_icon: rsx! {
                        ArrowRightIcon {}
                    },
                    class: button_class,
                }
            }
            Fold { open: is_invalid,
                p { id: hint_id, class: "text-destructive-ink text-xs",
                    "Enter an address like name@company.com"
                }
            }
            Fold { open: is_sent,
                div { class: "flex items-center gap-2 pt-1 text-[13px]",
                    if is_sent {
                        DrawnCheck {
                            tone: DrawnCheckTone::Success,
                            entrance: DrawnCheckEntrance::Draw,
                        }
                    }
                    span { class: "text-muted-foreground min-w-0 flex-1 truncate",
                        "We sent a sign-in link to {sent_to}"
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_reset.call(()),
                        class: "shrink-0",
                        "Use another email"
                    }
                }
            }
        }
    }
}
