use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, CreditCardIcon, UserRoundPlusIcon, UsersIcon};

use crate::components::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::live_region::LiveRegion;
use crate::components::user_menu_08::parts::face::{
    FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage, notice,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Owner,
    Editor,
    Viewer,
}

impl Role {
    fn label(self) -> &'static str {
        match self {
            Self::Owner => "Owner",
            Self::Editor => "Editor",
            Self::Viewer => "Viewer",
        }
    }

    fn can_invite(self) -> bool {
        self != Self::Viewer
    }

    fn can_pay(self) -> bool {
        self == Self::Owner
    }
}

struct Organisation {
    name: &'static str,
    role: Role,
}

static ORGANISATIONS: [Organisation; 3] = [
    Organisation {
        name: "Halden",
        role: Role::Owner,
    },
    Organisation {
        name: "Harbor Freight Co",
        role: Role::Editor,
    },
    Organisation {
        name: "Kestrel Studio",
        role: Role::Viewer,
    },
];

const REASON: &str = "text-muted-foreground ml-auto text-xs";

fn organisation_of(name: &str) -> &'static Organisation {
    let found = ORGANISATIONS
        .iter()
        .find(|organisation| organisation.name == name);
    found.unwrap_or(&ORGANISATIONS[0])
}

fn hint_of(organisation: &Organisation) -> String {
    let role = organisation.role.label();
    format!("{role} at {}", organisation.name)
}

#[component]
pub fn UserMenu08() -> Element {
    let mut chosen = use_signal(|| ORGANISATIONS[0].name.to_string());
    let organisation = organisation_of(&chosen());
    let role = organisation.role;
    let can_invite = role.can_invite();
    let can_pay = role.can_pay();
    rsx! {
        FaceStage {
            DropdownMenu {
                DropdownMenuTrigger { class: FACE_TRIGGER,
                    Face { name: "Naomi Adler", hint: hint_of(organisation) }
                    ChevronsUpDownIcon { class: FACE_CHEVRON }
                }
                DropdownMenuContent { class: "w-68",
                    DropdownMenuLabel { "Work as" }
                    DropdownMenuRadioGroup { value: chosen(), on_value_change: move |next: String| chosen.set(next),
                        for option in ORGANISATIONS.iter() {
                            DropdownMenuRadioItem { key: "{option.name}", value: option.name,
                                CompanyMark { seed: option.name, size: CompanyMarkSize::Sm }
                                span { class: "min-w-0 flex-1 truncate", "{option.name}" }
                                span { class: "text-muted-foreground text-xs", "{option.role.label()}" }
                            }
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem { onclick: notice("The list of members would open here"),
                        UsersIcon {}
                        "Members"
                    }
                    DropdownMenuItem {
                        disabled: !can_invite,
                        onclick: notice("The invitation form would open here"),
                        UserRoundPlusIcon {}
                        "Invite"
                        if !can_invite {
                            span { class: REASON, "Editors only" }
                        }
                    }
                    DropdownMenuItem {
                        disabled: !can_pay,
                        onclick: notice("Billing would open here"),
                        CreditCardIcon {}
                        "Billing"
                        if !can_pay {
                            span { class: REASON, "Owner only" }
                        }
                    }
                }
            }
            LiveRegion { message: hint_of(organisation) }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
