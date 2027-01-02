use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::in_dark;

use crate::components::core::android::{Android, AndroidFinish};

use super::android_agenda::agenda_screen::AgendaScreen;

pub struct AndroidDark {
    key: Key,
}

component!(AndroidDark);
ndekoui_gpui::default_new!(AndroidDark);

#[allow(dead_code)]
impl AndroidDark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AndroidDark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().justify_center().px_4().py_10())
            .child(in_dark(
                Android::new()
                    .look(Look::new().w(px(300.0)))
                    .finish(AndroidFinish::White)
                    .label("This week’s agenda on a phone in dark mode")
                    .child(AgendaScreen::new()),
            ))
    }
}
