use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::Badge;
use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone)]
struct Plan {
    value: &'static str,
    label: &'static str,
    price: &'static str,
    is_popular: Option<bool>,
}

const PLANS: &[Plan] = &[
    Plan {
        value: "hobby",
        label: "Hobby",
        price: "$9/mo",
        is_popular: None,
    },
    Plan {
        value: "plus",
        label: "Plus",
        price: "$29/mo",
        is_popular: Some(true),
    },
    Plan {
        value: "team",
        label: "Team",
        price: "$49/mo",
        is_popular: None,
    },
    Plan {
        value: "enterprise",
        label: "Enterprise",
        price: "Custom",
        is_popular: None,
    },
];

fn plan_list_look() -> Look {
    Look::new()
        .gap_0()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
        .children_look(|look| {
            look.not_last(|look| look.border_b(theme().hairline).border_color(theme().border))
        })
}

fn plan_row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .px_4()
        .py_3p5()
        .ring(theme().hairline, transparent_black())
        .transition(Moves::SHADOW, 150, Curve::Default)
        .first(|look| look.rounded_t(theme().radius_xl))
        .last(|look| look.rounded_b(theme().radius_xl))
        .has_data("checked", |look| {
            look.z(10)
                .border_color(transparent_black())
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(6.0), theme().primary.opacity(0.35))
                        .blur_radius(px(16.0))
                        .spread_radius(px(-8.0)),
                ])
                .ring_color(theme().primary.opacity(0.45))
        })
}

pub struct Radio15 {
    key: Key,
}

component!(Radio15);
ndekoui_gpui::default_new!(Radio15);

#[allow(dead_code)]
impl Radio15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_size(px(13.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Choose a plan"),
            )
            .child(
                RadioGroup::new()
                    .look(plan_list_look())
                    .default_value("plus")
                    .children(PLANS.iter().map(|plan| {
                        let item_id = format!("{id}-{}", plan.value);
                        div()
                            .id(plan.value)
                            .look(plan_row_look())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        RadioGroupItem::new()
                                            .look(
                                                Look::new().after(|look| look.absolute().inset_0()),
                                            )
                                            .value(plan.value)
                                            .id(item_id.clone()),
                                    )
                                    .child(
                                        Label::new()
                                            .r#for(item_id)
                                            .child(plan.label)
                                            .when(plan.is_popular == Some(true), |parent| {
                                                parent.child(Badge::new().child("Popular"))
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(plan.price),
                            )
                            .into_any_element()
                    })),
            )
    }
}
