use dioxus::prelude::*;
use ndekoui_dioxus::icons::UserRoundIcon;

use crate::components::ui::avatar::{Avatar, AvatarFallback};

#[component]
pub fn Avatar03() -> Element {
    rsx! {
        Avatar {
            AvatarFallback {
                UserRoundIcon { class: "size-4 opacity-60" }
            }
        }
    }
}
