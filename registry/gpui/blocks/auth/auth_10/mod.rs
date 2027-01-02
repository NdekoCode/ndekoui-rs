pub mod data;
pub mod inbox;
pub mod parts;
pub mod password_field;
pub mod rules;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{ArrowLeftIcon, CheckIcon, UmbrellaIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton, clock_of, use_countdown};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{JOURNEY, PRODUCT_NAME, RESEND_SECONDS, Stage, WORK_MS, sent_line_of};
use self::inbox::InboxWindow;
use self::parts::{BrandLine, StepTitle, TextField, focus_problem, use_delay};
use self::password_field::{PasswordField, RuleList};
use self::rules::{email_problem_of, password_problem_of};

fn dot_idle_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn dot_current_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn dot_past_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.1))
        .text_color(theme().success_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn is_past(stage: Stage, current: Stage) -> bool {
    let is_finished = current == Stage::Done;
    stage < current || is_finished
}

fn dot_look_of(stage: Stage, current: Stage) -> Look {
    if is_past(stage, current) {
        return dot_past_look();
    }
    if stage == current {
        return dot_current_look();
    }
    dot_idle_look()
}

fn label_look_of(stage: Stage, current: Stage) -> Look {
    if stage == current {
        return Look::new()
            .text_color(theme().foreground)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .transition(Moves::COLORS, 200, Curve::Default)
            .max_sm(|look| look.sr_only());
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
        .transition(Moves::COLORS, 200, Curve::Default)
        .max_sm(|look| look.sr_only())
}

fn current_mark_of(stage: Stage, current: Stage) -> Option<&'static str> {
    (stage == current).then_some("step")
}

fn resend_label_of(seconds: u32) -> String {
    if seconds == 0 {
        return "Send a new link".to_string();
    }
    let clock = clock_of(seconds);
    format!("New link in {clock}")
}

struct Journey {
    key: Key,
    current: Stage,
}

component!(Journey);

impl Journey {
    #[track_caller]
    pub fn new(current: Stage) -> Self {
        Self {
            key: Key::here(),
            current,
        }
    }
}

impl RenderOnce for Journey {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { current, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_5()
                    .gap_y_2(),
            )
            .role(Role::List)
            .aria_label("Password reset")
            .children(
                JOURNEY
                    .into_iter()
                    .enumerate()
                    .map(|(index, (stage, label))| {
                        html::tag()
                            .key(label)
                            .look(Look::new().flex().items_center().gap_2())
                            .when_some(current_mark_of(stage, current), |parent, text| {
                                parent.aria_current(text)
                            })
                            .child(
                                div()
                                    .look(dot_look_of(stage, current))
                                    .data("aria-hidden", true)
                                    .child(
                                        Swap::new()
                                            .swap_key(is_past(stage, current).to_string())
                                            .content({
                                                let current = current.clone();
                                                let stage = stage.clone();
                                                move || {
                                                    if is_past(stage, current) {
                                                        CheckIcon::new()
                                                            .look(Look::new().size_3p5())
                                                            .into_any_element()
                                                    } else {
                                                        (index + 1).to_string().into_any_element()
                                                    }
                                                }
                                            }),
                                    ),
                            )
                            .child(div().look(label_look_of(stage, current)).child(label))
                    }),
            )
    }
}

pub struct Auth10 {
    key: Key,
}

component!(Auth10);
ndekoui_gpui::default_new!(Auth10);

