use dioxus::prelude::*;
use ndekoui_dioxus::icons::UserRoundIcon;

use crate::components::ui::avatar::{Avatar, AvatarFallback};

/// A user icon for an account with no photo and no name yet.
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
