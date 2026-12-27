use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, LoaderCircleIcon, LogOutIcon, PlusIcon};

use crate::components::avatar::Avatar;
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::live_region::LiveRegion;
use crate::components::user_menu_04::parts::face::{
    FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage, notice,
};

struct Account {
    mail: &'static str,
    name: &'static str,
    place: &'static str,
    waiting: u32,
}

static ACCOUNTS: [Account; 3] = [
    Account {
        mail: "naomi@halden.example",
        name: "Naomi Adler",
        place: "Halden",
        waiting: 0,
    },
    Account {
        mail: "orders@harbor.example",
        name: "Harbor Orders",
        place: "Harbor Freight Co",
        waiting: 7,
    },
    Account {
        mail: "naomi@post.example",
        name: "Naomi A.",
        place: "Personal",
        waiting: 1,
    },
];

const SWITCH_MS: u64 = 700;

const WAITING: &str = "bg-primary/10 text-primary-ink rounded-full px-1.5 text-[11px] leading-5 font-medium tabular-nums";

fn account_of(mail: &str) -> &'static Account {
    let found = ACCOUNTS.iter().find(|account| account.mail == mail);
    found.unwrap_or(&ACCOUNTS[0])
}

fn hint_of(account: &Account, is_switching: bool) -> &'static str {
    if is_switching {
        return "Switching account";
    }
    account.place
}

#[component]
fn AccountOption(account: &'static str, is_current: bool) -> Element {
    let account = account_of(account);
    let has_waiting = account.waiting > 0 && !is_current;
    rsx! {
        DropdownMenuRadioItem { value: account.mail, close_on_click: true, class: "h-11",
            Avatar { seed: account.name, class: "size-7" }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate font-medium", "{account.name}" }
                span { class: "text-muted-foreground truncate text-xs", "{account.mail}" }
            }
            if has_waiting {
                span { class: WAITING,
                    "{account.waiting}"
                    span { class: "sr-only", " waiting" }
                }
            }
        }
    }
}

#[component]
pub fn UserMenu04() -> Element {
    let mut current = use_signal(|| ACCOUNTS[0].mail.to_string());
    let mut is_switching = use_signal(|| false);
    use_cleanup_effect(move || {
        if !is_switching() {
            return;
        }
        let timer = start_timeout(move || is_switching.set(false), SWITCH_MS);
        on_cleanup(move || timer.clear());
    });
    let account = account_of(&current());
    let choose = move |mail: String| {
        current.set(mail);
        is_switching.set(true);
    };
    rsx! {
        FaceStage {
            DropdownMenu {
                DropdownMenuTrigger { class: FACE_TRIGGER, disabled: is_switching(),
                    Face { name: account.name, hint: hint_of(account, is_switching()) }
                    if is_switching() {
                        LoaderCircleIcon { class: "text-muted-foreground size-3.5 shrink-0 animate-spin" }
                    } else {
                        ChevronsUpDownIcon { class: FACE_CHEVRON }
                    }
                }
                DropdownMenuContent { class: "w-72",
                    DropdownMenuLabel { "Accounts on this computer" }
                    DropdownMenuRadioGroup { value: current(), on_value_change: choose,
                        for option in ACCOUNTS.iter() {
                            AccountOption {
                                key: "{option.mail}",
                                account: option.mail,
                                is_current: option.mail == account.mail,
                            }
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem { onclick: notice("The sign in screen would open here"),
                        PlusIcon {}
                        "Add an account"
                    }
                    DropdownMenuItem { onclick: notice("Every account would be signed out here"),
                        LogOutIcon {}
                        "Sign out of all accounts"
                    }
                }
            }
            LiveRegion { message: "Signed in as {account.name}" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
