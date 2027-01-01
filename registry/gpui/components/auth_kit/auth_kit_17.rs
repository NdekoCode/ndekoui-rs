use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::MonitorIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{
    AuthCard, AuthHead, AuthMark, ErrorPresence, StepSwap, SubmitButton,
};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator, OtpValidation};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const CHECK_MS: u64 = 1000;

const CODE_LENGTH: usize = 8;

const SEPARATOR_AFTER: usize = 3;

const DEVICE_CODE: &str = "HLDN7K4P";

const DEVICE_CODE_LABEL: &str = "HLDN-7K4P";

fn screen_look() -> Look {
    Look::new()
        .bg(theme().foreground)
        .text_color(theme().background)
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .rounded(theme().radius_lg)
        .px_4()
        .py_5()
        .text_center()
}

const DETAILS: [(&str, &str); 3] = [
    ("Device", "Living room TV"),
    ("Place", "Goma, DR Congo"),
    ("Asks for", "Watching your shared boards"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Code,
    Confirm,
    Allowed,
    Refused,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Code => "code",
        Step::Confirm => "confirm",
        Step::Allowed => "allowed",
        Step::Refused => "refused",
    }
}

fn slot_label_of(index: usize) -> String {
    let position = index + 1;
    format!("Character {position} of {CODE_LENGTH}")
}

fn code_problem_of(code: &str) -> Option<String> {
    if code.len() < CODE_LENGTH {
        return Some("Enter the eight characters on the screen".to_string());
    }
    if code != DEVICE_CODE {
        return Some("No device is waiting with this code".to_string());
    }
    None
}

pub struct AuthKit17 {
    key: Key,
}

component!(AuthKit17);
ndekoui_gpui::default_new!(AuthKit17);

