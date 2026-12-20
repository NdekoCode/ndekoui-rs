use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::ShieldCheckIcon;
use ndekoui_leptos::{cn, use_id};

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

fn slots_view(has_error: Signal<bool>) -> impl IntoView {
    let slots = (0..CODE_LENGTH).map(move |index| {
        let is_separated = index == SEPARATOR_AFTER;
        let is_invalid = move || has_error.get().to_string();
        view! {
            <OtpFieldInput
                attr:aria-invalid=is_invalid
                aria_label=slot_label_of(index)
                class="size-9"
            />
            {is_separated.then(|| view! { <OtpFieldSeparator /> })}
        }
    });
    slots.collect_view()
}

/// The setup key to add to an app, then the first code it shows.
#[component]
fn SetupSteps(
    state: Signal<SecurityState>,
    pressed: Signal<Option<&'static str>>,
    on_code_change: Callback<String>,
    on_verify: Callback<()>,
) -> impl IntoView {
    let code_label_id = use_id();
    let error_id = use_id();
    let code = Signal::derive(move || state.with(|state| state.code.clone()));
    let code_error = Signal::derive(move || state.with(|state| state.code_error.clone()));
    let attempts = Signal::derive(move || state.with(|state| state.attempts));
    let two_step = Memo::new(move |_| state.with(|state| state.two_step));
    let is_verifying = Signal::derive(move || two_step.get() == TwoStep::Verifying);
    let verify_state = Signal::derive(move || verify_state_of(two_step.get()));
    let has_error = Signal::derive(move || code_error.with(Option::is_some));
    let described_by = {
        let error_id = error_id.clone();
        Signal::derive(move || described_by_of(has_error.get(), &error_id))
    };
    let verify_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("verify");
        pressed_solid_of(is_pressed).to_string()
    });
    let complete = Callback::new(move |_: String| on_verify.run(()));
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_verify.run(());
    };
    let labelled_by = code_label_id.clone();
    view! {
        <ol class="flex flex-col gap-5 px-4 pt-1 pb-4">
            <li class="flex gap-3">
                <LetterTile initial="1" size=LetterTileSize::Lg />
                <div class="flex min-w-0 flex-1 flex-col gap-2">
                    <p class="text-[13px] text-pretty">
                        "Add Tidewell to your authenticator app with this setup key"
                    </p>
                    <div class="bg-foreground/[0.05] flex w-fit max-w-full items-center gap-1 rounded-lg py-1 ps-3 pe-1">
                        <code class="font-mono text-[13px] break-all">{SETUP_KEY}</code>
                        <CopyButton text=SETUP_KEY_TEXT label="Copy the setup key" />
                    </div>
                </div>
            </li>
            <li class="flex gap-3">
                <LetterTile initial="2" size=LetterTileSize::Lg />
                <form
                    novalidate=true
                    on:submit=submit
                    class="flex min-w-0 flex-1 flex-col gap-2"
                >
                    <p id=code_label_id class="text-[13px] text-pretty">
                        "Enter the six-digit code your app shows"
                    </p>
                    <OtpField
                        length=CODE_LENGTH
                        value=code
                        autocomplete="one-time-code"
                        read_only=is_verifying
                        aria_labelledby=labelled_by
                        aria_describedby=described_by
                        on_value_change=on_code_change
                        on_value_complete=complete
                        class="gap-1.5"
                    >
                        {slots_view(has_error)}
                    </OtpField>
                    <ErrorLine id=error_id error=code_error attempts=attempts />
                    <div class="flex flex-wrap items-center gap-x-3 gap-y-2 pt-1">
                        <MorphButton
                            r#type="submit"
                            size=ButtonSize::Sm
                            state=verify_state
                            labels=verify_labels()
                            class=verify_class
                        />
                        <p class="text-muted-foreground text-xs">
                            "This preview takes any six digits"
                        </p>
                    </div>
                </form>
            </li>
        </ol>
    }
}

/// Asks before two-step goes off: Escape keeps it on.
#[component]
fn TurnOffConfirm(on_keep: Callback<()>, on_confirm: Callback<()>) -> impl IntoView {
    let keep_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_keep.run(());
    };
    view! {
        <div
            role="group"
            aria-label="Turn off two-step verification"
            on:keydown=keep_on_escape
            class="bg-warning/10 mx-4 mb-4 flex flex-col gap-3 rounded-lg p-3"
        >
            <p class="text-[13px] text-pretty">
                <span class="font-medium">"Turn off two-step verification?"</span>
                " Anyone who gets into one of your sign-in accounts gets into Tidewell too."
            </p>
            <div class="flex flex-wrap justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:data-keep-two-step="true"
                    on_click=move |_| on_keep.run(())
                >
                    "Keep it on"
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Destructive
                    size=ButtonSize::Sm
                    on_click=move |_| on_confirm.run(())
                >
                    "Turn off"
                </Button>
            </div>
        </div>
    }
}

/// The switch grows a setup panel under it; the first code turns it on.
#[component]
pub fn TwoStepCard(
    state: Signal<SecurityState>,
    pressed: Signal<Option<&'static str>>,
    on_switch: Callback<bool>,
    on_code_change: Callback<String>,
    on_verify: Callback<()>,
    on_turn_off: Callback<()>,
) -> impl IntoView {
    let label_id = use_id();
    let line_id = use_id();
    let two_step = Memo::new(move |_| state.with(|state| state.two_step));
    let is_checked = Signal::derive(move || is_two_step_switched_on(two_step.get()));
    let is_verifying = Signal::derive(move || two_step.get() == TwoStep::Verifying);
    let shows_setup = Signal::derive(move || is_setting_up(two_step.get()));
    let is_confirming_off = Signal::derive(move || two_step.get() == TwoStep::ConfirmingOff);
    let line = Signal::derive(move || line_of(two_step.get()));
    let shield_class = move || {
        let is_on = two_step.get() == TwoStep::On;
        cn(&[SHIELD_TILE, shield_tone_of(is_on)])
    };
    let holder_class = move || {
        let is_pressed = pressed.get() == Some("two-step");
        cn(&[SWITCH_HOLDER, pressed_quiet_of(is_pressed)])
    };
    let keep_on = Callback::new(move |()| on_switch.run(true));
    let labelled_by = label_id.clone();
    let described_by = line_id.clone();
    view! {
        <div class=SURFACE>
            <div class="flex items-center gap-3 px-4 py-3">
                <span class=shield_class>
                    <ShieldCheckIcon class="size-4" />
                </span>
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <p id=label_id class="text-[13px] font-medium">
                        "Two-step verification"
                    </p>
                    <p id=line_id class="text-muted-foreground flex min-w-0 text-xs">
                        <Swap swap_key=line class="min-w-0">
                            {move || line.get()}
                        </Swap>
                    </p>
                </div>
                <span class=holder_class>
                    <Switch
                        checked=is_checked
                        disabled=is_verifying
                        on_checked_change=on_switch
                        attr:data-two-step="true"
                        attr:aria-labelledby=labelled_by
                        attr:aria-describedby=described_by
                    />
                </span>
            </div>
            <Fold open=shows_setup>
                <SetupSteps
                    state=state
                    pressed=pressed
                    on_code_change=on_code_change
                    on_verify=on_verify
                />
            </Fold>
            <Fold open=is_confirming_off>
                <TurnOffConfirm on_keep=keep_on on_confirm=on_turn_off />
            </Fold>
        </div>
    }
}
