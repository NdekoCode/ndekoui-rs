use leptos::prelude::*;

use super::parts::notification_inbox::NotificationInbox;

/// A bell with an unread count opening the notifications, each with its
/// sender's avatar; a notification is read once pressed.
#[component]
pub fn Popover03() -> impl IntoView {
    view! { <NotificationInbox with_avatar=true /> }
}
