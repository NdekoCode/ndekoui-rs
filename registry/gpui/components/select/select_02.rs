use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::{SelectNative, SelectOption};

pub struct Select02 {
    key: Key,
}

component!(Select02);
ndekoui_gpui::default_new!(Select02);

#[allow(dead_code)]
impl Select02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Team size"))
            .child(
                SelectNative::new()
                    .id(id)
                    .child(
                        SelectOption::new()
                            .value("")
                            .disabled(true)
                            .selected(true)
                            .child("Pick a team size"),
                    )
                    .child(SelectOption::new().value("small").child("1 to 5 people"))
                    .child(SelectOption::new().value("medium").child("6 to 10 people"))
                    .child(
                        SelectOption::new()
                            .value("large")
                            .child("More than 10 people"),
                    ),
            )
    }
}
