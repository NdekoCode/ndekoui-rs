use dioxus::prelude::*;

use super::parts::notification_inbox::NotificationInbox;

#[component]
pub fn Popover03() -> Element {
    rsx! {
        NotificationInbox { with_avatar: true }
    }
}
