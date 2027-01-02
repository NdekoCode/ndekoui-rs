use gpui::{Empty, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{ArrowLeftIcon, FingerprintIcon, KeyIcon, MailIcon, SmartphoneIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::auth_card::{AuthDivider, AuthMark, SubmitButton, clock_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::code_field::CodeField;
use super::data::{PREVIEW_CODE, PREVIEW_PASSWORD, Step};
use super::parts::{PreviewNote, StepTitle, TextField};
use super::password_field::{PasswordField, RuleList};
use super::session::Session;

fn form_look() -> Look {
    Look::new().flex().flex_col().gap_4()
}

fn head_look() -> Look {
    Look::new().items_center().text_center()
}

fn resend_label_of(seconds: u32) -> String {
    if seconds == 0 {
        return "Send it again".to_string();
    }
    let clock = clock_of(seconds);
    format!("Send it again in {clock}")
}

struct SwitchLine {
    key: Key,
    line: &'static str,
    action: &'static str,
    on_action: EventHandler<()>,
}

component!(SwitchLine);

impl SwitchLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            line: "",
            action: "",
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn action(mut self, action: &'static str) -> Self {
        self.action = action;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(()) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for SwitchLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            line,
            action,
            on_action,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap_x_1p5()
                    .text_size(px(13.0)),
            )
            .child(line)
            .child(
                Button::new()
                    .look(Look::new().h_auto().px_0())
                    .r#type("button")
                    .variant(ButtonVariant::Link)
                    .on_click(move |_| on_action.call(()))
                    .child(action),
            )
    }
}

struct BackToSignIn {
    key: Key,
    session: Session,
}

component!(BackToSignIn);

impl BackToSignIn {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderOnce for BackToSignIn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { session, .. } = self;

        Button::new()
            .look(Look::new().w_full())
            .r#type("button")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Lg)
            .on_click(move |_| session.go_to(Step::SignIn))
            .child(ArrowLeftIcon::new())
            .child("Back to sign in")
    }
}

struct ResendButton {
    key: Key,
    session: Session,
}

component!(ResendButton);

impl ResendButton {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderOnce for ResendButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { session, .. } = self;

        let seconds = session.seconds.cloned();
        Button::new()
            .look(Look::new().w_full().tabular())
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Lg)
            .disabled(seconds > 0)
            .focusable_when_disabled(true)
            .on_click(move |_| session.resend())
            .child(resend_label_of(seconds))
    }
}

pub struct SignInStep {
    key: Key,
    session: Session,
}

roots!(SignInStep);

#[allow(dead_code)]
impl SignInStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for SignInStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        let is_working = session.is_working.cloned();
        let takes_focus = *session.has_moved.peek();
        let notice = session.notice.cloned();
        Roots::new()
            .child(
                StepTitle::new()
                    .look(head_look())
                    .title("Sign in")
                    .takes_focus(takes_focus)
                    .child("Use the email and password you chose."),
            )
            .when_some(notice, |parent, notice| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().success.opacity(0.1))
                                .text_color(theme().success_foreground)
                                .rounded(theme().radius_lg)
                                .px_3()
                                .py_2()
                                .text_size(px(13.0)),
                        )
                        .role(Role::Status)
                        .child(notice),
                )
            })
            .child(control::form(
                {
                    let session = session.clone();
                    move |_: FormEvent| {
                        prevent_default();
                        session.submit();
                    }
                },
                div()
                    .look(form_look())
                    .child(
                        TextField::new(session.email, session.email_error)
                            .label("Email")
                            .kind("email")
                            .autocomplete("username")
                            .placeholder("name@company.com")
                            .read_only(is_working),
                    )
                    .child(
                        PasswordField::new(session.password, session.password_error)
                            .read_only(is_working)
                            .aside(
                                Button::new()
                                    .look(
                                        Look::new()
                                            .h_auto()
                                            .px_0()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .r#type("button")
                                    .variant(ButtonVariant::Link)
                                    .on_click({
                                        let session = session.clone();
                                        move |_| session.go_to(Step::Forgot)
                                    })
                                    .child("Forgot password?")
                                    .into_any_element(),
                            ),
                    )
                    .child(
                        SubmitButton::new()
                            .label("Sign in")
                            .working_label("Signing in")
                            .is_working(is_working),
                    ),
            ))
            .child(
                PreviewNote::new()
                    .text("This preview accepts any email with the password")
                    .secret(PREVIEW_PASSWORD),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Lg)
                    .on_click(move |_| session.go_to(Step::Start))
                    .child(ArrowLeftIcon::new())
                    .child("Other ways to sign in"),
            )
    }
}

pub struct SignUpStep {
    key: Key,
    session: Session,
}

roots!(SignUpStep);

#[allow(dead_code)]
impl SignUpStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for SignUpStep {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { session, .. } = self;

