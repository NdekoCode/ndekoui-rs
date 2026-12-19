use dioxus::prelude::*;
use ndekoui_dioxus::icons::ShieldCheckIcon;
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::letter_tile::{LetterTile, LetterTileSize};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator};
use crate::components::ui::switch::Switch;

use super::data::{CODE_LENGTH, SETUP_KEY, SETUP_KEY_TEXT, TODAY};
use super::session::{SecurityState, TwoStep, is_two_step_switched_on};
use super::settings_frame::{ErrorLine, SURFACE, described_by_of};

const SEPARATOR_AFTER: usize = 2;

const SHIELD_TILE: &str = "keycap-3d flex size-8 shrink-0 items-center justify-center rounded-lg transition-colors duration-200";

const SWITCH_HOLDER: &str =
    "inline-flex rounded-full transition-[scale] duration-150 ease-(--ease-out-strong)";

fn verify_labels() -> MorphLabels {
    MorphLabels::new("Turn on", "Checking", "Turned on")
}

fn line_of(two_step: TwoStep) -> String {
    match two_step {
        TwoStep::Off => {
            "Ask for a code from an authenticator app when you sign in on a new device".to_string()
        }
        TwoStep::Setup => "Finish the two steps below to turn it on".to_string(),
        TwoStep::Verifying => "Finish the two steps below to turn it on".to_string(),
        TwoStep::On => format!("On since {TODAY}. A new device asks for a code from your app"),
        TwoStep::ConfirmingOff => "Still on until you confirm below".to_string(),
    }
}

fn verify_state_of(two_step: TwoStep) -> MorphState {
    if two_step == TwoStep::Verifying {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn slot_label_of(index: usize) -> String {
    let position = index + 1;
    format!("Digit {position} of {CODE_LENGTH}")
}

fn is_setting_up(two_step: TwoStep) -> bool {
    let is_setup = two_step == TwoStep::Setup;
    let is_verifying = two_step == TwoStep::Verifying;
    is_setup || is_verifying
}

fn shield_tone_of(is_on: bool) -> &'static str {
    if is_on {
        return "text-success-foreground";
    }
    "text-muted-foreground"
}

/// The setup key to add to an app, then the first code it shows.
#[component]
fn SetupSteps(
    state: SecurityState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_code_change: EventHandler<String>,
    on_verify: EventHandler<()>,
) -> Element {
    let code_label_id = use_id();
    let error_id = use_id();
    let is_verifying = state.two_step == TwoStep::Verifying;
    let has_error = state.code_error.is_some();
    let described_by = described_by_of(has_error, &error_id);
    let is_verify_pressed = pressed == Some("verify");
    let verify_class = pressed_solid_of(is_verify_pressed);
    let verify_state = verify_state_of(state.two_step);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_verify.call(());
    };
    rsx! {
        ol { class: "flex flex-col gap-5 px-4 pt-1 pb-4",
            li { class: "flex gap-3",
                LetterTile { initial: "1", size: LetterTileSize::Lg }
                div { class: "flex min-w-0 flex-1 flex-col gap-2",
                    p { class: "text-[13px] text-pretty",
                        "Add Tidewell to your authenticator app with this setup key"
                    }
                    div { class: "bg-foreground/[0.05] flex w-fit max-w-full items-center gap-1 rounded-lg py-1 ps-3 pe-1",
                        code { class: "font-mono text-[13px] break-all", "{SETUP_KEY}" }
                        CopyButton { text: SETUP_KEY_TEXT, label: "Copy the setup key" }
                    }
                }
            }
            li { class: "flex gap-3",
                LetterTile { initial: "2", size: LetterTileSize::Lg }
                form {
                    novalidate: true,
                    onsubmit: submit,
                    class: "flex min-w-0 flex-1 flex-col gap-2",
                    p {
                        id: code_label_id.clone(),
                        class: "text-[13px] text-pretty",
                        "Enter the six-digit code your app shows"
                    }
                    OtpField {
                        length: CODE_LENGTH,
                        value: state.code.clone(),
                        autocomplete: "one-time-code",
                        read_only: is_verifying,
                        aria_labelledby: code_label_id.clone(),
                        aria_describedby: described_by,
                        on_value_change: move |value: String| on_code_change.call(value),
                        on_value_complete: move |_: String| on_verify.call(()),
                        class: "gap-1.5",
                        for index in 0..CODE_LENGTH {
                            OtpFieldInput {
                                key: "{index}",
                                aria_label: slot_label_of(index),
                                "aria-invalid": "{has_error}",
                                class: "size-9",
                            }
                            if index == SEPARATOR_AFTER {
                                OtpFieldSeparator {}
                            }
                        }
                    }
                    ErrorLine {
                        id: error_id,
                        error: state.code_error.clone(),
                        attempts: state.attempts,
                    }
                    div { class: "flex flex-wrap items-center gap-x-3 gap-y-2 pt-1",
                        MorphButton {
                            r#type: "submit",
                            size: ButtonSize::Sm,
                            state: verify_state,
                            labels: verify_labels(),
                            class: verify_class,
                        }
                        p { class: "text-muted-foreground text-xs",
                            "This preview takes any six digits"
                        }
                    }
                }
            }
        }
    }
}

