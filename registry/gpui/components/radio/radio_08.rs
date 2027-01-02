use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone)]
struct Plan {
    value: &'static str,
    label: &'static str,
    note: &'static str,
    description: &'static str,
}

const PLANS: [Plan; 2] = [
    Plan {
        value: "starter",
        label: "Starter",
        note: "Free",
        description: "Three projects and help from the community.",
    },
    Plan {
        value: "pro",
        label: "Pro",
        note: "$12 per seat",
        description: "Unlimited projects and priority support.",
    },
];

fn choice_card_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .w_full()
        .items_start()
        .gap_2()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_data("checked", |look| {
            look.shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
                BoxShadow::new(px(0.0), px(6.0), theme().primary.opacity(0.35))
                    .blur_radius(px(16.0))
                    .spread_radius(px(-8.0)),
            ])
            .ring_color(theme().primary.opacity(0.45))
        })
}

pub struct Radio08 {
    key: Key,
}

component!(Radio08);
ndekoui_gpui::default_new!(Radio08);

#[allow(dead_code)]
impl Radio08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        RadioGroup::new()
            .look(Look::new().w_full().gap_2())
            .default_value("starter")
            .aria_label("Plan")
            .children(PLANS.iter().map(|plan| {
                let item_id = format!("{id}-{}", plan.value);
                div()
                    .id(plan.value)
                    .look(choice_card_look())
                    .child(
                        RadioGroupItem::new()
                            .look(Look::new().order(1).after(|look| look.absolute().inset_0()))
                            .value(plan.value)
                            .id(item_id.clone()),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().flex_grow_1().gap_1p5())
                            .child(
                                Label::new().r#for(item_id).child(plan.label).child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(relative(1.0))
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child(format!("({})", plan.note)),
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
                                    .child(plan.description),
                            ),
                    )
                    .into_any_element()
            }))
    }
}
