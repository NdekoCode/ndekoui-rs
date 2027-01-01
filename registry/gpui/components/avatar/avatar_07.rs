use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

pub struct Avatar07 {
    key: Key,
}

component!(Avatar07);
ndekoui_gpui::default_new!(Avatar07);

#[allow(dead_code)]
impl Avatar07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Avatar07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().relative().flex())
            .child(
                Avatar::new()
                    .look(Look::new().rounded(theme().radius_md))
                    .seed("Kelly King")
                    .role(Role::Image)
                    .aria_label("Kelly King"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .border_color(theme().card)
                            .bg(theme().success)
                            .absolute()
                            .right_neg_1()
                            .top_neg_1()
                            .size_3()
                            .rounded_full()
                            .border_2(),
                    )
                    .child(div().look(Look::new().sr_only()).child("Online")),
            )
    }
}
