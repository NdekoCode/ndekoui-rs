use dioxus::prelude::*;

use super::parts::notification_inbox::NotificationInbox;

/// A bell with an unread count opening the notifications; a notification
/// is read once pressed.
#[component]
pub fn Popover02() -> Element {
    rsx! {
        NotificationInbox {}
    }
}
