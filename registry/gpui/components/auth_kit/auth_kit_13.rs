use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::auth_kit::parts::code_check::{CodeCheckField, use_code_check};
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::ui::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::qr_code::QrCode;

const PREVIEW_CODE: &str = "135790";

const SETUP_KEY: &str = "K7QXM2VD5TRB4HWC";

const SETUP_KEY_LABEL: &str = "K7QX M2VD 5TRB 4HWC";

const SETUP_URI: &str =
    "otpauth://totp/Halden:zola.mbeki@halden.example?secret=K7QXM2VD5TRB4HWC&issuer=Halden";

fn step_number_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "set-up"
}

struct SetupStep {
    key: Key,
    number: usize,
    title: String,
    children: Vec<AnyElement>,
}

component!(SetupStep);

impl SetupStep {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            number: 0,
            title: String::new(),
            children: Vec::new(),
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }
}

impl ParentElement for SetupStep {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SetupStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            number,
            title,
            children,
            ..
        } = self;

        div()
            .look(Look::new().flex().gap_3())
            .child(
                div()
                    .look(step_number_look())
                    .data("aria-hidden", true)
                    .child(number.to_string()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .gap_3()
                            .pt_0p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .children(children),
            )
    }
}

pub struct AuthKit13 {
    key: Key,
}

component!(AuthKit13);
ndekoui_gpui::default_new!(AuthKit13);

#[allow(dead_code)]
impl AuthKit13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_done = use_signal(window, cx, || false);
        let check = use_code_check(window, cx, PREVIEW_CODE, {
            let is_done = is_done.clone();
            move || is_done.set(true)
        });
        let submit = {
            let check = check.clone();
            move |_: FormEvent| {
                prevent_default();
                check.submit();
            }
        };
        let start_over = {
            let check = check.clone();
            let is_done = is_done.clone();
            move |_: ()| {
                check.reset();
                is_done.set(false);
            }
        };

        let shown_step = Drawing::new({
            let is_done = is_done.clone();
            move || {
                match is_done() {
                true => {
                    DoneStep::new()
                        .title("Two-factor sign in is on")
                        .action("Set up again")
                        .on_action(start_over.clone())
                        .child(
                            "From now on we ask for a code from your app after your password.",
                        )
                        .into_any_element()
                }
                false => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .title("Add an authenticator app")
                                .child(
                                    "It shows a new code every thirty seconds, even offline.",
                                ),
                        )
                        .child(
                            control::form(
                                submit.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_6())
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_6())
                                            .role(Role::List)
                                            .child(
                                                SetupStep::new()
                                                    .number(1)
                                                    .title("Scan this code with your authenticator app")
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .flex_col()
                                                                    .gap_4()
                                                                    .sm(|look| look.flex_row().items_center()),
                                                            )
                                                            .child(
                                                                QrCode::new()
                                                                    .look(
                                                                        Look::new()
                                                                            .ring(theme().hairline, theme().border)
                                                                            .size(rems(11.0))
                                                                            .self_center(),
                                                                    )
                                                                    .value(SETUP_URI)
                                                                    .label("QR code that adds Halden to your authenticator app"),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new().flex().min_w_0().flex_1().flex_col().gap_2(),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .text_xs()
                                                                                    .line_height(rems(1.0)),
                                                                            )
                                                                            .child(
                                                                                "No camera at hand? Type this key in the app instead.",
                                                                            ),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .bg(theme().foreground.opacity(0.04))
                                                                                    .flex()
                                                                                    .items_center()
                                                                                    .gap_2()
                                                                                    .rounded(theme().radius_lg)
                                                                                    .py_1p5()
                                                                                    .pr_1p5()
                                                                                    .pl_3(),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        cn([
                                                                                            Look::new().font_family(MONO),
                                                                                            Look::new()
                                                                                                .min_w_0()
                                                                                                .flex_1()
                                                                                                .font_family(MONO)
                                                                                                .text_xs()
                                                                                                .line_height(rems(1.0)),
                                                                                        ]),
                                                                                    )
                                                                                    .child(SETUP_KEY_LABEL),
                                                                            )
                                                                            .child(
                                                                                CopyButton::new()
                                                                                    .text(SETUP_KEY)
                                                                                    .label("Copy the setup key"),
                                                                            ),
                                                                    ),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                SetupStep::new()
                                                    .number(2)
                                                    .title("Type the code the app shows now")
                                                    .child(
                                                        div()
                                                            .look(Look::new().max_w_80())
                                                            .child(CodeCheckField::new(check).label("Six digit code")),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        SubmitButton::new()
                                            .label("Turn on two-factor sign in")
                                            .working_label("Checking the code")
                                            .is_working(check.is_checking()),
                                    ),
                            ),
                        )
                        .child(
                            PreviewNote::new()
                                .text(
                                    "The setup key is made up. The code this preview accepts is",
                                )
                                .secret(PREVIEW_CODE),
                        )
                        .into_any_element()
                }
            }
            }
        });

        AuthCard::new().look(Look::new().max_w(rems(32.0))).child(
            StepSwap::new()
                .step_key(key_of(is_done()))
                .content(move || shown_step.clone()),
        )
    }
}
