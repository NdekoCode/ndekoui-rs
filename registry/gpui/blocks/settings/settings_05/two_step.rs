use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::ShieldCheckIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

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
use super::settings_frame::{ErrorLine, surface_look};

const SEPARATOR_AFTER: usize = 2;

const CODE_LABEL: &str = "Enter the six-digit code your app shows";

fn shield_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn switch_holder_look() -> Look {
    Look::new()
        .flex()
        .rounded_full()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
}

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
        TwoStep::On => {
            format!("On since {TODAY}. A new device asks for a code from your app")
        }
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

fn shield_tone_of(is_on: bool) -> Look {
    if is_on {
        return Look::new().text_color(theme().success_foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

struct SetupSteps {
    key: Key,
    state: SecurityState,
    pressed: Option<&'static str>,
    on_code_change: EventHandler<String>,
    on_verify: EventHandler<()>,
}

component!(SetupSteps);

impl SetupSteps {
    #[track_caller]
    pub fn new(state: SecurityState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_code_change: Callback::new(|_| {}),
            on_verify: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_code_change(mut self, on_code_change: impl Fn(String) + 'static) -> Self {
        self.on_code_change = Callback::new(on_code_change);
        self
    }

    pub fn on_verify(mut self, on_verify: impl Fn(()) + 'static) -> Self {
        self.on_verify = Callback::new(on_verify);
        self
    }
}

impl RenderOnce for SetupSteps {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            on_code_change,
            on_verify,
            ..
        } = self;

        let error_id = use_id(window, cx);
        let is_verifying = state.two_step == TwoStep::Verifying;
        let has_error = state.code_error.is_some();
        let is_verify_pressed = pressed == Some("verify");
        let verify_look = pressed_solid_of(is_verify_pressed);
        let verify_state = verify_state_of(state.two_step);
        let submit = {
            let on_verify = on_verify.clone();
            move |_: FormEvent| {
                prevent_default();
                on_verify.call(());
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_5().px_4().pt_1().pb_4())
            .role(Role::List)
            .child(
                div()
                    .look(Look::new().flex().gap_3())
                    .child(LetterTile::new().initial("1").size(LetterTileSize::Lg))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_2())
                            .child(div().look(Look::new().text_size(px(13.0))).child(
                                "Add Tidewell to your authenticator app with this setup key",
                            ))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.05))
                                            .flex()
                                            .w_fit()
                                            .max_w_full()
                                            .items_center()
                                            .gap_1()
                                            .rounded(theme().radius_lg)
                                            .py_1()
                                            .pl_3()
                                            .pr_1(),
                                    )
                                    .child(
                                        div()
                                            .look(cn([
                                                Look::new().font_family(MONO),
                                                Look::new().font_family(MONO).text_size(px(13.0)),
                                            ]))
                                            .child(SETUP_KEY),
                                    )
                                    .child(
                                        CopyButton::new()
                                            .text(SETUP_KEY_TEXT)
                                            .label("Copy the setup key"),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_3())
                    .child(LetterTile::new().initial("2").size(LetterTileSize::Lg))
                    .child(control::form(
                        submit,
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_2())
                            .child(
                                div()
                                    .look(Look::new().text_size(px(13.0)))
                                    .child(CODE_LABEL),
                            )
                            .child(
                                OtpField::new()
                                    .look(Look::new().gap_1p5())
                                    .length(CODE_LENGTH)
                                    .value(state.code.clone())
                                    .autocomplete("one-time-code")
                                    .read_only(is_verifying)
                                    .aria_label(CODE_LABEL)
                                    .when_some(state.code_error.clone(), |parent, error| {
                                        parent.aria_description(error)
                                    })
                                    .on_value_change(move |value: String| {
                                        on_code_change.call(value)
                                    })
                                    .on_value_complete(move |_: String| on_verify.call(()))
                                    .children((0..CODE_LENGTH).flat_map(|index| {
                                        Roots::new()
                                            .child(
                                                OtpFieldInput::new()
                                                    .key(index)
                                                    .look(Look::new().size_9())
                                                    .aria_label(slot_label_of(index))
                                                    .aria_invalid(has_error),
                                            )
                                            .when(index == SEPARATOR_AFTER, |parent| {
                                                parent.child(OtpFieldSeparator::new())
                                            })
                                    })),
                            )
                            .child(
                                ErrorLine::new()
                                    .id(error_id)
                                    .when_some(state.code_error.clone(), |parent, error| {
                                        parent.error(error)
                                    })
                                    .attempts(state.attempts),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_3()
                                            .gap_y_2()
                                            .pt_1(),
                                    )
                                    .child(
                                        MorphButton::new()
                                            .look(verify_look)
                                            .r#type("submit")
                                            .size(ButtonSize::Sm)
                                            .state(verify_state)
                                            .labels(verify_labels()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("This preview takes any six digits"),
                                    ),
                            ),
                    )),
            )
    }
}

