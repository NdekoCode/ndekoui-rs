use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::recipes::{ControlSize, FOCUS_RING};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::ButtonSize;
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::session::{NotifyState, NotifyStatus};

const EDIT_LINK: &str =
    "text-primary-ink mt-1 rounded-sm text-xs font-medium underline-offset-4 hover:underline";

/// Where `NUDGE` takes the id of the reason.
const ID_SLOT: &str = "__ID__";

/// `NUDGE`: shakes the reason once, as motion's `x` keyframes over 0.32 seconds.
const NUDGE: &str = r#"
const frames = [
  { transform: "translateX(0px)", easing: "ease-in-out" },
  { transform: "translateX(-4px)", easing: "ease-in-out" },
  { transform: "translateX(4px)", easing: "ease-in-out" },
  { transform: "translateX(-2px)", easing: "ease-in-out" },
  { transform: "translateX(0px)" },
];
document.getElementById(__ID__)?.animate(frames, { duration: 320 });
"#;

/// The hint's `initial` look, `{ x: 0 }`.
const STILL_STYLE: &str = "transform:none";

const fn submit_state_of(status: NotifyStatus) -> MorphState {
    match status {
        NotifyStatus::Idle => MorphState::Idle,
        NotifyStatus::Saving => MorphState::Busy,
        NotifyStatus::Confirmed => MorphState::Done,
    }
}

fn submit_labels() -> MorphLabels {
    MorphLabels::new("Notify me", "Saving", "Saved")
}

fn described_by_of(has_error: bool, hint_id: &str) -> Option<String> {
    if has_error {
        return Some(hint_id.to_string());
    }
    None
}

fn readonly_if(is_saving: bool) -> Option<bool> {
    if is_saving {
        return Some(true);
    }
    None
}

/// The reason shakes its head once each time an address is refused.
fn use_nudge_on_refusal(refusals: i32, hint_id: String) {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut seen_refusals = use_hook(|| CopyValue::new(refusals));
    // Effects run once the page has the render, and never on the server.
    let nudge = use_reactive((&refusals,), move |(count,)| {
        let is_still = *should_reduce_motion.peek();
        let seen = seen_refusals.cloned();
        seen_refusals.set(count);
        let is_new_refusal = count > seen;
        if !is_new_refusal || is_still {
            return;
        }
        let id = format!("{hint_id:?}");
        let source = NUDGE.replace(ID_SLOT, &id);
        let _ = document::eval(&source);
    });
    use_effect(nudge);
}

/// The form that asks for an address, then the message that it is on the list.
#[component]
pub fn NotifyForm(
    state: NotifyState,
    is_pressed: bool,
    on_type: EventHandler<String>,
    on_submit: EventHandler<()>,
    on_edit: EventHandler<()>,
) -> Element {
    let field_id = use_id();
    let hint_id = use_id();
    use_nudge_on_refusal(state.refusals, hint_id.clone());
    let is_confirmed = state.status == NotifyStatus::Confirmed;
    let is_saving = state.status == NotifyStatus::Saving;
    let has_error = state.error.is_some();
    let error_text = state.error.unwrap_or_default();
    let described_by = described_by_of(has_error, &hint_id);
    let address = state.email.trim().to_string();
    let label_for = field_id.clone();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_submit.call(());
    };
    let done_class = cn(&["rounded-sm text-sm font-medium", FOCUS_RING]);
    let edit_class = cn(&[EDIT_LINK, FOCUS_RING]);
    rsx! {
        AnimatedSize {
            if !is_confirmed {
                form {
                    novalidate: true,
                    onsubmit: submit,
                    class: "flex flex-col gap-2.5",
                    label { r#for: label_for, class: "text-[13px] font-medium",
                        "Email me when booking opens again"
                    }
                    div { class: "flex flex-col gap-2 @sm:flex-row",
                        Input {
                            id: field_id,
                            "data-notify-field": "true",
                            r#type: "email",
                            inputmode: "email",
                            autocomplete: "email",
                            "spellcheck": "false",
                            placeholder: "you@clinic.com",
                            value: state.email,
                            readonly: readonly_if(is_saving),
                            aria_invalid: "{has_error}",
                            aria_describedby: described_by,
                            on_value_change: on_type,
                            size: ControlSize::Lg,
                            class: "@sm:flex-1",
                        }
                        MorphButton {
                            r#type: "submit",
                            size: ButtonSize::Lg,
                            state: submit_state_of(state.status),
                            labels: submit_labels(),
                            class: pressed_solid_of(is_pressed),
                        }
                    }
                    if has_error {
                        p {
                            id: hint_id,
                            style: STILL_STYLE,
                            class: "text-destructive-ink text-xs",
                            "{error_text}"
                        }
                    } else {
                        p { class: "text-muted-foreground text-xs",
                            "One email, then the address is deleted."
                        }
                    }
                }
            }
            if is_confirmed {
                div { class: "flex items-start gap-2.5 transition-opacity duration-200 starting:opacity-0",
                    DrawnCheck {
                        tone: DrawnCheckTone::Success,
                        entrance: DrawnCheckEntrance::Draw,
                        pace: DrawnCheckPace::Calm,
                        class: "mt-px",
                    }
                    div { class: "flex min-w-0 flex-col items-start gap-1",
                        p {
                            "data-notify-done": "true",
                            tabindex: "-1",
                            class: done_class,
                            "You are on the list"
                        }
                        p { class: "text-muted-foreground text-[13px] text-pretty",
                            "We will email "
                            span { class: "text-foreground font-medium break-all", "{address}" }
                            " once, when booking opens again."
                        }
                        button {
                            r#type: "button",
                            onclick: move |_| on_edit.call(()),
                            class: edit_class,
                            "Use another address"
                        }
                    }
                }
            }
        }
    }
}
