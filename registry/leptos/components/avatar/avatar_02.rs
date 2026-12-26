use leptos::prelude::*;

use crate::components::ui::avatar::{Avatar, AvatarFallback};

#[component]
pub fn Avatar02() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarFallback>"KK"</AvatarFallback>
        </Avatar>
    }
}