struct TurnOffConfirm {
    key: Key,
    on_keep: EventHandler<()>,
    on_confirm: EventHandler<()>,
}

component!(TurnOffConfirm);

impl TurnOffConfirm {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_keep: Callback::new(|_| {}),
            on_confirm: Callback::new(|_| {}),
        }
    }

    pub fn on_keep(mut self, on_keep: impl Fn(()) + 'static) -> Self {
        self.on_keep = Callback::new(on_keep);
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(()) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }
}

impl RenderOnce for TurnOffConfirm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            on_keep,
            on_confirm,
            ..
        } = self;

        let keep_on_escape = {
            let on_keep = on_keep.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key != "Escape" {
                    return;
                }
                prevent_default();
                on_keep.call(());
            }
        };
        html::tag()
            .look(
                Look::new()
                    .bg(theme().warning.opacity(0.1))
                    .mx_4()
                    .mb_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .role(Role::Group)
            .aria_label("Turn off two-step verification")
            .on_key_down(keep_on_escape)
            .child(
                html::inline()
                    .look(Look::new().text_size(px(13.0)))
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child("Turn off two-step verification?"),
                    )
                    .child(
                        " Anyone who gets into one of your sign-in accounts gets into Tidewell too.",
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().justify_end().gap_2())
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_keep.call(()))
                            .child("Keep it on"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Destructive)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_confirm.call(()))
                            .child("Turn off"),
                    ),
            )
    }
}

pub struct TwoStepCard {
    key: Key,
    state: SecurityState,
    pressed: Option<&'static str>,
    on_switch: EventHandler<bool>,
    on_code_change: EventHandler<String>,
    on_verify: EventHandler<()>,
    on_turn_off: EventHandler<()>,
}

component!(TwoStepCard);

#[allow(dead_code)]
impl TwoStepCard {
    #[track_caller]
    pub fn new(state: SecurityState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            on_switch: Callback::new(|_| {}),
            on_code_change: Callback::new(|_| {}),
            on_verify: Callback::new(|_| {}),
            on_turn_off: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_switch(mut self, on_switch: impl Fn(bool) + 'static) -> Self {
        self.on_switch = Callback::new(on_switch);
        self
    }

    pub fn on_code_change(mut self, on_code_change: impl Fn(String) + 'static) -> Self {
        self.on_code_change = Callback::new(on_code_change);
        self
    }

    pub fn on_verify(mut self, on_verify: impl Fn(()) + 'static) -> Self {
        self.on_verify = Callback::new(on_verify);
        self
    }

    pub fn on_turn_off(mut self, on_turn_off: impl Fn(()) + 'static) -> Self {
        self.on_turn_off = Callback::new(on_turn_off);
        self
    }
}

impl RenderOnce for TwoStepCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            on_switch,
            on_code_change,
            on_verify,
            on_turn_off,
            ..
        } = self;

        let two_step = state.two_step;
        let is_checked = is_two_step_switched_on(two_step);
        let is_verifying = two_step == TwoStep::Verifying;
        let is_on = two_step == TwoStep::On;
        let shows_setup = is_setting_up(two_step);
        let is_confirming_off = two_step == TwoStep::ConfirmingOff;
        let line = line_of(two_step);
        let shield_look = cn([shield_tile_look(), shield_tone_of(is_on)]);
        let is_switch_pressed = pressed == Some("two-step");
        let holder_look = cn([switch_holder_look(), pressed_quiet_of(is_switch_pressed)]);
        div()
            .look(surface_look())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3().px_4().py_3())
                    .child(
                        div()
                            .look(shield_look)
                            .child(ShieldCheckIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Two-step verification"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .min_w_0()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        Swap::new()
                                            .look(Look::new().min_w_0())
                                            .swap_key(line.clone())
                                            .content(move || line.clone()),
                                    ),
                            ),
                    )
                    .child(
                        div().look(holder_look).child(
                            Switch::new()
                                .checked(is_checked)
                                .disabled(is_verifying)
                                .on_checked_change({
                                    let on_switch = on_switch.clone();
                                    move |event| on_switch.call(event)
                                })
                                .data("two-step", true),
                        ),
                    ),
            )
            .child(
                Fold::new().open(shows_setup).child(
                    SetupSteps::new(state.clone())
                        .pressed(pressed)
                        .on_code_change(move |event| on_code_change.call(event))
                        .on_verify(move |event| on_verify.call(event)),
                ),
            )
            .child(
                Fold::new().open(is_confirming_off).child(
                    TurnOffConfirm::new()
                        .on_keep(move |_: ()| on_switch.call(true))
                        .on_confirm(move |event| on_turn_off.call(event)),
                ),
            )
    }
}
