pub mod aside;
pub mod code_field;
pub mod data;
pub mod home;
pub mod parts;
pub mod password_field;
pub mod rules;
pub mod session;
pub mod steps;

use gpui::Role;
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArchiveIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::StepSwap;

use self::aside::FlowAside;
use self::data::{PRODUCT_NAME, Step};
use self::home::HomeScreen;
use self::parts::BrandLine;
use self::session::use_auth_session;
use self::steps::{
    ForgotStep, NewPasswordStep, ResetSentStep, SignInStep, SignUpStep, TwoFactorStep, VerifyStep,
};

pub struct AuthFlow01 {
    key: Key,
}

component!(AuthFlow01);
ndekoui_gpui::default_new!(AuthFlow01);

#[allow(dead_code)]
impl AuthFlow01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthFlow01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_auth_session(window, cx);
        let step = session.step.cloned();
        if step == Step::Home {
            return HomeScreen::new(session).into_any_element();
        }
        let shown_step = Drawing::new({
            let step = step.clone();
            move || match step {
                Step::SignIn | Step::Home => SignInStep::new(session).into_any_element(),
                Step::SignUp => SignUpStep::new(session).into_any_element(),
                Step::Verify => VerifyStep::new(session).into_any_element(),
                Step::TwoFactor => TwoFactorStep::new(session).into_any_element(),
                Step::Forgot => ForgotStep::new(session).into_any_element(),
                Step::ResetSent => ResetSentStep::new(session).into_any_element(),
                Step::NewPassword => NewPasswordStep::new(session).into_any_element(),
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
                    .lg(|look| look.grid_cols(2)),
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
                            .child(ArchiveIcon::new().look(Look::new().size_4())),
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
                                                .step_key(step.key())
                                                .content(move || shown_step.clone()),
                                        ),
                                ),
                            ),
                    ),
            )
            .child(FlowAside::new(step))
            .into_any_element()
    }
}
