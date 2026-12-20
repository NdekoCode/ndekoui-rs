use dioxus::prelude::*;

use self::parts::notification_inbox::NotificationInbox;

/// A bell with an unread count opening the notifications, each with its
/// sender's avatar; a notification is read once pressed.
#[component]
pub fn Popover03() -> Element {
    rsx! {
        NotificationInbox { with_avatar: true }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
