use ndekoui_gpui::prelude::*;

use crate::components::core::marquee::Marquee;

const FIRST_ROW: [&str; 7] = [
    "Design tokens",
    "Keyboard first",
    "Dark mode",
    "Empty states",
    "Release notes",
    "Onboarding",
    "Command menu",
];

const SECOND_ROW: [&str; 7] = [
    "Accessibility",
    "Motion",
    "Data tables",
    "Date pickers",
    "Forms",
    "Notifications",
    "Charts",
];

fn topic_chip(label: &'static str) -> AnyElement {
    div()
        .id(label)
        .look(
            Look::new()
                .bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
                .flex()
                .h_7()
                .flex_shrink_0()
                .items_center()
                .rounded(theme().radius_md)
                .px_2p5()
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap(),
        )
        .child(label)
        .into_any_element()
}

pub struct MarqueeRows {
    key: Key,
}

component!(MarqueeRows);
ndekoui_gpui::default_new!(MarqueeRows);

#[allow(dead_code)]
impl MarqueeRows {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MarqueeRows {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().flex_col().gap_3().py_10())
            .child(
                Marquee::new()
                    .look(Look::new().py_1())
                    .gap(12.0)
                    .duration(36.0)
                    .content(move || FIRST_ROW.into_iter().map(topic_chip).collect()),
            )
            .child(
                Marquee::new()
                    .look(Look::new().py_1())
                    .gap(12.0)
                    .duration(42.0)
                    .reverse(true)
                    .content(move || SECOND_ROW.into_iter().map(topic_chip).collect()),
            )
    }
}
