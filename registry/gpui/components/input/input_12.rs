use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

pub struct Input12 {
    key: Key,
}

component!(Input12);
ndekoui_gpui::default_new!(Input12);

#[allow(dead_code)]
impl Input12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input12 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Domain"))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().peer("peer").pr_11())
                            .placeholder("acme"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .pointer_events_none()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .right_0()
                                    .flex()
                                    .items_center()
                                    .pr_2p5()
                                    .text_size(px(13.0))
                                    .select_none()
                                    .peer_data("peer", "disabled", |look| look.opacity(0.5)),
                            )
                            .child(".com"),
                    ),
            )
    }
}
