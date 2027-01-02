use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

#[derive(Clone)]
struct Event {
    value: &'static str,
    label: &'static str,
}

const EVENTS: [Event; 3] = [
    Event {
        value: "comments",
        label: "Comments",
    },
    Event {
        value: "mentions",
        label: "Mentions",
    },
    Event {
        value: "status",
        label: "Status changes",
    },
];

pub struct Checkbox09 {
    key: Key,
}

component!(Checkbox09);
ndekoui_gpui::default_new!(Checkbox09);

#[allow(dead_code)]
impl Checkbox09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().grid().gap_3())
            .role(Role::Group)
            .aria_label("Notify me about")
            .children(EVENTS.iter().map(|event| {
                let item_id = format!("{id}-{}", event.value);
                div()
                    .id(event.value)
                    .look(Look::new().flex().items_center().gap_2())
                    .child(Checkbox::new().id(item_id.clone()).value(event.value))
                    .child(Label::new().r#for(item_id).child(event.label))
                    .into_any_element()
            }))
    }
}
