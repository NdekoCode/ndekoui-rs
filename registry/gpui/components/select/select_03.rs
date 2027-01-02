use ndekoui_gpui::icons::ClockIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::{SelectNative, SelectOption};

pub struct Select03 {
    key: Key,
}

component!(Select03);
ndekoui_gpui::default_new!(Select03);

#[allow(dead_code)]
impl Select03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Shift"))
            .child(
                div()
                    .look(Look::new().group("group").relative())
                    .child(
                        SelectNative::new()
                            .look(Look::new().pl_8())
                            .id(id)
                            .child(
                                SelectOption::new()
                                    .value("morning")
                                    .child("6:00 AM to 2:00 PM"),
                            )
                            .child(
                                SelectOption::new()
                                    .value("afternoon")
                                    .child("2:00 PM to 10:00 PM"),
                            )
                            .child(
                                SelectOption::new()
                                    .value("night")
                                    .child("10:00 PM to 6:00 AM"),
                            ),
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
                                    .left_0()
                                    .flex()
                                    .items_center()
                                    .pl_2p5()
                                    .group_data("group", "has-disabled", |look| look.opacity(0.5)),
                            )
                            .child(ClockIcon::new().look(Look::new().size_4())),
                    ),
            )
    }
}
