use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::{SelectNative, SelectOption, SelectOptionGroup};

pub struct Select11 {
    key: Key,
}

component!(Select11);
ndekoui_gpui::default_new!(Select11);

#[allow(dead_code)]
impl Select11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Technology"))
            .child(
                SelectNative::new()
                    .id(id)
                    .child(
                        SelectOptionGroup::new()
                            .label("Frontend")
                            .child(SelectOption::new().value("react").child("React"))
                            .child(SelectOption::new().value("vue").child("Vue"))
                            .child(SelectOption::new().value("angular").child("Angular")),
                    )
                    .child(
                        SelectOptionGroup::new()
                            .label("Backend")
                            .child(SelectOption::new().value("nodejs").child("Node.js"))
                            .child(SelectOption::new().value("python").child("Python"))
                            .child(SelectOption::new().value("java").child("Java")),
                    ),
            )
    }
}
