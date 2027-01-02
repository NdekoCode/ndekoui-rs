use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

pub struct Banner01 {
    key: Key,
}

component!(Banner01);
ndekoui_gpui::default_new!(Banner01);

#[allow(dead_code)]
impl Banner01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Banner01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .surface_raised()
                    .container()
                    .w_full()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_3(),
            )
            .role(Role::Region)
            .aria_label("Cookie consent")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .justify_between()
                            .gap_3()
                            .at_container(
                                px(576.0),
                                |look| look.flex_row().items_center(),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)))
                            .child(
                                "We use cookies to improve your experience, measure site usage and show content that fits you.",
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_2())
                            .child(Button::new().size(ButtonSize::Sm).child("Accept"))
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .child("Decline"),
                            ),
                    ),
            )
    }
}
