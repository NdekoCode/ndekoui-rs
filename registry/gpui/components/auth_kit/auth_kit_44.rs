use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CircleCheckIcon, MailIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, html, toast};

use crate::components::auth_kit::parts::account_kit::{email_problem_of, enter_look};
use crate::components::ui::auth_card::{ErrorPresence, clock_of, use_countdown};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::Field;
use crate::components::ui::input::Input;

const RESEND_SECONDS: u32 = 30;

const FIRST_EMAIL: &str = "ines@fernhollow.example";

fn banner_look() -> Look {
    Look::new()
        .ring_width(theme().hairline)
        .w_full()
        .min_w_0()
        .max_w(rems(42.0))
        .rounded(theme().radius_xl)
        .p_3()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 200, Curve::Default)
        .sm(|look| look.pl_4())
}

fn layout_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_4()
        .gap_y_3()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Waiting,
    Editing,
    Verified,
    Closed,
}

fn tone_of(phase: Phase) -> Look {
    match phase {
        Phase::Verified => Look::new()
            .bg(theme().success.opacity(0.1))
            .ring_color(theme().success.opacity(0.2)),
        Phase::Closed => Look::new()
            .bg(theme().foreground.opacity(0.03))
            .ring_color(theme().border),
        _ => Look::new()
            .bg(theme().primary.opacity(0.06))
            .ring_color(theme().primary.opacity(0.2)),
    }
}

fn resend_label_of(seconds: u32) -> String {
    if seconds == 0 {
        return "Send again".to_string();
    }
    format!("Send again in {}", clock_of(seconds))
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

pub struct AuthKit44 {
    key: Key,
}

component!(AuthKit44);
ndekoui_gpui::default_new!(AuthKit44);

#[allow(dead_code)]
impl AuthKit44 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit44 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let phase = use_signal(window, cx, || Phase::Waiting);
        let email = use_signal(window, cx, || FIRST_EMAIL.to_string());
        let draft = use_signal(window, cx, || FIRST_EMAIL.to_string());
        let error = use_signal(window, cx, || None::<String>);
        let seconds = use_countdown(window, cx);
        let left = seconds();
        let has_error = error.read().is_some();
        let send_again = {
            let seconds = seconds.clone();
            move |_: ClickEvent| {
                seconds.set(RESEND_SECONDS);
                toast::success("A new link is on its way", ToastOptions::new());
            }
        };
        let edit = {
            let draft = draft.clone();
            let email = email.clone();
            let error = error.clone();
            let phase = phase.clone();
            move |_: ClickEvent| {
                let current = email.peek().clone();
                draft.set(current);
                error.set(None);
                phase.set(Phase::Editing);
            }
        };
        let save = {
            let draft = draft.clone();
            let email = email.clone();
            let error = error.clone();
            let phase = phase.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = email_problem_of(&draft.peek());
                let has_problem = problem.is_some();
                error.set(problem);
                if has_problem {
                    return;
                }
                let next = draft.peek().trim().to_lowercase();
                email.set(next);
                seconds.set(RESEND_SECONDS);
                phase.set(Phase::Waiting);
            }
        };
        let cancel_on_escape = {
            let phase = phase.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) == WebKey::Escape {
                    phase.set(Phase::Waiting);
                }
            }
        };
        let content = match phase() {
            Phase::Waiting => div()
                .look(layout_look())
                .child(
                    MailIcon::new().look(
                        Look::new()
                            .text_color(theme().primary_ink)
                            .size_4()
                            .flex_shrink_0(),
                    ),
                )
                .child(
                    html::inline()
                        .look(Look::new().min_w_0().flex_1().flex_basis(rems(15.0)))
                        .child(
                            div()
                                .look(Look::new().font_weight(FontWeight::MEDIUM))
                                .child("Verify your email. "),
                        )
                        .child(
                            html::inline()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child("Open the link we sent to ")
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().foreground))
                                        .child(email.to_string()),
                                ),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_1())
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(edit)
                                .child("Change email"),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().tabular())
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .disabled(left > 0)
                                .on_click(send_again)
                                .child(resend_label_of(left)),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().rounded(theme().radius_md))
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let phase = phase.clone();
                                    move |_| phase.set(Phase::Verified)
                                })
                                .child("I opened it"),
                        ),
                )
                .into_any_element(),
            Phase::Editing => control::form(
                save,
                div()
                    .look(cn([
                        Look::new().flex().flex_wrap().items_start().gap_2(),
                        enter_look(),
                    ]))
                    .child(
                        Field::new()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(15.0))
                                    .gap_0(),
                            )
                            .invalid(has_error)
                            .child(
                                Input::new()
                                    .r#type("email")
                                    .aria_label("New email")
                                    .value(draft())
                                    .on_value_change({
                                        let error = error.clone();
                                        move |value: String| {
                                            draft.set(value);
                                            error.set(None);
                                        }
                                    })
                                    .on_key_down(cancel_on_escape)
                                    .on_mounted(focus_mounted),
                            )
                            .child(ErrorPresence::new().error(error())),
                    )
                    .child(Button::new().r#type("submit").child("Send the link"))
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .on_click({
                                let phase = phase.clone();
                                move |_| phase.set(Phase::Waiting)
                            })
                            .child("Cancel"),
                    ),
            )
            .into_any_element(),
            Phase::Verified => div()
                .look(cn([layout_look(), enter_look()]))
                .child(
                    CircleCheckIcon::new().look(
                        Look::new()
                            .text_color(theme().success_foreground)
                            .size_4()
                            .flex_shrink_0(),
                    ),
                )
                .child(
                    html::inline()
                        .look(Look::new().min_w_0().flex_1().flex_basis(rems(10.0)))
                        .child(
                            div()
                                .look(Look::new().font_weight(FontWeight::MEDIUM))
                                .child("Email verified. "),
                        )
                        .child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child("You can now invite people and publish."),
                        ),
                )
                .child(
                    Button::new()
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .aria_label("Close")
                        .on_click({
                            let phase = phase.clone();
                            move |_| phase.set(Phase::Closed)
                        })
                        .child(XIcon::new().look(Look::new().size_4())),
                )
                .into_any_element(),
            Phase::Closed => div()
                .look(cn([layout_look(), enter_look()]))
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .min_w_0()
                                .flex_1(),
                        )
                        .child("The banner is gone for good once the email is verified."),
                )
                .child(
                    Button::new()
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click({
                            let phase = phase.clone();
                            move |_| phase.set(Phase::Waiting)
                        })
                        .child("Show it again"),
                )
                .into_any_element(),
        };
        div()
            .look(cn([banner_look(), tone_of(phase())]))
            .role(Role::Region)
            .aria_label("Email verification")
            .child(content)
    }
}
