use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

pub struct LabelDemo {
    key: Key,
}

component!(LabelDemo);
ndekoui_gpui::default_new!(LabelDemo);

#[allow(dead_code)]
impl LabelDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LabelDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_5())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        Label::new()
                            .r#for("kit-label-project")
                            .child("Project name"),
                    )
                    .child(
                        Input::new()
                            .id("kit-label-project")
                            .placeholder("Website redesign"),
                    ),
            )
            .child(
                Label::new()
                    .child(Checkbox::new().default_checked(true))
                    .child("Notify the team"),
            )
    }
}
