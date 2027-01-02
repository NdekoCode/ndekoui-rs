use gpui::Role;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

#[derive(Clone)]
struct Plan {
    id: &'static str,
    name: &'static str,
    price: &'static str,
    features: [&'static str; 3],
}

static PLANS: [Plan; 2] = [
    Plan {
        id: "team",
        name: "Team",
        price: "$12",
        features: ["Up to 25 seats", "Shared dashboards", "Email support"],
    },
    Plan {
        id: "business",
        name: "Business",
        price: "$29",
        features: ["Unlimited seats", "Single sign-on", "Priority support"],
    },
];

const NAV_LINKS: [&str; 3] = ["Product", "Pricing", "Docs"];

fn team_button_of(edit_count: usize) -> &'static str {
    if edit_count >= 2 {
        return "Start free trial";
    }
    "Start trial"
}

fn button_label_of(plan: &Plan, edit_count: usize) -> &'static str {
    if plan.id == "team" {
        return team_button_of(edit_count);
    }
    "Talk to us"
}

fn is_most_chosen(plan: &Plan, edit_count: usize) -> bool {
    let is_team = plan.id == "team";
    let has_edit = edit_count >= 1;
    is_team && has_edit
}

fn button_variant_of(is_featured: bool) -> ButtonVariant {
    if is_featured {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn badge_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.scale(0.95).opacity(0.0))
}

struct PlanCard {
    key: Key,
    plan_index: usize,
    edit_count: usize,
}

component!(PlanCard);

impl PlanCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            plan_index: 0,
            edit_count: 0,
        }
    }

    pub fn plan_index(mut self, plan_index: usize) -> Self {
        self.plan_index = plan_index;
        self
    }

    pub fn edit_count(mut self, edit_count: usize) -> Self {
        self.edit_count = edit_count;
        self
    }
}

impl RenderOnce for PlanCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            plan_index,
            edit_count,
            ..
        } = self;

        let plan = &PLANS[plan_index];
        let label = button_label_of(plan, edit_count);
        let shows_badge = is_most_chosen(plan, edit_count);
        let variant = button_variant_of(shows_badge);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(plan.name),
                    )
                    .when(shows_badge, |parent| {
                        parent.child(Chip::new().look(badge_look()).child("Most chosen"))
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(plan.price),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("per seat, per month"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_col()
                            .gap_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .role(Role::List)
                    .children(plan.features.into_iter().map(|feature| {
                        div()
                            .id(feature)
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                CheckIcon::new().look(
                                    Look::new()
                                        .text_color(theme().success_foreground)
                                        .size_3()
                                        .flex_shrink_0(),
                                ),
                            )
                            .child(feature)
                    })),
            )
            .child(
                Button::new()
                    .look(Look::new().mt_1().self_start())
                    .r#type("button")
                    .size(ButtonSize::Sm)
                    .variant(variant)
                    .child(Swap::new().swap_key(label).content(move || label)),
            )
    }
}

pub struct PricingPage {
    key: Key,
    edit_count: usize,
}

component!(PricingPage);
ndekoui_gpui::default_new!(PricingPage);

#[allow(dead_code)]
impl PricingPage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            edit_count: 0,
        }
    }

    pub fn edit_count(mut self, edit_count: usize) -> Self {
        self.edit_count = edit_count;
        self
    }
}

impl RenderOnce for PricingPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { edit_count, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .flex()
                    .h_full()
                    .flex_col()
                    .gap_4()
                    .p_3(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .role(Role::Navigation)
                    .child(
                        CompanyMark::new()
                            .seed("Larkfield")
                            .size(CompanyMarkSize::Sm),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Larkfield"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_2()
                                    .hidden()
                                    .items_center()
                                    .gap_3()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .at_container(px(448.0), |look| look.flex()),
                            )
                            .children(NAV_LINKS.into_iter().map(|link| div().id(link).child(link))),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_auto()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Sign in"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(15.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance()
                                    .at_container(px(512.0), |look| {
                                        look.text_lg().line_height(rems(1.75))
                                    }),
                            )
                            .child("Simple pricing for small teams"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Change plans any time. Illustrative prices."),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(1)
                            .gap_2()
                            .at_container(px(512.0), |look| look.grid_cols(2)),
                    )
                    .role(Role::List)
                    .children(PLANS.iter().enumerate().map(|(plan_index, plan)| {
                        PlanCard::new()
                            .key(plan.id)
                            .plan_index(plan_index)
                            .edit_count(edit_count)
                    })),
            )
    }
}
