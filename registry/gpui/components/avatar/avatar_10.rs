use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::Badge;

pub struct Avatar10 {
    key: Key,
}

component!(Avatar10);
ndekoui_gpui::default_new!(Avatar10);

#[allow(dead_code)]
impl Avatar10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Avatar10 {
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
                Badge::new()
                    .look(
                        Look::new()
                            .bg(theme().primary)
                            .text_color(theme().primary_foreground)
                            .ring(px(2.0), theme().card)
                            .absolute()
                            .left_full()
                            .top_neg_2()
                            .ml_neg_3()
                            .min_w_5()
                            .px_1()
                            .tabular(),
                    )
                    .child("6")
                    .child(div().look(Look::new().sr_only()).child(" unread messages")),
            )
    }
}