#[allow(dead_code)]
impl AuthKit17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit17 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Code);
        let code = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let is_checking = use_signal(window, cx, || false);
        let finish = {
            let code = code.clone();
            let error = error.clone();
            let is_checking = is_checking.clone();
            let step = step.clone();
            move || {
                is_checking.set(false);
                let problem = code_problem_of(&code.peek());
                let is_right = problem.is_none();
                error.set(problem);
                if is_right {
                    step.set(Step::Confirm);
                }
            }
        };
        use_after(
            window,
            cx,
            {
                let is_checking = is_checking.clone();
                move || *is_checking.read()
            },
            CHECK_MS,
            finish,
        );

        let change_code = {
            let code = code.clone();
            let error = error.clone();
            move |text: String| {
                code.set(text);
                error.set(None);
            }
        };
        let submit = {
            let code = code.clone();
            let error = error.clone();
            let is_checking = is_checking.clone();
            move |_: FormEvent| {
                prevent_default();
                let is_short = code.peek().len() < CODE_LENGTH;
                if is_short {
                    error.set(code_problem_of(&code.peek()));
                    return;
                }
                is_checking.set(true);
            }
        };
        let start_over = {
            let code = code.clone();
            let error = error.clone();
            let step = step.clone();
            move |_: ()| {
                code.set(String::new());
                error.set(None);
                step.set(Step::Code);
            }
        };
        let uppercase = use_callback(window, cx, move |text: String| text.to_ascii_uppercase());

        let current = step();
        let shown_step = Drawing::new({
            let current = current.clone();
            move || {
                match current {
                Step::Code => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .mark(
                                    AuthMark::new().child(MonitorIcon::new()).into_any_element(),
                                )
                                .title("Connect a device")
                                .child(
                                    "Type the code it shows. You will not need your password on it.",
                                ),
                        )
                        .child(
                            div()
                                .look(screen_look())
                                .child(
                                    div()
                                        .look(
                                            Look::new().text_xs().line_height(rems(1.0)).opacity(0.7),
                                        )
                                        .child("On the TV in this preview"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .font_family(MONO)
                                                .text_xl()
                                                .line_height(rems(1.75))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(DEVICE_CODE_LABEL),
                                ),
                        )
                        .child(
                            control::form(
                                submit.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        Field::new()
                                            .look(Look::new().gap_0())
                                            .invalid(error.read().is_some())
                                            .child(
                                                FieldLabel::new()
                                                    .look(Look::new().mb_1p5())
                                                    .child("Code on the screen"),
                                            )
                                            .child(
                                                OtpField::new()
                                                    .look(Look::new().justify_between().gap_1())
                                                    .length(CODE_LENGTH)
                                                    .value(code())
                                                    .validation_type(OtpValidation::Alphanumeric)
                                                    .normalize_value(
                                                        Callback::new({
                                                            let uppercase = uppercase.clone();
                                                            move |event| uppercase.call(event)
                                                        }),
                                                    )
                                                    .autocomplete("off")
                                                    .read_only(is_checking())
                                                    .on_value_change(change_code.clone())
                                                    .on_value_complete({
                                                        let is_checking = is_checking.clone();
                                                        move |_: String| is_checking.set(true)
                                                    })
                                                    .children(
                                                        (0..CODE_LENGTH)
                                                            .flat_map(|index| {
                                                                Roots::new()
                                                                    .child(
                                                                        OtpFieldInput::new()
                                                                            .key(index)
                                                                            .look(
                                                                                Look::new().size(rems(1.875)).sm(|look| look.size_9()),
                                                                            )
                                                                            .aria_label(slot_label_of(index)),
                                                                    )
                                                                    .when(
                                                                        index == SEPARATOR_AFTER,
                                                                        |parent| parent.child(OtpFieldSeparator::new()),
                                                                    )
                                                            }),
                                                    ),
                                            )
                                            .child(ErrorPresence::new().error(error())),
                                    )
                                    .child(
                                        SubmitButton::new()
                                            .label("Find the device")
                                            .working_label("Looking for it")
                                            .is_working(is_checking()),
                                    ),
                            ),
                        )
                        .into_any_element()
                }
                Step::Confirm => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .title("Is this your device")
                                .child("Allow it only if you are looking at it right now."),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .ring(theme().hairline, theme().border)
                                        .children_look(|look| {
                                            look
                                                .not_last(|look| {
                                                    look.border_b(px(1.0)).border_color(theme().border)
                                                })
                                        })
                                        .rounded(theme().radius_lg)
                                        .text_size(px(13.0)),
                                )
                                .children(
                                    DETAILS
                                        .into_iter()
                                        .map(|(term, detail)| {
                                            div()
                                                .id(term)
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .items_start()
                                                        .justify_between()
                                                        .gap_4()
                                                        .px_3()
                                                        .py_2p5(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .flex_shrink_0(),
                                                        )
                                                        .child(term),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .min_w_0()
                                                                .text_right()
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(detail),
                                                )
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_2())
                                .child(
                                    Button::new()
                                        .look(Look::new().w_full())
                                        .r#type("button")
                                        .size(ButtonSize::Lg)
                                        .on_click({
                                            let step = step.clone();
                                            move |_| step.set(Step::Allowed)
                                        })
                                        .child("Allow this device"),
                                )
                                .child(
                                    StepAction::new()
                                        .on_action({
                                            let step = step.clone();
                                            move |_| step.set(Step::Refused)
                                        })
                                        .child("It is not mine"),
                                ),
                        )
                        .into_any_element()
                }
                Step::Allowed => {
                    DoneStep::new()
                        .title("Look at your TV")
                        .action("Connect another device")
                        .on_action(start_over.clone())
                        .child(
                            "It is signed in. You can disconnect it from your account at any time.",
                        )
                        .into_any_element()
                }
                Step::Refused => {
                    Roots::new()
                        .child(
                            div()
                                .look(Look::new())
                                .role(Role::Status)
                                .child(
                                    AuthHead::new()
                                        .mark(
                                            StatusOrb::new()
                                                .tone(StatusOrbTone::Error)
                                                .into_any_element(),
                                        )
                                        .title("Device refused")
                                        .child(
                                            "The code no longer works. If somebody sent it to you, they wanted access to your account.",
                                        ),
                                ),
                        )
                        .child(
                            StepAction::new()
                                .on_action(start_over.clone())
                                .child("Enter another code"),
                        )
                        .into_any_element()
                }
            }
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(current))
                .content(move || shown_step.clone()),
        )
    }
}
