pub mod data;
pub mod parts;
pub mod password_field;
pub mod rules;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{BookOpenIcon, MailIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::auth_card::{
    AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton, SwapLabel,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{
    CHECK_MS, KNOWN_EMAIL, MISMATCH, PREVIEW_PASSWORD, PRODUCT_NAME, Stage, stage_for,
};
use self::parts::{PreviewNote, TextField, focus_problem, focus_title, use_delay};
use self::password_field::{PasswordField, RuleList};
use self::rules::{email_problem_of, password_problem_of, required_problem_of};

struct EmailChip {
    key: Key,
    email: String,
    is_locked: bool,
    on_change: EventHandler<()>,
}

component!(EmailChip);

impl EmailChip {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            email: String::new(),
            is_locked: false,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = email.into();
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(()) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for EmailChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            email,
            is_locked,
            on_change,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .py_1()
                    .pr_1()
                    .pl_3(),
            )
            .child(
                MailIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_4()
                        .flex_shrink_0(),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(email),
            )
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .disabled(is_locked)
                    .aria_label("Change email")
                    .on_click(move |_| on_change.call(()))
                    .child("Change"),
            )
    }
}

pub struct Auth07 {
    key: Key,
}

component!(Auth07);
ndekoui_gpui::default_new!(Auth07);

