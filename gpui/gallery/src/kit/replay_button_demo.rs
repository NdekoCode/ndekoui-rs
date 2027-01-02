use ndekoui_gpui::prelude::*;

use crate::components::ui::replay_button::ReplayButton;

pub struct ReplayButtonDemo {
    key: Key,
}

component!(ReplayButtonDemo);
ndekoui_gpui::default_new!(ReplayButtonDemo);

#[allow(dead_code)]
impl ReplayButtonDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ReplayButtonDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let round = use_signal(window, cx, || 1_u32);
        let replay = move |()| *round.write() += 1;

        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground).tabular())
                    .child(format!("Round {round}")),
            )
            .child(ReplayButton::new().is_shown(true).on_replay(replay))
    }
}
