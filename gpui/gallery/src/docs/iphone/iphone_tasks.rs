pub mod task_screen;

use ndekoui_gpui::prelude::*;

use crate::components::core::iphone::Iphone;

use self::task_screen::TaskScreen;

pub struct IphoneTasks {
    key: Key,
}

component!(IphoneTasks);
ndekoui_gpui::default_new!(IphoneTasks);

#[allow(dead_code)]
impl IphoneTasks {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for IphoneTasks {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().justify_center().px_4().py_10())
            .child(
                Iphone::new()
                    .look(Look::new().w(px(300.0)))
                    .label("Today’s tasks on a phone")
                    .child(TaskScreen::new()),
            )
    }
}
