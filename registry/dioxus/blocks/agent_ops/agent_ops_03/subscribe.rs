use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BellIcon, CheckIcon};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::session::{Subscription, is_email};

/// Where `NUDGE` takes the id of the field's input.
const ID_SLOT: &str = "__ID__";

/// `NUDGE`: shakes the field that holds the input once, as motion's `x`
/// keyframes `[0, -4, 4, 0]` over 0.28 seconds.
const NUDGE: &str = r#"
const frames = [
  { transform: "translateX(0px)", easing: "ease-in-out" },
  { transform: "translateX(-4px)", easing: "ease-in-out" },
  { transform: "translateX(4px)", easing: "ease-in-out" },
  { transform: "translateX(0px)" },
];
document.getElementById(__ID__)?.parentElement?.animate(frames, { duration: 280 });
"#;

const fn morph_state_of(subscription: Subscription) -> MorphState {
    match subscription {
        Subscription::Idle | Subscription::Invalid => MorphState::Idle,
        Subscription::Busy => MorphState::Busy,
        Subscription::Done => MorphState::Done,
    }
}

fn morph_labels() -> MorphLabels {
    MorphLabels::new("Subscribe", "Subscribing", "Subscribed")
}

fn described_by_of(is_invalid: bool, error_id: &str) -> Option<String> {
    if is_invalid {
        return Some(error_id.to_string());
    }
    None
}

/// The email field and its button, which morphs from asking to subscribed,
/// with the refusal under them, or the address the updates go to and a
/// way to stop them.
#[component]
pub fn Subscribe(
    email: String,
    subscription: Subscription,
    is_pressed: bool,
    on_email_change: EventHandler<String>,
    on_subscribe: EventHandler<()>,
    on_unsubscribe: EventHandler<()>,
) -> Element {
    let field_id = use_id();
    let error_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_invalid = subscription == Subscription::Invalid;
    let is_done = subscription == Subscription::Done;
    let is_busy = subscription == Subscription::Busy;
    let is_locked = is_busy || is_done;
    let described_by = described_by_of(is_invalid, &error_id);
    let button_class = pressed_solid_of(is_pressed);
    let label_for = field_id.clone();
    let nudged_id = field_id.clone();
    let is_refused = !is_email(&email);
    // A refused address nudges the field 4px once; reduced motion keeps the
    // message only.
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let is_still = should_reduce_motion();
        let should_nudge = is_refused && !is_still;
        if should_nudge {
            let id = format!("{nudged_id:?}");
            let source = NUDGE.replace(ID_SLOT, &id);
            let _ = document::eval(&source);
        }
        on_subscribe.call(());
    };

    rsx! {
        section {
            aria_label: "Subscribe to updates",
            class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col gap-3 rounded-xl p-4",
            div { class: "flex items-start gap-3",
                span {
                    "aria-hidden": "true",
                    class: "keycap-3d text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-md",
                    BellIcon { class: "size-3.5" }
                }
                div { class: "flex min-w-0 flex-col gap-0.5",
                    h2 { class: "text-sm font-medium", "Subscribe to updates" }
                    p { class: "text-muted-foreground text-xs",
                        "One email when an incident opens and one when it is resolved"
                    }
                }
            }
            form {
                novalidate: true,
                onsubmit: submit,
                class: "flex flex-col gap-2 @sm:flex-row @sm:items-start",
                div { class: "flex min-w-0 flex-1 flex-col",
                    label { r#for: label_for, class: "sr-only", "Email for updates" }
                    Input {
                        id: field_id,
                        r#type: "email",
                        inputmode: "email",
                        autocomplete: "email",
                        placeholder: "you@company.com",
                        value: email.clone(),
                        disabled: is_locked,
                        aria_invalid: "{is_invalid}",
                        aria_describedby: described_by,
                        on_value_change: on_email_change,
                    }
                }
                MorphButton {
                    r#type: "submit",
                    state: morph_state_of(subscription),
                    labels: morph_labels(),
                    class: button_class,
                }
            }
            div { aria_live: "polite",
                Fold { open: is_invalid,
                    p { id: error_id, class: "text-destructive-ink text-xs",
                        "Enter an address like name@company.com"
                    }
                }
                Fold { open: is_done,
                    div { class: "flex flex-wrap items-center gap-x-3 gap-y-1",
                        p { class: "flex min-w-0 items-center gap-1.5 text-xs",
                            CheckIcon { class: "text-success-foreground size-3.5 shrink-0" }
                            span { class: "truncate", "Updates go to {email}" }
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| on_unsubscribe.call(()),
                            class: "text-muted-foreground -my-1",
                            "Unsubscribe"
                        }
                    }
                }
            }
        }
    }
}
