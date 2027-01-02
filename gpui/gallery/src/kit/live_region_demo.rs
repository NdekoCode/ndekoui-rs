use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

const ANNOUNCEMENTS: [&str; 3] = [
    "Approved: send the credit request",
    "The run finished in 9.4s",
    "Two requests wait for you",
];

fn next_index_of(current: Option<usize>) -> usize {
    let Some(current) = current else {
        return 0;
    };
    let next = current + 1;
    next % ANNOUNCEMENTS.len()
}

fn message_of(index: Option<usize>) -> String {
    let Some(index) = index else {
        return String::new();
    };
    ANNOUNCEMENTS[index].to_string()
}

pub struct LiveRegionDemo {
    key: Key,
}

component!(LiveRegionDemo);
ndekoui_gpui::default_new!(LiveRegionDemo);

#[allow(dead_code)]
impl LiveRegionDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LiveRegionDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let index = use_signal(window, cx, || None::<usize>);
        let current = index();
        let message = message_of(current);
        let has_message = current.is_some();
        let announce = move |_| {
            let next = next_index_of(index());
            index.set(Some(next));
        };

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_2()
                    .text_size(px(13.0)),
            )
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(announce)
                    .child("Announce a change"),
            )
            .when(has_message, |parent| {
                parent.child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .child(format!("Screen readers hear: {message}")),
                )
            })
            .child(LiveRegion::new().message(message.clone()))
    }
}
