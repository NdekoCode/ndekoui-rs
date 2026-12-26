use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ContactIcon, XIcon};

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
pub fn PhoneInput02() -> impl IntoView {
    let contacts = RwSignal::new(first_contacts());
    let name = RwSignal::new(String::new());
    let phone = RwSignal::new(PhoneNumber::new("FR", ""));
    let problem = Memo::new(move |_| {
        let phone = phone.get();
        contacts.with(|contacts| problem_of(contacts, &phone))
    });
    let is_full = Signal::derive(move || contacts.with(Vec::len) >= MOST);
    let is_blocked = Signal::derive(move || {
        let has_name = name.with(|name| !name.trim().is_empty());
        let is_ready = has_name && phone.with(PhoneNumber::is_complete);
        !is_ready || is_full.get() || problem.with(Option::is_some)
    });
    let room_text = move || room_text_of(contacts.with(Vec::len));
    let add = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_blocked.get_untracked() {
            return;
        }
        let contact = Contact {
            name: name.with_untracked(|name| name.trim().to_string()),
            phone: phone.get_untracked(),
        };
        let iso = contact.phone.iso;
        contacts.update(|contacts| contacts.push(contact));
        name.set(String::new());
        phone.set(PhoneNumber::new(iso, ""));
    };
    let row = move |contact: Contact| {
        let number = contact.phone.international();
        let country = country_of(contact.phone.iso).name;
        let removed = contact.phone.clone();
        let place_of = contact.phone.clone();
        let place = move || {
            let index = contacts
                .with(|contacts| contacts.iter().position(|listed| listed.phone == place_of));
            index.unwrap_or_default() + 1
        };
        let remove = move |_: ev::MouseEvent| {
            contacts.update(|contacts| contacts.retain(|listed| listed.phone != removed));
        };
        view! {
            <li class="flex h-12 items-center gap-3 transition-opacity duration-200 starting:opacity-0">
                <span class="text-muted-foreground w-3 text-xs tabular-nums">{place}</span>
                <Avatar seed=contact.name.clone() class="size-7 shrink-0" />
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[13px] font-medium">{contact.name.clone()}</p>
                    <p class="text-muted-foreground truncate text-xs tabular-nums">
                        {format!("{number}, {country}")}
                    </p>
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=format!("Remove {}", contact.name)
                    on_click=remove
                >
                    <XIcon />
                </Button>
            </li>
        }
    };
    view! {
        <section aria-label="Emergency contacts" class=CARD>
            <form class=FORM on:submit=add>
                <h3 class="text-sm font-medium">"Who to call in an emergency"</h3>
                <Field>
                    <FieldLabel>"Name"</FieldLabel>
                    <Input
                        disabled=is_full
                        value=name
                        on_value_change=move |next: String| name.set(next)
                    />
                </Field>
                <PhoneInput
                    label="Phone number"
                    value=phone
                    error=MaybeProp::derive(move || problem.get())
                    disabled=is_full
                    on_value_change=move |next: PhoneNumber| phone.set(next)
                />
                <Button r#type="submit" disabled=is_blocked>
                    "Add this person"
                </Button>
            </form>
            <Show when=move || contacts.with(Vec::is_empty)>
                <EmptyState
                    title="Nobody to call yet"
                    description="Add at least one person before the hike."
                    icon=|| view! { <ContactIcon /> }
                />
            </Show>
            <ul class="flex flex-col px-3 pt-2">
                <For
                    each=move || contacts.get()
                    key=|contact| contact.phone.international()
                    children=row
                />
            </ul>
            <p aria-live="polite" class="text-muted-foreground px-3 py-2 text-xs">
                {room_text}
            </p>
        </section>
    }
}