        let is_working = session.is_working.cloned();
        Roots::new()
            .child(
                StepTitle::new()
                    .look(head_look())
                    .title("Create your account")
                    .takes_focus(true)
                    .child("Three fields, then a code to check your email."),
            )
            .child(control::form(
                {
                    let session = session.clone();
                    move |_: FormEvent| {
                        prevent_default();
                        session.submit();
                    }
                },
                div()
                    .look(form_look())
                    .child(
                        TextField::new(session.name, session.name_error)
                            .label("Your name")
                            .autocomplete("name")
                            .placeholder("Oriane Veldt")
                            .read_only(is_working),
                    )
                    .child(
                        TextField::new(session.email, session.email_error)
                            .label("Email")
                            .kind("email")
                            .autocomplete("email")
                            .placeholder("name@company.com")
                            .read_only(is_working),
                    )
                    .child(
                        PasswordField::new(session.password, session.password_error)
                            .autocomplete("new-password")
                            .read_only(is_working),
                    )
                    .children(RuleList::new(session.password).roots(window, cx))
                    .child(
                        SubmitButton::new()
                            .label("Create account")
                            .working_label("Creating account")
                            .is_working(is_working),
                    ),
            ))
            .child(
                SwitchLine::new()
                    .line("Already have an account?")
                    .action("Sign in")
                    .on_action(move |_| session.go_to(Step::Start)),
            )
    }
}

struct CodeForm {
    key: Key,
    session: Session,
    working_label: &'static str,
}

component!(CodeForm);

impl CodeForm {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
            working_label: "",
        }
    }

    pub fn working_label(mut self, working_label: &'static str) -> Self {
        self.working_label = working_label;
        self
    }
}

impl RenderOnce for CodeForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            session,
            working_label,
            ..
        } = self;

        let is_working = session.is_working.cloned();
        control::form(
            {
                let session = session.clone();
                move |_: FormEvent| {
                    prevent_default();
                    session.submit();
                }
            },
            div()
                .look(form_look())
                .child(
                    CodeField::new(session.code, session.code_error)
                        .read_only(is_working)
                        .on_complete(move |_| session.submit()),
                )
                .child(
                    PreviewNote::new()
                        .text("The code in this preview is")
                        .secret(PREVIEW_CODE),
                )
                .child(
                    SubmitButton::new()
                        .label("Confirm")
                        .working_label(working_label)
                        .is_working(is_working),
                ),
        )
    }
}

pub struct VerifyStep {
    key: Key,
    session: Session,
}

roots!(VerifyStep);

#[allow(dead_code)]
impl VerifyStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for VerifyStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        Roots::new()
            .child(
                div()
                    .look(Look::new().text_color(theme().primary_ink).mx_auto())
                    .data("aria-hidden", true)
                    .child(MailIcon::new().look(Look::new().size_7())),
            )
            .child(
                StepTitle::new()
                    .look(head_look())
                    .title("Confirm your email")
                    .child("We sent six digits to ")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(session.email.read().trim().to_string()),
                    ),
            )
            .child(CodeForm::new(session).working_label("Confirming"))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(ResendButton::new(session))
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Lg)
                            .on_click(move |_| session.go_to(Step::SignUp))
                            .child(ArrowLeftIcon::new())
                            .child("Change the email"),
                    ),
            )
    }
}

pub struct TwoFactorStep {
    key: Key,
    session: Session,
}

roots!(TwoFactorStep);

#[allow(dead_code)]
impl TwoFactorStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for TwoFactorStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        Roots::new()
            .child(
                div()
                    .look(Look::new().text_color(theme().primary_ink).mx_auto())
                    .data("aria-hidden", true)
                    .child(SmartphoneIcon::new().look(Look::new().size_7())),
            )
            .child(
                StepTitle::new()
                    .look(head_look())
                    .title("One more check")
                    .child(
                        "Open your authenticator app and type the code it shows for Pebblewick.",
                    ),
            )
            .child(CodeForm::new(session).working_label("Checking"))
            .child(BackToSignIn::new(session))
    }
}

pub struct ForgotStep {
    key: Key,
    session: Session,
}

roots!(ForgotStep);

#[allow(dead_code)]
impl ForgotStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for ForgotStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        let is_working = session.is_working.cloned();
        Roots::new()
            .child(
                StepTitle::new()
                    .look(head_look())
                    .title("Reset your password")
                    .takes_focus(true)
                    .child("We email you a link that works once."),
            )
            .child(control::form(
                {
                    let session = session.clone();
                    move |_: FormEvent| {
                        prevent_default();
                        session.submit();
                    }
                },
                div()
                    .look(form_look())
                    .child(
                        TextField::new(session.email, session.email_error)
                            .label("Email")
                            .kind("email")
                            .autocomplete("username")
                            .placeholder("name@company.com")
                            .read_only(is_working),
                    )
                    .child(
                        SubmitButton::new()
                            .label("Send the link")
                            .working_label("Sending the link")
                            .is_working(is_working),
                    ),
            ))
            .child(BackToSignIn::new(session))
    }
}

pub struct ResetSentStep {
    key: Key,
    session: Session,
}

roots!(ResetSentStep);

