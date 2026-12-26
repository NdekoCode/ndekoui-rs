use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ContactIcon, XIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::phone_input::{PhoneInput, PhoneNumber, country_of};

const CARD: &str =
    "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-md flex-col rounded-2xl p-1";

const FORM: &str = "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const MOST: usize = 4;

#[derive(Clone, Debug, PartialEq)]
struct Contact {
    name: String,
    phone: PhoneNumber,
}

fn contact_of(name: &str, iso: &'static str, digits: &str) -> Contact {
    Contact {
        name: name.to_string(),
        phone: PhoneNumber::new(iso, digits),
    }
}

fn first_contacts() -> Vec<Contact> {
    vec![
        contact_of("Mireille Tabor", "FR", "555019842"),
        contact_of("Jonas Eklind", "SE", "555012377"),
    ]
}

fn problem_of(contacts: &[Contact], phone: &PhoneNumber) -> Option<String> {
    let known = contacts.iter().find(|contact| contact.phone == *phone);
    if let Some(contact) = known {
        return Some(format!("{} already has this number.", contact.name));
    }
    let is_short = !phone.is_empty() && !phone.is_complete();
    is_short.then(|| "Keep going, a few digits are missing.".to_string())
}

fn room_text_of(count: usize) -> String {
    let left = MOST.saturating_sub(count);
    match left {
        0 => "The list is full. Remove a person to add another.".to_string(),
        1 => "Room for 1 more person.".to_string(),
        _ => format!("Room for {left} more people."),
    }
}

#[component]
pub fn PhoneInput02() -> Element {
    let mut contacts = use_signal(first_contacts);
    let mut name = use_signal(String::new);
    let mut phone = use_signal(|| PhoneNumber::new("FR", ""));
    let problem = problem_of(&contacts.read(), &phone.read());
    let is_full = contacts.read().len() >= MOST;
    let is_ready = !name.read().trim().is_empty() && phone.read().is_complete();
    let is_blocked = !is_ready || is_full || problem.is_some();
    let room_text = room_text_of(contacts.read().len());
    let is_empty = contacts.read().is_empty();
    let add = move |event: FormEvent| {
        event.prevent_default();
        if is_blocked {
            return;
        }
        let contact = Contact {
            name: name.read().trim().to_string(),
            phone: phone.cloned(),
        };
        let iso = contact.phone.iso;
        contacts.write().push(contact);
        name.set(String::new());
        phone.set(PhoneNumber::new(iso, ""));
    };
    rsx! {
        section { aria_label: "Emergency contacts", class: CARD,
            form { class: FORM, onsubmit: add,
                h3 { class: "text-sm font-medium", "Who to call in an emergency" }
                Field {
                    FieldLabel { "Name" }
                    Input {
                        disabled: is_full,
                        value: name(),
                        on_value_change: move |next: String| name.set(next),
                    }
                }
                PhoneInput {
                    label: "Phone number",
                    value: phone(),
                    error: problem.clone(),
                    disabled: is_full,
                    on_value_change: move |next: PhoneNumber| phone.set(next),
                }
                Button { r#type: "submit", disabled: is_blocked, "Add this person" }
            }
            if is_empty {
                EmptyState {
                    title: "Nobody to call yet",
                    description: "Add at least one person before the hike.",
                    icon: rsx! {
                        ContactIcon {}
                    },
                }
            }
            ul { class: "flex flex-col px-3 pt-2",
                for (index , contact) in contacts.cloned().into_iter().enumerate() {
                    li {
                        key: "{contact.phone.international()}",
                        class: "flex h-12 items-center gap-3 transition-opacity duration-200 starting:opacity-0",
                        span { class: "text-muted-foreground w-3 text-xs tabular-nums", "{index + 1}" }
                        Avatar { seed: contact.name.clone(), class: "size-7 shrink-0" }
                        div { class: "min-w-0 flex-1",
                            p { class: "truncate text-[13px] font-medium", "{contact.name}" }
                            p { class: "text-muted-foreground truncate text-xs tabular-nums",
                                "{contact.phone.international()}, {country_of(contact.phone.iso).name}"
                            }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Remove {contact.name}",
                            onclick: move |_| {
                                contacts.write().remove(index);
                            },
                            XIcon {}
                        }
                    }
                }
            }
            p { "aria-live": "polite", class: "text-muted-foreground px-3 py-2 text-xs", "{room_text}" }
        }
    }
}