/// Asks before two-step goes off: Escape keeps it on.
#[component]
fn TurnOffConfirm(on_keep: EventHandler<()>, on_confirm: EventHandler<()>) -> Element {
    let keep_on_escape = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key != "Escape" {
            return;
        }
        event.prevent_default();
        on_keep.call(());
    };
    rsx! {
        div {
            role: "group",
            "aria-label": "Turn off two-step verification",
            onkeydown: keep_on_escape,
            class: "bg-warning/10 mx-4 mb-4 flex flex-col gap-3 rounded-lg p-3",
            p { class: "text-[13px] text-pretty",
                span { class: "font-medium", "Turn off two-step verification?" }
                " Anyone who gets into one of your sign-in accounts gets into Tidewell too."
            }
            div { class: "flex flex-wrap justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "data-keep-two-step": "true",
                    onclick: move |_| on_keep.call(()),
                    "Keep it on"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Destructive,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_confirm.call(()),
                    "Turn off"
                }
            }
        }
    }
}

/// The switch grows a setup panel under it; the first code turns it on.
#[component]
pub fn TwoStepCard(
    state: SecurityState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_switch: EventHandler<bool>,
    on_code_change: EventHandler<String>,
    on_verify: EventHandler<()>,
    on_turn_off: EventHandler<()>,
) -> Element {
    let label_id = use_id();
    let line_id = use_id();
    let two_step = state.two_step;
    let is_checked = is_two_step_switched_on(two_step);
    let is_verifying = two_step == TwoStep::Verifying;
    let is_on = two_step == TwoStep::On;
    let shows_setup = is_setting_up(two_step);
    let is_confirming_off = two_step == TwoStep::ConfirmingOff;
    let line = line_of(two_step);
    let shield_class = cn(&[SHIELD_TILE, shield_tone_of(is_on)]);
    let is_switch_pressed = pressed == Some("two-step");
    let holder_class = cn(&[SWITCH_HOLDER, pressed_quiet_of(is_switch_pressed)]);
    rsx! {
        div { class: SURFACE,
            div { class: "flex items-center gap-3 px-4 py-3",
                span { class: shield_class,
                    ShieldCheckIcon { class: "size-4" }
                }
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    p {
                        id: label_id.clone(),
                        class: "text-[13px] font-medium",
                        "Two-step verification"
                    }
                    p {
                        id: line_id.clone(),
                        class: "text-muted-foreground flex min-w-0 text-xs",
                        Swap { swap_key: line.clone(), class: "min-w-0", "{line}" }
                    }
                }
                span { class: holder_class,
                    Switch {
                        checked: is_checked,
                        disabled: is_verifying,
                        on_checked_change: on_switch,
                        "data-two-step": "true",
                        aria_labelledby: label_id.clone(),
                        aria_describedby: line_id.clone(),
                    }
                }
            }
            Fold { open: shows_setup,
                SetupSteps {
                    state: state.clone(),
                    pressed,
                    on_code_change,
                    on_verify,
                }
            }
            Fold { open: is_confirming_off,
                TurnOffConfirm {
                    on_keep: move |_: ()| on_switch.call(true),
                    on_confirm: on_turn_off,
                }
            }
        }
    }
}
