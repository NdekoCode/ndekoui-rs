use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ContactIcon, PlusIcon, Trash2Icon};
use ndekoui_dioxus::toast;
use ndekoui_dioxus::toast::ToastOptions;

use crate::components::crypto_18::parts::confirm::Confirm;
use crate::components::crypto_18::parts::contacts::{Contact, address_problem_of, contacts};
use crate::components::crypto_18::parts::panel::{EmptyNote, Panel};
use crate::components::crypto_18::parts::wallet::{NETWORKS, Network, network_of};
use crate::components::words::count_of;
use crate::components::address_text::AddressText;
use crate::components::auth_card::ErrorPresence;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::token_mark::{TokenMark, TokenMarkSize};

const SAMPLE_ADDRESS: &str = "vld1u0wqpr63tqjxf7ua9zfbg7cct3rk4b5cw4h6p2";

#[derive(Clone, Debug, PartialEq)]
struct Problem {
    name: Option<String>,
    address: Option<String>,
}

fn network_for(address: &str) -> Option<&'static Network> {
    NETWORKS
        .iter()
        .find(|network| address.starts_with(network.prefix))
}

fn name_problem_of(name: &str, book: &[Contact]) -> Option<String> {
    let wanted = name.trim();
    if wanted.is_empty() {
        return Some("Give this contact a name".to_string());
    }
    let is_taken = book
        .iter()
        .any(|contact| contact.name.eq_ignore_ascii_case(wanted));
    is_taken.then(|| "This name is already in the book".to_string())
}

fn entry_problem_of(address: &str, book: &[Contact]) -> Option<String> {
    let wanted = address.trim();
    if wanted.is_empty() {
        return Some("Paste an address".to_string());
    }
    let Some(network) = network_for(wanted) else {
        return Some("No known network uses this kind of address".to_string());
    };
    let known = book.iter().find(|contact| contact.address == wanted);
    if let Some(contact) = known {
        return Some(format!("Already saved as {}", contact.name));
    }
    address_problem_of(wanted, network)
}

fn problem_of(name: &str, address: &str, book: &[Contact]) -> Problem {
    Problem {
        name: name_problem_of(name, book),
        address: entry_problem_of(address, book),
    }
}

fn contact_of(name: &str, address: &str) -> Contact {
    let address = address.trim();
    let network = network_for(address).unwrap_or(&NETWORKS[0]);
    Contact {
        name: name.trim().to_string(),
        address: address.to_string(),
        network: network.id,
    }
}

fn found_contacts(book: &[Contact], search: &str) -> Vec<Contact> {
    let wanted = search.trim().to_lowercase();
    book.iter()
        .filter(|contact| contact.name.to_lowercase().contains(&wanted))
        .cloned()
        .collect()
}

fn remove_words_of(name: &str) -> String {
    format!("{name} leaves the book. You will need the full address to add it again.")
}

#[component]
fn ContactRow(contact: Contact, on_remove: EventHandler<String>) -> Element {
    let name = contact.name.clone();
    rsx! {
        li { class: "flex items-center gap-3 py-1.5 transition-opacity duration-200 starting:opacity-0",
            Avatar { seed: contact.name.clone() }
            div { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-[13px] font-medium", "{contact.name}" }
                AddressText { value: contact.address.clone(), class: "text-muted-foreground -ms-1" }
            }
            TokenMark {
                seed: contact.network,
                size: TokenMarkSize::Xs,
                title: network_of(contact.network).name,
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Remove {contact.name}",
                class: "text-muted-foreground",
                onclick: move |_| on_remove.call(name.clone()),
                Trash2Icon { class: "size-3.5" }
            }
        }
    }
}

#[component]
pub fn Crypto18() -> Element {
    let mut book = use_signal(contacts);
    let mut search = use_signal(String::new);
    let mut is_adding = use_signal(|| false);
    let mut name = use_signal(String::new);
    let mut address = use_signal(String::new);
    let mut has_tried = use_signal(|| false);
    let mut is_leaving = use_signal(|| false);
    let mut leaving = use_signal(String::new);
    let found = found_contacts(&book(), &search());
    let has_none = found.is_empty();
    let problem = problem_of(&name(), &address(), &book());
    let name_error = problem.name.clone().filter(|_| has_tried());
    let address_error = problem.address.clone().filter(|_| has_tried());

    let mut close_form = move || {
        name.set(String::new());
        address.set(String::new());
        has_tried.set(false);
        is_adding.set(false);
    };
    let save = move |event: FormEvent| {
        event.prevent_default();
        has_tried.set(true);
        let problem = problem_of(&name(), &address(), &book());
        let is_refused = problem.name.is_some() || problem.address.is_some();
        if is_refused {
            return;
        }
        let contact = contact_of(&name(), &address());
        book.write().insert(0, contact);
        search.set(String::new());
        close_form();
        toast::success("Contact saved", ToastOptions::new());
    };
    let remove = move |_| {
        let name = leaving();
        book.write().retain(|contact| contact.name != name);
    };

    rsx! {
        Panel {
            title: "Address book",
            hint: count_of(book().len(), "contact", None),
            action: rsx! {
                if !is_adding() {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        class: "rounded-md",
                        onclick: move |_| is_adding.set(true),
                        PlusIcon { class: "size-3.5" }
                        "Add"
                    }
                }
            },
            if is_adding() {
                form { class: "bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3", novalidate: true, onsubmit: save,
                    Field { invalid: name_error.is_some(), class: "gap-0",
                        FieldLabel { class: "mb-1.5", "Name" }
                        Input {
                            autocomplete: "off",
                            value: name(),
                            on_value_change: move |next: String| name.set(next),
                        }
                        ErrorPresence { error: name_error }
                    }
                    Field { invalid: address_error.is_some(), class: "gap-0",
                        div { class: "mb-1.5 flex items-center justify-between gap-2",
                            FieldLabel { "Address" }
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                class: "text-muted-foreground",
                                onclick: move |_| address.set(SAMPLE_ADDRESS.to_string()),
                                "Use an example"
                            }
                        }
                        Input {
                            autocomplete: "off",
                            "spellcheck": "false",
                            class: "font-mono",
                            value: address(),
                            on_value_change: move |next: String| address.set(next),
                        }
                        ErrorPresence { error: address_error }
                    }
                    div { class: "flex justify-end gap-2",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| close_form(),
                            "Cancel"
                        }
                        Button { r#type: "submit", "Save contact" }
                    }
                }
            } else {
                Input {
                    r#type: "search",
                    aria_label: "Search a contact",
                    placeholder: "Search a contact",
                    value: search(),
                    on_value_change: move |next: String| search.set(next),
                }
            }
            if has_none {
                EmptyNote {
                    icon: rsx! {
                        ContactIcon {}
                    },
                    title: "Nobody here",
                    hint: "No contact has this name. Add one with its address.",
                }
            } else {
                ul { class: "flex flex-col",
                    for contact in found {
                        ContactRow {
                            key: "{contact.address}",
                            contact,
                            on_remove: move |name: String| {
                                leaving.set(name);
                                is_leaving.set(true);
                            },
                        }
                    }
                }
            }
            Confirm {
                is_open: is_leaving(),
                title: "Remove this contact?",
                text: remove_words_of(&leaving()),
                action: "Remove",
                on_close: move |_| is_leaving.set(false),
                on_confirm: remove,
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
