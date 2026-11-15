use leptos::prelude::*;

use crate::components::ui::avatar::{Avatar, AvatarFallback};

/// Initials on the muted fill, for a product that prefers letters to the
/// gradient.
#[component]
pub fn Avatar02() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarFallback>"KK"</AvatarFallback>
        </Avatar>
    }
}
