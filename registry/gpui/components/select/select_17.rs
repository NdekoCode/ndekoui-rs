use ndekoui_gpui::icons::ClockIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

#[derive(Clone)]
struct Shift {
    value: &'static str,
    label: &'static str,
}

const SHIFTS: [Shift; 3] = [
    Shift {
        value: "morning",
        label: "6:00 AM to 2:00 PM",
    },
    Shift {
        value: "afternoon",
        label: "2:00 PM to 10:00 PM",
    },
    Shift {
        value: "night",
        label: "10:00 PM to 6:00 AM",
    },
];

fn shift_item_label(row: &Shift) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn shifts_item_labels() -> Vec<ItemLabel> {
    SHIFTS.iter().map(shift_item_label).collect()
}

pub struct Select17 {
    key: Key,
}

component!(Select17);
ndekoui_gpui::default_new!(Select17);

#[allow(dead_code)]
impl Select17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select17 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = shifts_item_labels();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Shift"))
            .child(
                Select::new()
                    .items(items)
                    .default_value("morning")
                    .child(
                        SelectTrigger::new()
                            .child(
                                ClockIcon::new()
                                    .look(Look::new().text_color(theme().muted_foreground)),
                            )
                            .child(SelectValue::new().placeholder("Pick a shift")),
                    )
                    .child(SelectContent::new().children(SHIFTS.iter().map(|shift| {
                        SelectItem::new()
                            .key(shift.value)
                            .value(shift.value)
                            .child(shift.label)
                    }))),
            )
    }
}
