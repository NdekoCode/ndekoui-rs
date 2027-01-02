pub mod choice_select;
pub mod choices;
pub mod data;
pub mod ending_steps;
pub mod invite_step;
pub mod parts;
pub mod plan_step;
pub mod rail;
pub mod rules;
pub mod session;
pub mod steps;

use gpui::Role;
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::Layers2Icon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::StepSwap;

use self::data::{PRODUCT_NAME, Step};
use self::ending_steps::{DoneStep, PreparingStep};
use self::invite_step::InviteStep;
use self::parts::BrandLine;
use self::plan_step::PlanStep;
use self::rail::StageRail;
use self::session::use_onboarding;
use self::steps::{ChoiceStep, CodeStep, DetailsStep, OrganisationStep};

pub struct AuthFlow03 {
    key: Key,
}

component!(AuthFlow03);
ndekoui_gpui::default_new!(AuthFlow03);

#[allow(dead_code)]
impl AuthFlow03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthFlow03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_onboarding(window, cx);
        let step = session.step.cloned();
        let shown_step = Drawing::new({
            let session = session.clone();
            let step = step.clone();
            move || match step {
                Step::Choice => ChoiceStep::new(session).into_any_element(),
                Step::Details => DetailsStep::new(session).into_any_element(),
                Step::Invite => InviteStep::new(session).into_any_element(),
                Step::Plan => PlanStep::new(session).into_any_element(),
                Step::Code => CodeStep::new(session).into_any_element(),
                Step::Organisation => OrganisationStep::new(session).into_any_element(),
                Step::Preparing => PreparingStep::new(session).into_any_element(),
                Step::Done => DoneStep::new(session).into_any_element(),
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
                    .content_start()
                    .lg(|look| {
                        look.grid_columns(&[Track::Rem(17.0), Track::Fr(1.0)])
                            .content_stretch()
                    }),
            )
            .data("auth-page", true)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().sidebar)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_6()
                            .px_4()
                            .py_4()
                            .lg(|look| {
                                look.flex_col()
                                    .items_start()
                                    .justify_start()
                                    .gap_12()
                                    .px_6()
                                    .py_6()
                            }),
                    )
                    .child(
                        BrandLine::new()
                            .name(PRODUCT_NAME)
                            .child(Layers2Icon::new().look(Look::new().size_4())),
                    )
                    .children(StageRail::new(step, session.way.cloned()).roots(window, cx)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_col()
                            .items_center()
                            .px_4()
                            .py_10()
                            .sm(|look| look.px_8())
                            .lg(|look| look.justify_center()),
                    )
                    .role(Role::Main)
                    .child(
                        div().look(Look::new().w_full().max_w(rems(32.0))).child(
                            AnimatedSize::new()
                                .content_look(Look::new().relative())
                                .child(
                                    StepSwap::new()
                                        .step_key(step.key())
                                        .content(move || shown_step.clone()),
                                ),
                        ),
                    ),
            )
    }
}
