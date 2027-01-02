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
        note: "3 projects",
        description: "For one person trying things out.",
    },
    Plan {
        value: "team",
        label: "Team",
        note: "Unlimited projects",
        description: "Shared boards, guests and roles for a whole team.",
    },
];

pub struct Radio04 {
    key: Key,
}

component!(Radio04);
ndekoui_gpui::default_new!(Radio04);

#[allow(dead_code)]
impl Radio04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        RadioGroup::new()
            .look(Look::new().gap_6())
            .default_value("starter")
            .aria_label("Plan")
            .children(PLANS.iter().map(|plan| {
                let item_id = format!("{id}-{}", plan.value);
                div()
                    .id(plan.value)
                    .look(Look::new().flex().items_start().gap_2())
                    .child(RadioGroupItem::new().value(plan.value).id(item_id.clone()))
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
