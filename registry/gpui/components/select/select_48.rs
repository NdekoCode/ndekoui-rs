use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::{SelectNative, SelectOption};

pub struct Select48 {
    key: Key,
}

component!(Select48);
ndekoui_gpui::default_new!(Select48);

#[allow(dead_code)]
impl Select48 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select48 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Frameworks"))
            .child(
                SelectNative::new()
                    .id(id)
                    .multiple(true)
                    .child(
                        SelectOption::new()
                            .value("react")
                            .selected(true)
                            .child("React"),
                    )
                    .child(SelectOption::new().value("nextjs").child("Next.js"))
                    .child(
                        SelectOption::new()
                            .value("astro")
                            .selected(true)
                            .child("Astro"),
                    )
                    .child(SelectOption::new().value("gatsby").child("Gatsby"))
                    .child(SelectOption::new().value("vue").child("Vue"))
                    .child(SelectOption::new().value("angular").child("Angular")),
            )
    }
}
