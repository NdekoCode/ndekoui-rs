use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

#[derive(Clone)]
struct Plan {
    value: &'static str,
    label: &'static str,
    description: &'static str,
}

const PLANS: [Plan; 3] = [
    Plan {
        value: "starter",
        label: "Starter",
        description: "For one person trying things out",
    },
    Plan {
        value: "pro",
        label: "Pro",
        description: "For freelancers and small studios",
    },
    Plan {
        value: "team",
        label: "Team",
        description: "For teams that share projects",
    },
];

fn plan_item_label(row: &Plan) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn plans_item_labels() -> Vec<ItemLabel> {
    PLANS.iter().map(plan_item_label).collect()
}

pub struct Select36 {
    key: Key,
}

component!(Select36);
ndekoui_gpui::default_new!(Select36);

#[allow(dead_code)]
impl Select36 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select36 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = plans_item_labels();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Plan"))
            .child(
                Select::new()
                    .items(items)
                    .default_value("pro")
                    .child(
                        SelectTrigger::new().child(SelectValue::new().placeholder("Pick a plan")),
                    )
                    .child(SelectContent::new().children(PLANS.iter().map(|plan| {
                        SelectItem::new()
                            .key(plan.value)
                            .look(Look::new().h_auto().py_1p5())
                            .value(plan.value)
                            .label(plan.label)
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                    .child(div().look(Look::new().truncate()).child(plan.label))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(plan.description),
                                    ),
                            )
                    }))),
            )
    }
}