#[allow(dead_code)]
impl Auth10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stage = use_signal(window, cx, || Stage::Forgot);
        let has_moved = use_signal(window, cx, || false);
        let is_working = use_signal(window, cx, || false);
        let sent_count = use_signal(window, cx, || 0_u32);
        let seconds = use_countdown(window, cx);
        let email = use_signal(window, cx, String::new);
        let email_error = use_signal(window, cx, || None::<String>);
        let password = use_signal(window, cx, String::new);
        let password_error = use_signal(window, cx, || None::<String>);
        let repeated = use_signal(window, cx, String::new);
        let repeated_error = use_signal(window, cx, || None::<String>);

        let mark_sent = {
            let seconds = seconds.clone();
            let sent_count = sent_count.clone();
            let stage = stage.clone();
            move || {
                *sent_count.write() += 1;
                seconds.set(RESEND_SECONDS);
                stage.set(Stage::Sent);
            }
        };

        use_delay(window, cx, is_working, WORK_MS, {
            let has_moved = has_moved.clone();
            let is_working = is_working.clone();
            let mark_sent = mark_sent.clone();
            let stage = stage.clone();
            move || {
                is_working.set(false);
                has_moved.set(true);
                let was_choosing = *stage.peek() == Stage::Choose;
                if was_choosing {
                    stage.set(Stage::Done);
                    return;
                }
                mark_sent();
            }
        });

        let ask_link = {
            let email = email.clone();
            let email_error = email_error.clone();
            let is_working = is_working.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_working() {
                    return;
                }
                let problem = email_problem_of(&email.peek());
                let has_problem = problem.is_some();
                email_error.set(problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                is_working.set(true);
            }
        };

        let save_password = {
            let is_working = is_working.clone();
            let password = password.clone();
            let password_error = password_error.clone();
            let repeated = repeated.clone();
            let repeated_error = repeated_error.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_working() {
                    return;
                }
                let password_problem = password_problem_of(&password.peek());
                let is_same = *password.peek() == *repeated.peek();
                let repeated_problem =
                    (!is_same).then(|| "The two passwords are different".to_string());
                let has_password_problem = password_problem.is_some();
                password_error.set(password_problem);
                repeated_error.set(repeated_problem);
                if has_password_problem || !is_same {
                    focus_problem();
                    return;
                }
                is_working.set(true);
            }
        };

        let open_link = {
            let password = password.clone();
            let repeated = repeated.clone();
            let stage = stage.clone();
            move |_| {
                password.set(String::new());
                repeated.set(String::new());
                stage.set(Stage::Choose);
            }
        };

        let start_again = {
            let has_moved = has_moved.clone();
            let stage = stage.clone();
            move || {
                has_moved.set(true);
                stage.set(Stage::Forgot);
            }
        };

        let current = stage();
        let takes_focus = *has_moved.peek();
        let shown_email = email.read().trim().to_string();

        let shown_step = Drawing::new({
            let current = current.clone();
            let shown_email = shown_email.clone();
            move || match current {
                Stage::Forgot => Roots::new()
                    .child(
                        StepTitle::new()
                            .title("Forgot your password?")
                            .takes_focus(takes_focus)
                            .child("Tell us the email you sign in with and we send a link."),
                    )
                    .child(control::form(
                        ask_link.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                TextField::new(email, email_error)
                                    .label("Email")
                                    .kind("email")
                                    .autocomplete("username")
                                    .placeholder("name@company.com")
                                    .read_only(is_working()),
                            )
                            .child(
                                SubmitButton::new()
                                    .label("Send the link")
                                    .working_label("Sending the link")
                                    .is_working(is_working()),
                            ),
                    ))
                    .into_any_element(),
                Stage::Sent => Roots::new()
                    .child(
                        StepTitle::new()
                            .title("Check your inbox")
                            .takes_focus(true)
                            .child("We wrote to ")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(shown_email.clone()),
                            )
                            .child(format!(
                                ". {} Press the button inside the email to go on.",
                                sent_line_of(sent_count())
                            )),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_2())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Lg)
                                    .disabled(seconds() > 0)
                                    .focusable_when_disabled(true)
                                    .on_click({
                                        let mark_sent = mark_sent.clone();
                                        move |_| mark_sent()
                                    })
                                    .child(
                                        div()
                                            .look(Look::new().tabular())
                                            .child(resend_label_of(seconds())),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Lg)
                                    .on_click({
                                        let start_again = start_again.clone();
                                        move |_| start_again()
                                    })
                                    .child(ArrowLeftIcon::new())
                                    .child("Use another email"),
                            ),
                    )
                    .into_any_element(),
                Stage::Choose => Roots::new()
                    .child(
                        StepTitle::new()
                            .title("Choose a new password")
                            .takes_focus(true)
                            .child("Every other device is signed out once you save it."),
                    )
                    .child(control::form(
                        save_password.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                PasswordField::new(password, password_error)
                                    .label("New password")
                                    .autocomplete("new-password")
                                    .read_only(is_working()),
                            )
                            .child(RuleList::new(password))
                            .child(
                                PasswordField::new(repeated, repeated_error)
                                    .label("Repeat it")
                                    .autocomplete("new-password")
                                    .read_only(is_working()),
                            )
                            .child(
                                SubmitButton::new()
                                    .label("Save password")
                                    .working_label("Saving password")
                                    .is_working(is_working()),
                            ),
                    ))
                    .into_any_element(),
                Stage::Done => Roots::new()
                    .child(StatusOrb::new().tone(StatusOrbTone::Success))
                    .child(StepTitle::new().title("All set").takes_focus(true).child(
                        "Your new password works from now on. The link in the email is closed.",
                    ))
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .size(ButtonSize::Lg)
                            .on_click({
                                let start_again = start_again.clone();
                                move |_| start_again()
                            })
                            .child("Back to the start"),
                    )
                    .into_any_element(),
            }
        });

        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .flex_col()
                    .gap_10()
                    .px_4()
                    .py_6()
                    .sm(|look| look.px_8()),
            )
            .data("auth-page", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(64.0))
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        BrandLine::new()
                            .name(PRODUCT_NAME)
                            .child(UmbrellaIcon::new().look(Look::new().size_4())),
                    )
                    .child(Journey::new(current)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .grid()
                            .w_full()
                            .max_w(rems(64.0))
                            .flex_1()
                            .items_start()
                            .gap_10()
                            .lg(|look| {
                                look.grid_columns(&[Track::Fr(1.0), Track::Fr(1.1)])
                                    .items_center()
                                    .gap_16()
                            }),
                    )
                    .role(Role::Main)
                    .child(
                        AnimatedSize::new()
                            .content_look(Look::new().relative())
                            .child(
                                StepSwap::new()
                                    .step_key(current.key())
                                    .content(move || shown_step.clone()),
                            ),
                    )
                    .child(
                        InboxWindow::new(current)
                            .email(shown_email)
                            .on_open_link(open_link),
                    ),
            )
    }
}
