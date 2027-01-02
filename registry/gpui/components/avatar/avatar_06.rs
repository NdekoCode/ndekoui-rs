use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

pub struct Avatar06 {
    key: Key,
}

component!(Avatar06);
ndekoui_gpui::default_new!(Avatar06);

#[allow(dead_code)]
impl Avatar06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Avatar06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().relative().flex())
            .child(
                Avatar::new()
                    .seed("Kelly King")
                    .role(Role::Image)
                    .aria_label("Kelly King"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .border_color(theme().card)
                            .bg(theme().muted_foreground)
                            .absolute()
                            .right_neg_0p5()
                            .bottom_neg_0p5()
                            .size_3()
                            .rounded_full()
                            .border_2(),
                    )
                    .child(div().look(Look::new().sr_only()).child("Offline")),
            )
    }
}
