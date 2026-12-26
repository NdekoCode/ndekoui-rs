use dioxus::prelude::*;

use self::parts::notification_inbox::NotificationInbox;

#[component]
pub fn Popover03() -> Element {
    rsx! {
        NotificationInbox { with_avatar: true }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