#[allow(dead_code)]
impl Auth07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stage = use_signal(window, cx, || Stage::Email);
        let has_moved = use_signal(window, cx, || false);
        let is_checking = use_signal(window, cx, || false);
        let email = use_signal(window, cx, String::new);
        let email_error = use_signal(window, cx, || None::<String>);
        let name = use_signal(window, cx, String::new);
        let name_error = use_signal(window, cx, || None::<String>);
        let password = use_signal(window, cx, String::new);
        let password_error = use_signal(window, cx, || None::<String>);

        use_delay(window, cx, is_checking, CHECK_MS, {
            let email = email.clone();
            let has_moved = has_moved.clone();
            let is_checking = is_checking.clone();
            let password = password.clone();
            let password_error = password_error.clone();
            let stage = stage.clone();
            move || {
                is_checking.set(false);
                has_moved.set(true);
                let current = *stage.peek();
                match current {
                    Stage::Email => {
                        let next = stage_for(&email.peek());
                        stage.set(next);
                    }
                    Stage::Known => {
                        let is_right = *password.peek() == PREVIEW_PASSWORD;
                        if is_right {
                            stage.set(Stage::SignedIn);
                            focus_title();
                            return;
                        }
                        password_error.set(Some(MISMATCH.to_string()));
                        focus_problem();
                    }
                    Stage::New => {
                        stage.set(Stage::Created);
                        focus_title();
                    }
                    Stage::SignedIn | Stage::Created => {}
                }
            }
        });

        let submit = {
            let email = email.clone();
            let email_error = email_error.clone();
            let is_checking = is_checking.clone();
            let name = name.clone();
            let name_error = name_error.clone();
            let password = password.clone();
            let password_error = password_error.clone();
            let stage = stage.clone();
            move |_: FormEvent| {
                prevent_default();
                if is_checking() {
                    return;
                }
                let current = *stage.peek();
                let has_problem = match current {
                    Stage::Email => {
                        let problem = email_problem_of(&email.peek());
                        email_error.set(problem.clone());
                        problem.is_some()
                    }
                    Stage::Known => {
                        let problem = required_problem_of(&password.peek(), "Enter your password");
                        password_error.set(problem.clone());
                        problem.is_some()
                    }
                    _ => {
                        let name_problem = required_problem_of(&name.peek(), "Enter your name");
                        let password_problem = password_problem_of(&password.peek());
                        let has_name_problem = name_problem.is_some();
                        let has_password_problem = password_problem.is_some();
                        name_error.set(name_problem);
                        password_error.set(password_problem);
                        has_name_problem || has_password_problem
                    }
                };
                if has_problem {
                    focus_problem();
                    return;
                }
                is_checking.set(true);
            }
        };

        let back_to_email = {
            let name_error = name_error.clone();
            let password = password.clone();
            let password_error = password_error.clone();
            let stage = stage.clone();
            move || {
                password.set(String::new());
                password_error.set(None);
                name_error.set(None);
                stage.set(Stage::Email);
            }
        };

        let current = stage();
        let shown_email = email.read().trim().to_string();
        let takes_focus = *has_moved.peek();

        let fields = Drawing::new({
            let current = current.clone();
            move || match current {
                Stage::Email => Roots::new()
                    .child(
                        TextField::new(email, email_error)
                            .label("Email")
                            .kind("email")
                            .autocomplete("username")
                            .placeholder("name@company.com")
                            .read_only(is_checking())
                            .takes_focus(takes_focus),
                    )
                    .child(
                        SubmitButton::new()
                            .label("Continue")
                            .working_label("Looking you up")
                            .is_working(is_checking()),
                    )
                    .child(
                        PreviewNote::new()
                            .text("For an account that exists, use")
                            .secret(KNOWN_EMAIL),
                    )
                    .into_any_element(),
                Stage::Known => Roots::new()
                    .child(
                        EmailChip::new()
                            .email(shown_email.clone())
                            .is_locked(is_checking())
                            .on_change({
                                let back_to_email = back_to_email.clone();
                                move |_| back_to_email()
                            }),
                    )
                    .child(
                        PasswordField::new(password, password_error)
                            .read_only(is_checking())
                            .takes_focus(true),
                    )
                    .child(
                        SubmitButton::new()
                            .label("Sign in")
                            .working_label("Signing in")
                            .is_working(is_checking()),
                    )
                    .child(
                        PreviewNote::new()
                            .text("The password in this preview is")
                            .secret(PREVIEW_PASSWORD),
                    )
                    .into_any_element(),
                Stage::New => Roots::new()
                    .child(
                        EmailChip::new()
                            .email(shown_email.clone())
                            .is_locked(is_checking())
                            .on_change({
                                let back_to_email = back_to_email.clone();
                                move |_| back_to_email()
                            }),
                    )
                    .child(
                        TextField::new(name, name_error)
                            .label("Your name")
                            .autocomplete("name")
                            .placeholder("Oriane Veldt")
                            .read_only(is_checking())
                            .takes_focus(true),
                    )
                    .child(
                        PasswordField::new(password, password_error)
                            .label("Choose a password")
                            .autocomplete("new-password")
                            .read_only(is_checking()),
                    )
                    .child(RuleList::new(password))
                    .child(
                        SubmitButton::new()
                            .label("Create account")
                            .working_label("Creating account")
                            .is_working(is_checking()),
                    )
                    .into_any_element(),
                Stage::SignedIn | Stage::Created => Button::new()
                    .look(Look::new().w_full())
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Lg)
                    .on_click({
                        let back_to_email = back_to_email.clone();
                        move |_| back_to_email()
                    })
                    .child("Sign out")
                    .into_any_element(),
            }
        });

        let mark = if current.is_settled() {
            StatusOrb::new()
                .tone(StatusOrbTone::Success)
                .into_any_element()
        } else {
            AuthMark::new()
                .child(BookOpenIcon::new())
                .into_any_element()
        };

        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .flex()
                    .min_h(vh(100.0))
                    .w_full()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_6()
                    .px_4()
                    .py_10(),
            )
            .role(Role::Main)
            .data("auth-page", true)
            .child(LiveRegion::new().message(current.title()))
            .child(
                AuthCard::new()
                    .footer(SwapLabel::new().text(current.footer()).into_any_element())
                    .child(
                        AuthHead::new()
                            .mark(mark)
                            .title(current.title())
                            .child(current.line()),
                    )
                    .child(control::form(
                        submit,
                        div().child(StepSwap::new().step_key(current.key()).content(move || {
                            div()
                                .look(Look::new().flex().flex_col().gap_4())
                                .child(fields.clone())
                        })),
                    )),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(format!(
                        "{PRODUCT_NAME} keeps your notes on servers you choose."
                    )),
            )
    }
}
