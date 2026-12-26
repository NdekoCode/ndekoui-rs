use leptos::prelude::*;

use super::parts::notification_inbox::NotificationInbox;

#[component]
pub fn Popover03() -> impl IntoView {
    view! { <NotificationInbox with_avatar=true /> }
}
