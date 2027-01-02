use ndekoui_gpui::prelude::*;

use crate::components::ui::spinner::Spinner;

pub struct SpinnerDemo {
    key: Key,
}

component!(SpinnerDemo);
ndekoui_gpui::default_new!(SpinnerDemo);

#[allow(dead_code)]
impl SpinnerDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SpinnerDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().items_center().gap_4())
            .child(Spinner::new())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(px(13.0)),
                    )
                    .child(Spinner::new().label("Loading comments"))
                    .child(div().look(Look::new()).child("Loading comments")),
            )
    }
}
