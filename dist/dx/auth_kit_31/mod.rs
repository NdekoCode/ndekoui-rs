use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{EllipsisIcon, PlusIcon, XIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_31::parts::account_kit::{ENTER, ROW, RowText, email_problem_of};
use crate::components::brand_logos::BrandSlug;
use crate::components::auth_card::ErrorPresence;
use crate::components::avatar::Avatar;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::brand_tile::BrandTile;
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::chat_motion::Fold;
use crate::components::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuTrigger,
};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

const PANEL: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-xl flex-col overflow-hidden rounded-xl text-[13px] shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const SECTION: &str = "flex flex-col gap-4 px-4 py-5 sm:px-5";

const FIRST_NAME: &str = "Ines Valcourt";

const FIRST_TITLE: &str = "Product designer";

#[derive(Clone, PartialEq)]
struct Address {
    email: String,
    is_primary: bool,
    is_verified: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Account {
    brand: BrandSlug,
    name: &'static str,
    handle: &'static str,
}

const ACCOUNTS: [Account; 3] = [
    Account {
        brand: BrandSlug::Google,
        name: "Google",
        handle: "ines@fernhollow.example",
    },
    Account {
        brand: BrandSlug::GitHub,
        name: "GitHub",
        handle: "ines-valcourt",
    },
    Account {
        brand: BrandSlug::Figma,
        name: "Figma",
        handle: "Ines Valcourt",
    },
];

fn first_addresses() -> Vec<Address> {
    vec![
        Address {
            email: "ines@fernhollow.example".to_string(),
            is_primary: true,
            is_verified: true,
        },
        Address {
            email: "ines.valcourt@postbox.example".to_string(),
            is_primary: false,
            is_verified: true,
        },
        Address {
            email: "hello@inesdraws.example".to_string(),
            is_primary: false,
            is_verified: false,
        },
    ]
}

fn address_line_of(address: &Address) -> &'static str {
    if address.is_primary {
        return "Sign in and every notification";
    }
    if address.is_verified {
        return "Sign in only";
    }
    "Open the link we sent to use it"
}

fn new_email_problem_of(email: &str, addresses: &[Address]) -> Option<String> {
    let problem = email_problem_of(email);
    if problem.is_some() {
        return problem;
    }
    let wanted = email.trim().to_lowercase();
    let is_listed = addresses.iter().any(|address| address.email == wanted);
    if is_listed {
        return Some("This email is already on your account".to_string());
    }
    None
}

fn with_primary(addresses: &[Address], email: &str) -> Vec<Address> {
    let mut next = addresses.to_vec();
    for address in &mut next {
        address.is_primary = address.email == email;
    }
    next
}

fn account_line_of(account: Account, is_connected: bool) -> &'static str {
    if is_connected {
        return account.handle;
    }
    "Not connected"
}

fn connect_action_of(is_connected: bool) -> &'static str {
    if is_connected {
        return "Disconnect";
    }
    "Connect"
}

