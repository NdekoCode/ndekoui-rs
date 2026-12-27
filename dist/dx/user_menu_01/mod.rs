use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ChevronsUpDownIcon, LifeBuoyIcon, LogOutIcon, SettingsIcon, UserIcon, UserRoundPlusIcon,
};

use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuSeparator,
    DropdownMenuTrigger,
};
use crate::components::user_menu_01::parts::face::{
    FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage, notice,
};

#[component]
pub fn UserMenu01() -> Element {
    rsx! {
        FaceStage {
            DropdownMenu {
                DropdownMenuTrigger { class: FACE_TRIGGER,
                    Face { name: "Naomi Adler", hint: "Business plan" }
                    ChevronsUpDownIcon { class: FACE_CHEVRON }
                }
                DropdownMenuContent { class: "w-61",
                    DropdownMenuLabel { class: "truncate", "naomi@halden.example" }
                    DropdownMenuItem { onclick: notice("Your profile would open here"),
                        UserIcon {}
                        "Profile"
                    }
                    DropdownMenuItem { onclick: notice("The preferences would open here"),
                        SettingsIcon {}
                        "Preferences"
                    }
                    DropdownMenuItem { onclick: notice("The invitation form would open here"),
                        UserRoundPlusIcon {}
                        "Invite a colleague"
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem { onclick: notice("The help center would open here"),
                        LifeBuoyIcon {}
                        "Help center"
                    }
                    DropdownMenuItem { onclick: notice("You would be signed out here"),
                        LogOutIcon {}
                        "Sign out"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
