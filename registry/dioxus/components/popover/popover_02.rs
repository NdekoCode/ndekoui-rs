use dioxus::prelude::*;

use super::parts::notification_inbox::NotificationInbox;

#[component]
pub fn Popover02() -> Element {
    rsx! {
        NotificationInbox {}
    }
}
