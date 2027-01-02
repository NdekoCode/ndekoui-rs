use ndekoui_gpui::icons::ArrowUpRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

fn travel_look() -> Look {
    Look::new().transition(Moves::MOVE, 150, Curve::OutStrong)
}

fn leaving_arrow_look() -> Look {
    Look::new()
        .transition_duration(250)
        .group_hover("button", |look| {
            look.translate(rems(1.25), rems(-1.25))
                .transition_duration(200)
        })
}

fn arriving_arrow_look() -> Look {
    Look::new()
        .absolute()
        .translate(rems(-1.25), rems(1.25))
        .transition_duration(200)
        .group_hover("button", |look| {
            look.translate(px(0.0), px(0.0)).transition_duration(250)
        })
}

pub struct Button56 {
    key: Key,
}

component!(Button56);
ndekoui_gpui::default_new!(Button56);

#[allow(dead_code)]
impl Button56 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button56 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let icon_look = cn([travel_look(), leaving_arrow_look()]);
        let icon_look_2 = cn([travel_look(), arriving_arrow_look()]);
        Button::new()
            .look(Look::new().pr_1())
            .child("Read the guide")
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().primary_foreground.opacity(0.15))
                            .relative()
                            .flex()
                            .size_6()
                            .items_center()
                            .justify_center()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true)
                    .child(ArrowUpRightIcon::new().look(icon_look))
                    .child(ArrowUpRightIcon::new().look(icon_look_2)),
            )
    }
}
