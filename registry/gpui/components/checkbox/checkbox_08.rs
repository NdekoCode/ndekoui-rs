use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

#[derive(Clone)]
struct Framework {
    value: &'static str,
    label: &'static str,
}

const FRAMEWORKS: [Framework; 3] = [
    Framework {
        value: "react",
        label: "React",
    },
    Framework {
        value: "next",
        label: "Next.js",
    },
    Framework {
        value: "astro",
        label: "Astro",
    },
];

pub struct Checkbox08 {
    key: Key,
}

component!(Checkbox08);
ndekoui_gpui::default_new!(Checkbox08);

#[allow(dead_code)]
impl Checkbox08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().gap_6())
            .role(Role::Group)
            .aria_label("Frameworks")
            .children(FRAMEWORKS.iter().map(|framework| {
                let item_id = format!("{id}-{}", framework.value);
                div()
                    .id(framework.value)
                    .look(Look::new().flex().items_center().gap_2())
                    .child(Checkbox::new().id(item_id.clone()).value(framework.value))
                    .child(Label::new().r#for(item_id).child(framework.label))
                    .into_any_element()
            }))
    }
}
