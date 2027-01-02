use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone)]
struct BillingOption {
    value: &'static str,
    label: &'static str,
}

const BILLING_OPTIONS: [BillingOption; 3] = [
    BillingOption {
        value: "monthly",
        label: "Monthly",
    },
    BillingOption {
        value: "quarterly",
        label: "Quarterly",
    },
    BillingOption {
        value: "yearly",
        label: "Yearly",
    },
];

pub struct Radio03 {
    key: Key,
}

component!(Radio03);
ndekoui_gpui::default_new!(Radio03);

#[allow(dead_code)]
impl Radio03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        RadioGroup::new()
            .look(Look::new().group("group"))
            .default_value("quarterly")
            .disabled(true)
            .aria_label("Billing cycle")
            .children(BILLING_OPTIONS.iter().map(|option| {
                let item_id = format!("{id}-{}", option.value);
                div()
                    .id(option.value)
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        RadioGroupItem::new()
                            .value(option.value)
                            .id(item_id.clone()),
                    )
                    .child(Label::new().r#for(item_id).child(option.label))
                    .into_any_element()
            }))
    }
}
