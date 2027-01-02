use ndekoui_gpui::prelude::*;

use super::parts::notification_inbox::NotificationInbox;

pub struct Popover02 {
    key: Key,
}

component!(Popover02);
ndekoui_gpui::default_new!(Popover02);

#[allow(dead_code)]
impl Popover02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Popover02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        NotificationInbox::new()
    }
}
