use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_container::{ChatContainerContent, ChatContainerRoot};
use crate::components::ui::chat_scroll_button::ScrollButton;

const HISTORY: [&str; 10] = [
    "Kickoff notes are in Docs",
    "Pricing copy is ready for review",
    "Can someone check the hero on mobile?",
    "Looks fine on my phone",
    "The changelog layout is merged",
    "Docs search ships tomorrow",
    "Design review moved to Thursday",
    "I added the beta workspaces to the list",
    "Launch plan is attached to the project",
    "Last call for feedback on the pricing page",
];

fn line_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .w_fit()
        .max_w(relative(0.85))
        .rounded(theme().radius_xl)
        .px_3()
        .py_1p5()
        .text_size(px(13.0))
        .dark(|look| look.bg(theme().foreground.opacity(0.07)))
}

pub struct ScrollButtonDemo {
    key: Key,
}

component!(ScrollButtonDemo);
ndekoui_gpui::default_new!(ScrollButtonDemo);

#[allow(dead_code)]
impl ScrollButtonDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScrollButtonDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ChatContainerRoot::new()
            .look(
                Look::new()
                    .ring(theme().hairline, theme().border)
                    .h_56()
                    .w_full()
                    .max_w_80()
                    .rounded(theme().radius_lg),
            )
            .child(
                ChatContainerContent::new()
                    .look(Look::new().gap_2().p_3())
                    .children(
                        HISTORY
                            .into_iter()
                            .map(|line| div().id(line).look(line_look()).child(line)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_3()
                            .flex()
                            .justify_center(),
                    )
                    .child(ScrollButton::new().wrapper_look(Look::new())),
            )
    }
}
