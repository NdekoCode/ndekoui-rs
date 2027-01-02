use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

#[derive(Clone)]
struct Status {
    value: &'static str,
    name: &'static str,
    dot_look_name: fn() -> Look,
}

impl PartialEq for Status {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

const STATUSES: &[Status] = &[
    Status {
        value: "completed",
        name: "Completed",
        dot_look_name: || Look::new().bg(theme().success),
    },
    Status {
        value: "in-progress",
        name: "In progress",
        dot_look_name: || Look::new().bg(theme().info),
    },
    Status {
        value: "pending",
        name: "Pending",
        dot_look_name: || Look::new().bg(theme().warning),
    },
    Status {
        value: "cancelled",
        name: "Cancelled",
        dot_look_name: || Look::new().bg(theme().muted_foreground),
    },
    Status {
        value: "failed",
        name: "Failed",
        dot_look_name: || Look::new().bg(theme().destructive),
    },
];

fn draw_status_label(value: String) -> AnyElement {
    let found = STATUSES.iter().find(|status| status.value == value);
    let Some(status) = found else {
        return value.into_any_element();
    };
    StatusName::new(status).into_any_element()
}

struct StatusName {
    key: Key,
    status: &'static Status,
}

component!(StatusName);

impl StatusName {
    #[track_caller]
    pub fn new(status: &'static Status) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusName {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let look = cn([
            Look::new().size_2().flex_shrink_0().rounded_full(),
            (status.dot_look_name)(),
        ]);
        div()
            .look(Look::new().flex().min_w_0().items_center().gap_2())
            .child(div().look(look).data("aria-hidden", true))
            .child(div().look(Look::new().truncate()).child(status.name))
    }
}

pub struct Select32 {
    key: Key,
}

component!(Select32);
ndekoui_gpui::default_new!(Select32);

#[allow(dead_code)]
impl Select32 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select32 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Status"))
            .child(
                Select::new()
                    .label_view(Callback::new(draw_status_label))
                    .default_value("completed")
                    .child(
                        SelectTrigger::new().child(SelectValue::new().placeholder("Pick a status")),
                    )
                    .child(SelectContent::new().children(STATUSES.iter().map(|status| {
                        SelectItem::new()
                            .key(status.value)
                            .value(status.value)
                            .label(status.name)
                            .child(StatusName::new(status))
                    }))),
            )
    }
}
