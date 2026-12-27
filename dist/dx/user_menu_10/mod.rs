use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ChevronsUpDownIcon, FileTextIcon, LogInIcon, LogOutIcon, SettingsIcon,
};

use crate::components::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::button::{Button, ButtonVariant};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator,
    DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::user_menu_10::parts::face::{
    FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage, notice,
};

const DRAFTS: u32 = 2;

const SIGNED_OUT: &str = "flex flex-col items-center gap-3 px-3 py-5 text-center transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none";

fn drafts_text(count: u32) -> String {
    if count == 1 {
        return "1 draft is not sent yet. It stays on this computer until you come back."
            .to_string();
    }
    format!("{count} drafts are not sent yet. They stay on this computer until you come back.")
}

#[component]
pub fn UserMenu10() -> Element {
    let mut is_asking = use_signal(|| false);
    let mut is_signed_in = use_signal(|| true);
    rsx! {
        FaceStage {
            if is_signed_in() {
                DropdownMenu {
                    DropdownMenuTrigger { class: FACE_TRIGGER,
                        Face { name: "Rosa Lind", hint: "2 drafts waiting" }
                        ChevronsUpDownIcon { class: FACE_CHEVRON }
                    }
                    DropdownMenuContent { class: "w-61",
                        DropdownMenuItem { onclick: notice("Your drafts would open here"),
                            FileTextIcon {}
                            "Drafts"
                            DropdownMenuShortcut { "{DRAFTS}" }
                        }
                        DropdownMenuItem { onclick: notice("The preferences would open here"),
                            SettingsIcon {}
                            "Preferences"
                        }
                        DropdownMenuSeparator {}
                        DropdownMenuItem { onclick: move |_| is_asking.set(true),
                            LogOutIcon {}
                            "Sign out"
                        }
                    }
                }
            } else {
                div { class: SIGNED_OUT,
                    p { class: "text-[13px] font-medium", "You are signed out" }
                    Button { variant: ButtonVariant::Outline, onclick: move |_| is_signed_in.set(true),
                        LogInIcon {}
                        "Sign back in"
                    }
                }
            }
            AlertDialog { open: is_asking(), on_open_change: move |next: bool| is_asking.set(next),
                AlertDialogContent {
                    AlertDialogHeader {
                        AlertDialogTitle { "Sign out of Halden" }
                        AlertDialogDescription { "{drafts_text(DRAFTS)}" }
                    }
                    AlertDialogFooter {
                        AlertDialogCancel { "Stay signed in" }
                        AlertDialogAction {
                            onclick: move |_| {
                                is_asking.set(false);
                                is_signed_in.set(false);
                            },
                            "Sign out"
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
