use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::{SelectNative, SelectOption};

pub struct Select08 {
    key: Key,
}

component!(Select08);
ndekoui_gpui::default_new!(Select08);

#[allow(dead_code)]
impl Select08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(
                Look::new()
                    .group("group")
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .gap_2(),
            )
            .child(
                Label::new()
                    .look(Look::new().group_data("group", "has-disabled", |look| look.opacity(0.5)))
                    .r#for(id.clone())
                    .child("Framework"),
            )
            .child(
                SelectNative::new()
                    .id(id)
                    .disabled(true)
                    .child(SelectOption::new().value("react").child("React"))
                    .child(SelectOption::new().value("nextjs").child("Next.js"))
                    .child(SelectOption::new().value("astro").child("Astro"))
                    .child(SelectOption::new().value("gatsby").child("Gatsby")),
            )
    }
}