#[allow(dead_code)]
impl ResetSentStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for ResetSentStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        Roots::new()
            .child(
                div()
                    .look(Look::new().mx_auto())
                    .child(StatusOrb::new().tone(StatusOrbTone::Info)),
            )
            .child(
                StepTitle::new()
                    .look(head_look())
                    .title("Check your email")
                    .takes_focus(true)
                    .child("If ")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(session.email.read().trim().to_string()),
                    )
                    .child(" has an account, the link is on its way."),
            )
            .child(
                PreviewNote::new()
                    .text("This preview sends nothing. Use the first button to follow the link."),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .size(ButtonSize::Lg)
                            .on_click({
                                let session = session.clone();
                                move |_| session.go_to(Step::NewPassword)
                            })
                            .child("Open the link"),
                    )
                    .child(ResendButton::new(session))
                    .child(BackToSignIn::new(session)),
            )
    }
}

pub struct NewPasswordStep {
    key: Key,
    session: Session,
}

roots!(NewPasswordStep);

#[allow(dead_code)]
impl NewPasswordStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for NewPasswordStep {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { session, .. } = self;

        let is_working = session.is_working.cloned();
        Roots::new()
            .child(
                StepTitle::new()
                    .look(head_look())
                    .title("Choose a new password")
                    .takes_focus(true)
                    .child("Your other devices are signed out once it is saved."),
            )
            .child(control::form(
                {
                    let session = session.clone();
                    move |_: FormEvent| {
                        prevent_default();
                        session.submit();
                    }
                },
                div()
                    .look(form_look())
                    .child(
                        PasswordField::new(session.password, session.password_error)
                            .label("New password")
                            .autocomplete("new-password")
                            .read_only(is_working),
                    )
                    .children(RuleList::new(session.password).roots(window, cx))
                    .child(
                        SubmitButton::new()
                            .label("Save password")
                            .working_label("Saving password")
                            .is_working(is_working),
                    ),
            ))
            .child(BackToSignIn::new(session))
    }
}

struct PromptError {
    key: Key,
    session: Session,
}

component!(PromptError);

impl PromptError {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderOnce for PromptError {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { session, .. } = self;

        let problem = session.prompt_error.cloned();
        if let Some(problem) = problem {
            div()
                .look(
                    Look::new()
                        .bg(theme().destructive.opacity(0.1))
                        .text_color(theme().destructive_ink)
                        .rounded(theme().radius_lg)
                        .px_3()
                        .py_2()
                        .text_size(px(13.0)),
                )
                .role(Role::Alert)
                .child(problem)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

pub struct StartStep {
    key: Key,
    session: Session,
}

roots!(StartStep);

#[allow(dead_code)]
impl StartStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for StartStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        let takes_focus = *session.has_moved.peek();
        Roots::new()
            .child(
                div()
                    .look(Look::new().mx_auto())
                    .data("aria-hidden", true)
                    .child(AuthMark::new().child(FingerprintIcon::new())),
            )
            .child(
                StepTitle::new()
                    .look(head_look())
                    .title("Welcome back")
                    .takes_focus(takes_focus)
                    .child("Your fingerprint, face or screen lock is enough."),
            )
            .child(PromptError::new(session))
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .size(ButtonSize::Lg)
                    .on_click({
                        let session = session.clone();
                        move |_| session.open_prompt()
                    })
                    .child(KeyIcon::new())
                    .child("Sign in with a passkey"),
            )
            .child(AuthDivider::new().label("other ways"))
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_2())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .on_click({
                                let session = session.clone();
                                move |_| session.go_to(Step::Home)
                            })
                            .child(BrandLogo::new().brand(BrandSlug::Google))
                            .child("Google"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .on_click({
                                let session = session.clone();
                                move |_| session.go_to(Step::SignIn)
                            })
                            .child("Password"),
                    ),
            )
            .child(
                SwitchLine::new()
                    .line("New here?")
                    .action("Create an account")
                    .on_action(move |_| session.go_to(Step::SignUp)),
            )
    }
}

pub struct AddPasskeyStep {
    key: Key,
    session: Session,
}

roots!(AddPasskeyStep);

#[allow(dead_code)]
impl AddPasskeyStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for AddPasskeyStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        Roots::new()
            .child(
                div()
                    .look(Look::new().mx_auto())
                    .data("aria-hidden", true)
                    .child(AuthMark::new().child(KeyIcon::new())),
            )
            .child(
                StepTitle::new()
                    .look(head_look())
                    .title("Skip the password next time")
                    .takes_focus(true)
                    .child(
                        "Save a passkey on this device and unlock Pebblewick the way you unlock your screen.",
                    ),
            )
            .child(PromptError::new(session))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .size(ButtonSize::Lg)
                            .on_click({
                                let session = session.clone();
                                move |_| session.open_prompt()
                            })
                            .child("Save a passkey"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Lg)
                            .on_click(move |_| session.go_to(Step::Home))
                            .child("Not now"),
                    ),
            )
    }
}