#[component]
fn ProfileSection(mut shown_name: Signal<String>) -> Element {
    let mut saved = use_signal(|| (FIRST_NAME.to_string(), FIRST_TITLE.to_string()));
    let mut name = use_signal(|| FIRST_NAME.to_string());
    let mut title = use_signal(|| FIRST_TITLE.to_string());
    let has_changes = saved() != (name(), title());
    let is_nameless = name.read().trim().is_empty();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let is_blocked = name.peek().trim().is_empty();
        if is_blocked {
            return;
        }
        let next = (name.peek().clone(), title.peek().clone());
        shown_name.set(next.0.clone());
        saved.set(next);
        toast::success("Profile saved", ToastOptions::new());
    };
    let discard = move |_: MouseEvent| {
        let (first_name, first_title) = saved.peek().clone();
        name.set(first_name);
        title.set(first_title);
    };
    rsx! {
        form { novalidate: true, onsubmit: save, class: SECTION,
            div { class: "grid gap-4 sm:grid-cols-2",
                Field { invalid: is_nameless, class: "gap-1.5",
                    FieldLabel { "Full name" }
                    Input {
                        autocomplete: "name",
                        value: name(),
                        on_value_change: move |value: String| name.set(value),
                    }
                }
                Field { class: "gap-1.5",
                    FieldLabel { "Job title" }
                    Input {
                        autocomplete: "organization-title",
                        value: title(),
                        on_value_change: move |value: String| title.set(value),
                    }
                }
            }
            div { class: "flex items-center justify-between gap-3",
                p { "aria-live": "polite", class: "text-muted-foreground text-xs text-pretty",
                    if is_nameless {
                        span { class: "text-destructive-ink", "Your name cannot be empty" }
                    } else {
                        "Everyone in your organisations sees this"
                    }
                }
                div { class: "flex shrink-0 gap-1.5",
                    if has_changes {
                        Button { r#type: "button", variant: ButtonVariant::Ghost, class: ENTER, onclick: discard, "Discard" }
                    }
                    Button { r#type: "submit", disabled: !has_changes || is_nameless, "Save" }
                }
            }
        }
    }
}

#[component]
fn AddressRow(
    address: Address,
    on_verify: EventHandler<()>,
    on_primary: EventHandler<()>,
    on_remove: EventHandler<()>,
) -> Element {
    let is_primary = address.is_primary;
    let is_verified = address.is_verified;
    let email = &address.email;
    rsx! {
        li { class: cn(&[ROW, ENTER]),
            RowText { title: email.clone(), line: address_line_of(&address) }
            if is_primary {
                Badge { variant: BadgeVariant::Default, "Primary" }
            }
            if !is_verified {
                Badge { variant: BadgeVariant::Warning, "Unverified" }
            }
            DropdownMenu { disabled: is_primary,
                DropdownMenuTrigger {
                    class: button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
                    disabled: is_primary,
                    aria_label: "Actions for {email}",
                    EllipsisIcon { class: "size-4" }
                }
                DropdownMenuContent { align: Align::End, class: "w-48",
                    if is_verified {
                        DropdownMenuItem { onclick: move |_| on_primary.call(()), "Make primary" }
                    } else {
                        DropdownMenuItem { onclick: move |_| on_verify.call(()), "I opened the link" }
                    }
                    DropdownMenuItem {
                        variant: DropdownMenuItemVariant::Destructive,
                        onclick: move |_| on_remove.call(()),
                        "Remove"
                    }
                }
            }
        }
    }
}

#[component]
fn EmailSection() -> Element {
    let mut addresses = use_signal(first_addresses);
    let mut is_adding = use_signal(|| false);
    let mut draft = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let has_error = error.read().is_some();
    let add = move |event: FormEvent| {
        event.prevent_default();
        let problem = new_email_problem_of(&draft.peek(), &addresses.peek());
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            return;
        }
        let email = draft.peek().trim().to_lowercase();
        addresses.write().push(Address {
            email,
            is_primary: false,
            is_verified: false,
        });
        draft.set(String::new());
        is_adding.set(false);
        toast::success("Check that inbox for a link", ToastOptions::new());
    };
    let toggle = move |_: MouseEvent| {
        draft.set(String::new());
        error.set(None);
        is_adding.toggle();
    };
    let mut verify = move |email: &str| {
        for address in addresses.write().iter_mut() {
            if address.email == email {
                address.is_verified = true;
            }
        }
    };
    let mut make_primary = move |email: &str| {
        let next = with_primary(&addresses.peek(), email);
        addresses.set(next);
    };
    rsx! {
        ul { class: "hairline-divide-y divide-border flex flex-col",
            for address in addresses() {
                AddressRow {
                    key: "{address.email}",
                    address: address.clone(),
                    on_verify: {
                        let email = address.email.clone();
                        move |_: ()| verify(&email)
                    },
                    on_primary: {
                        let email = address.email.clone();
                        move |_: ()| make_primary(&email)
                    },
                    on_remove: {
                        let email = address.email.clone();
                        move |_: ()| addresses.write().retain(|listed| listed.email != email)
                    },
                }
            }
        }
        Fold { open: is_adding(),
            form { novalidate: true, onsubmit: add, class: "flex items-start gap-2 px-4 pt-3 sm:px-5",
                Field { invalid: has_error, class: "min-w-0 flex-1 gap-0",
                    Input {
                        r#type: "email",
                        aria_label: "New email",
                        placeholder: "name@company.com",
                        value: draft(),
                        on_value_change: move |value: String| {
                            draft.set(value);
                            error.set(None);
                        },
                    }
                    ErrorPresence { error: error() }
                }
                Button { r#type: "submit", "Add email" }
            }
        }
        div { class: "px-3 py-3 sm:px-4",
            Button {
                variant: ButtonVariant::Ghost,
                "aria-expanded": is_adding(),
                onclick: toggle,
                if is_adding() {
                    XIcon {}
                    "Cancel"
                } else {
                    PlusIcon {}
                    "Add an email"
                }
            }
        }
    }
}

#[component]
fn AccountSection() -> Element {
    let mut connected = use_signal(|| [true, true, false]);
    let states = connected();
    rsx! {
        ul { class: "hairline-divide-y divide-border flex flex-col",
            for (index, account) in ACCOUNTS.into_iter().enumerate() {
                li { key: "{account.name}", class: ROW,
                    BrandTile { brand: account.brand }
                    RowText { title: account.name, line: account_line_of(account, states[index]) }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        class: "rounded-md",
                        aria_label: "{connect_action_of(states[index])} {account.name}",
                        onclick: move |_| connected.write()[index] = !states[index],
                        {connect_action_of(states[index])}
                    }
                }
            }
        }
        p { class: "text-muted-foreground px-4 py-3 text-xs text-pretty sm:px-5",
            "A connected account lets you sign in without typing your email."
        }
    }
}

#[component]
pub fn AuthKit31() -> Element {
    let shown_name = use_signal(|| FIRST_NAME.to_string());
    rsx! {
        section { "aria-label": "Your account", class: PANEL,
            header { class: "flex items-center gap-3 px-4 pt-4 pb-3 sm:px-5",
                Avatar { seed: FIRST_NAME, class: "size-11" }
                div { class: "flex min-w-0 flex-col",
                    h2 { class: "truncate text-sm font-medium", "{shown_name}" }
                    p { class: "text-muted-foreground truncate text-xs", "Member since March" }
                }
            }
            Tabs { default_value: "profile",
                TabsList { variant: TabsListVariant::Underline, class: "px-2 sm:px-3",
                    TabsTab { value: "profile", "Profile" }
                    TabsTab { value: "emails", "Emails" }
                    TabsTab { value: "accounts", "Accounts" }
                }
                TabsPanel { value: "profile", keep_mounted: true, ProfileSection { shown_name } }
                TabsPanel { value: "emails", keep_mounted: true, EmailSection {} }
                TabsPanel { value: "accounts", keep_mounted: true, AccountSection {} }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
