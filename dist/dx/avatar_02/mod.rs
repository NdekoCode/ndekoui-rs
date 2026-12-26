use dioxus::prelude::*;

use crate::components::avatar::{Avatar, AvatarFallback};

#[component]
pub fn Avatar02() -> Element {
    rsx! {
        Avatar {
            AvatarFallback { "KK" }
        }
    }
}
