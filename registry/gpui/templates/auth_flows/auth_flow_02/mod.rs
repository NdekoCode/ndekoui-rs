pub mod code_field;
pub mod data;
pub mod device_prompt;
pub mod home;
pub mod parts;
pub mod password_field;
pub mod rules;
pub mod session;
pub mod steps;

use gpui::Role;
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::HexagonIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::auth_card::{AuthCard, StepSwap, SwapLabel};

use self::data::{PRODUCT_NAME, Step};
use self::device_prompt::DevicePrompt;
use self::home::HomeStep;
use self::parts::BrandLine;
use self::session::use_auth_session;
use self::steps::{
    AddPasskeyStep, ForgotStep, NewPasswordStep, ResetSentStep, SignInStep, SignUpStep, StartStep,
    TwoFactorStep, VerifyStep,
};

pub struct AuthFlow02 {
    key: Key,
}

component!(AuthFlow02);
ndekoui_gpui::default_new!(AuthFlow02);

#[allow(dead_code)]
impl AuthFlow02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthFlow02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_auth_session(window, cx);
        let step = session.step.cloned();
        let shown_step = Drawing::new({
            let session = session.clone();
            let step = step.clone();
            move || match step {
                Step::Start => StartStep::new(session).into_any_element(),
                Step::SignIn => SignInStep::new(session).into_any_element(),
                Step::SignUp => SignUpStep::new(session).into_any_element(),
                Step::Verify => VerifyStep::new(session).into_any_element(),
                Step::TwoFactor => TwoFactorStep::new(session).into_any_element(),
                Step::Forgot => ForgotStep::new(session).into_any_element(),
                Step::ResetSent => ResetSentStep::new(session).into_any_element(),
                Step::NewPassword => NewPasswordStep::new(session).into_any_element(),
                Step::AddPasskey => AddPasskeyStep::new(session).into_any_element(),
                Step::Home => HomeStep::new(session).into_any_element(),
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
                    .items_center()
                    .gap_8()
                    .px_4()
                    .py_8(),
            )
            .data("auth-page", true)
            .child(
                BrandLine::new()
                    .name(PRODUCT_NAME)
                    .child(HexagonIcon::new().look(Look::new().size_4())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .w_full()
                            .flex_1()
                            .flex_col()
                            .items_center()
                            .justify_center(),
                    )
                    .role(Role::Main)
                    .child(
                        AuthCard::new()
                            .footer(SwapLabel::new().text(step.footer()).into_any_element())
                            .child(
                                StepSwap::new()
                                    .step_key(step.key())
                                    .content(move || shown_step.clone()),
                            ),
                    ),
            )
            .child(DevicePrompt::new(session))
    }
}
