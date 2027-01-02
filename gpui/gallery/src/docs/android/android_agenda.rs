pub mod agenda_screen;

use ndekoui_gpui::prelude::*;

use crate::components::core::android::Android;

use self::agenda_screen::AgendaScreen;

pub struct AndroidAgenda {
    key: Key,
}

component!(AndroidAgenda);
ndekoui_gpui::default_new!(AndroidAgenda);

#[allow(dead_code)]
impl AndroidAgenda {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AndroidAgenda {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().justify_center().px_4().py_10())
            .child(
                Android::new()
                    .look(Look::new().w(px(300.0)))
                    .label("This week’s agenda on a phone")
                    .child(AgendaScreen::new()),
            )
    }
}
