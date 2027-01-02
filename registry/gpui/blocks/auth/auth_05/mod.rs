pub mod data;
pub mod parts;
pub mod password_field;
pub mod preview;
pub mod rules;
pub mod session;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{ArrowLeftIcon, BriefcaseIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{AuthDivider, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use self::data::{PREVIEW_PASSWORD, PRODUCT_NAME};
use self::parts::{BrandLine, PreviewNote, StepTitle, TextField};
use self::password_field::PasswordField;
use self::preview::ProductPreview;
use self::session::{Session, Step, use_auth_session};

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Form => "form",
        Step::ResetSent => "reset-sent",
        Step::SignedIn => "signed-in",
    }
}

fn way_of(provider: Option<&'static str>) -> &'static str {
    provider.unwrap_or("your password")
}

struct FormStep {
    key: Key,
    session: Session,
}

roots!(FormStep);

impl FormStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for FormStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        let is_checking = session.is_checking.cloned();
        let is_remembered = session.is_remembered;
        let takes_focus = *session.has_moved.peek();
        Roots::new()
            .child(
                StepTitle::new()
                    .title("Welcome back")
                    .takes_focus(takes_focus)
                    .child("Sign in to see where your crews are today."),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_2())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .disabled(is_checking)
                            .on_click({
                                let session = session.clone();
                                move |_| session.open_provider("Google")
                            })
                            .child(BrandLogo::new().brand(BrandSlug::Google))
                            .child("Google"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .disabled(is_checking)
                            .on_click({
                                let session = session.clone();
                                move |_| session.open_provider("GitHub")
                            })
                            .child(BrandLogo::new().brand(BrandSlug::GitHub))
                            .child("GitHub"),
                    ),
            )
            .child(AuthDivider::new().label("or with your password"))
            .child(control::form(
                {
                    let session = session.clone();
                    move |_: FormEvent| {
                        prevent_default();
                        session.submit();
                    }
                },
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .child(
                        TextField::new(session.email, session.email_error)
                            .label("Email")
                            .kind("email")
                            .autocomplete("username")
                            .placeholder("name@company.com")
                            .read_only(is_checking),
                    )
                    .child(
                        PasswordField::new(session.password, session.password_error)
                            .read_only(is_checking)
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
                                    .on_click(move |_| session.send_reset())
                                    .child("Forgot password?")
                                    .into_any_element(),
                            ),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .flex()
                                    .w_fit()
                                    .cursor_pointer()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                Checkbox::new()
                                    .checked(is_remembered())
                                    .on_checked_change(move |next: bool| is_remembered.set(next)),
                            )
                            .child("Keep me signed in on this device"),
                    )
                    .child(
                        SubmitButton::new()
                            .label("Sign in")
                            .working_label("Signing in")
                            .is_working(is_checking),
                    ),
            ))
            .child(
                PreviewNote::new()
                    .text("This preview accepts any email with the password")
                    .secret(PREVIEW_PASSWORD),
            )
    }
}

struct ResetSentStep {
    key: Key,
    session: Session,
}

roots!(ResetSentStep);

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
            .child(StatusOrb::new().tone(StatusOrbTone::Info))
            .child(
                StepTitle::new()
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
                    .child(
                        " has an account, a link to choose a new password is on its way. It works for 30 minutes.",
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Lg)
                    .on_click(move |_| session.go_to(Step::Form))
                    .child(ArrowLeftIcon::new())
                    .child("Back to sign in"),
            )
    }
}

fn stay_line_of(is_remembered: bool) -> &'static str {
    if is_remembered {
        return "This device stays signed in for 30 days.";
    }
    "You will be signed out when you close the browser."
}

struct SignedInStep {
    key: Key,
    session: Session,
}

roots!(SignedInStep);

impl SignedInStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for SignedInStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        let way = way_of(session.provider.cloned());
        let stay_line = stay_line_of(session.is_remembered.cloned());
        Roots::new()
            .child(StatusOrb::new().tone(StatusOrbTone::Success))
            .child(
                StepTitle::new()
                    .title("You are signed in")
                    .takes_focus(true)
                    .child(format!("Signed in with {way}. {stay_line}")),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Lg)
                    .on_click(move |_| session.sign_out())
                    .child("Sign out"),
            )
    }
}

pub struct Auth05 {
    key: Key,
}

component!(Auth05);
ndekoui_gpui::default_new!(Auth05);

#[allow(dead_code)]
impl Auth05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Auth05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_auth_session(window, cx);
        let step = session.step.cloned();
        let shown_step = Drawing::new({
            let step = step.clone();
            move || match step {
                Step::Form => FormStep::new(session).into_any_element(),
                Step::ResetSent => ResetSentStep::new(session).into_any_element(),
                Step::SignedIn => SignedInStep::new(session).into_any_element(),
            }
        });
        html::tag()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .grid()
                    .min_h(vh(100.0))
                    .w_full()
                    .p_2()
                    .lg(|look| look.grid_columns(&[Track::Fr(1.0), Track::Fr(1.15)])),
            )
            .data("auth-page", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_10()
                            .px_4()
                            .py_4()
                            .sm(|look| look.px_8().py_6()),
                    )
                    .role(Role::Main)
                    .child(
                        BrandLine::new()
                            .name(PRODUCT_NAME)
                            .child(BriefcaseIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_1()
                                    .flex_col()
                                    .sm(|look| look.items_center().justify_center()),
                            )
                            .child(
                                div().look(Look::new().w_full().max_w_96()).child(
                                    AnimatedSize::new()
                                        .content_look(Look::new().relative())
                                        .child(
                                            StepSwap::new()
                                                .step_key(key_of(step))
                                                .content(move || shown_step.clone()),
                                        ),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("New here? The person who runs your account can invite you."),
                    ),
            )
            .child(ProductPreview::new())
    }
}
