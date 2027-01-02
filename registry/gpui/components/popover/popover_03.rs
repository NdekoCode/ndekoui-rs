use ndekoui_gpui::prelude::*;

use super::parts::notification_inbox::NotificationInbox;

pub struct Popover03 {
    key: Key,
}

component!(Popover03);
ndekoui_gpui::default_new!(Popover03);

#[allow(dead_code)]
impl Popover03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Popover03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        NotificationInbox::new().with_avatar(true)
    }
}
