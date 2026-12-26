use leptos::prelude::*;
use ndekoui_leptos::icons::UserRoundIcon;

use crate::components::ui::avatar::{Avatar, AvatarFallback};

#[component]
pub fn Avatar03() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarFallback>
                <UserRoundIcon class="size-4 opacity-60" />
            </AvatarFallback>
        </Avatar>
    }
}
