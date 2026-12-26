use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ContactIcon, PlusIcon, Trash2Icon};
use ndekoui_leptos::toast;
use ndekoui_leptos::toast::ToastOptions;

use crate::components::crypto::parts::confirm::Confirm;
use crate::components::crypto::parts::contacts::{Contact, address_problem_of, contacts};
use crate::components::crypto::parts::panel::{EmptyNote, Panel};
use crate::components::crypto::parts::wallet::{NETWORKS, Network, network_of};
use crate::components::lib::words::count_of;
use crate::components::ui::address_text::AddressText;
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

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

fn contact_row(contact: Contact, on_remove: Callback<String>) -> impl IntoView {
    let seed = contact.name.clone();
    let shown_name = contact.name.clone();
    let remove_label = format!("Remove {}", contact.name);
    let name = contact.name;
    view! {
        <li class="flex items-center gap-3 py-1.5 transition-opacity duration-200 starting:opacity-0">
            <Avatar seed=seed />
            <div class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{shown_name}</span>
                <AddressText value=contact.address class="text-muted-foreground -ms-1" />
            </div>
            <TokenMark
                seed=contact.network
                size=TokenMarkSize::Xs
                title=network_of(contact.network).name
            />
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=remove_label
                class="text-muted-foreground"
                on_click=move |_: ev::MouseEvent| on_remove.run(name.clone())
            >
                <Trash2Icon class="size-3.5" />
            </Button>
        </li>
    }
}

#[component]
pub fn Crypto18() -> impl IntoView {
    let book = RwSignal::new(contacts());
    let search = RwSignal::new(String::new());
    let is_adding = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let address = RwSignal::new(String::new());
    let has_tried = RwSignal::new(false);
    let is_leaving = RwSignal::new(false);
    let leaving = RwSignal::new(String::new());
    let found = Memo::new(move |_| found_contacts(&book.get(), &search.get()));
    let has_none = Memo::new(move |_| found.get().is_empty());
    let problem = Memo::new(move |_| problem_of(&name.get(), &address.get(), &book.get()));
    let name_error = Signal::derive(move || problem.get().name.filter(|_| has_tried.get()));
    let address_error = Signal::derive(move || problem.get().address.filter(|_| has_tried.get()));
    let has_name_error = Signal::derive(move || name_error.get().is_some());
    let has_address_error = Signal::derive(move || address_error.get().is_some());
    let hint = Signal::derive(move || count_of(book.get().len(), "contact", None));
    let remove_words = Signal::derive(move || remove_words_of(&leaving.get()));

    let close_form = move || {
        name.set(String::new());
        address.set(String::new());
        has_tried.set(false);
        is_adding.set(false);
    };
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        has_tried.set(true);
        let problem = problem.get_untracked();
        let is_refused = problem.name.is_some() || problem.address.is_some();
        if is_refused {
            return;
        }
        let contact = contact_of(&name.get_untracked(), &address.get_untracked());
        book.update(|book| book.insert(0, contact));
        search.set(String::new());
        close_form();
        toast::success("Contact saved", ToastOptions::new());
    };
    let remove = move |_: ()| {
        let name = leaving.get_untracked();
        book.update(|book| book.retain(|contact| contact.name != name));
    };
    let ask = Callback::new(move |name: String| {
        leaving.set(name);
        is_leaving.set(true);
    });
    let open_form = Callback::new(move |_: ev::MouseEvent| is_adding.set(true));
    let cancel = Callback::new(move |_: ev::MouseEvent| close_form());
    let use_example =
        Callback::new(move |_: ev::MouseEvent| address.set(SAMPLE_ADDRESS.to_string()));

    let action = move || {
        view! {
            <Show when=move || !is_adding.get()>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    class="rounded-md"
                    on_click=open_form
                >
                    <PlusIcon class="size-3.5" />
                    "Add"
                </Button>
            </Show>
        }
    };
    let top = move || {
        if !is_adding.get() {
            return view! {
                <Input
                    attr:r#type="search"
                    attr:aria-label="Search a contact"
                    attr:placeholder="Search a contact"
                    value=search
                    on_value_change=move |next: String| search.set(next)
                />
            }
            .into_any();
        }
        view! {
            <form
                class="bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3"
                novalidate=true
                on:submit=save
            >
                <Field invalid=has_name_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Name"</FieldLabel>
                    <Input
                        attr:autocomplete="off"
                        value=name
                        on_value_change=move |next: String| name.set(next)
                    />
                    <ErrorPresence error=name_error />
                </Field>
                <Field invalid=has_address_error class="gap-0">
                    <div class="mb-1.5 flex items-center justify-between gap-2">
                        <FieldLabel>"Address"</FieldLabel>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            class="text-muted-foreground"
                            on_click=use_example
                        >
                            "Use an example"
                        </Button>
                    </div>
                    <Input
                        attr:autocomplete="off"
                        attr:spellcheck="false"
                        class="font-mono"
                        value=address
                        on_value_change=move |next: String| address.set(next)
                    />
                    <ErrorPresence error=address_error />
                </Field>
                <div class="flex justify-end gap-2">
                    <Button r#type="button" variant=ButtonVariant::Ghost on_click=cancel>
                        "Cancel"
                    </Button>
                    <Button r#type="submit">"Save contact"</Button>
                </div>
            </form>
        }
        .into_any()
    };
    let list = move || {
        if has_none.get() {
            return view! {
                <EmptyNote
                    icon=|| view! { <ContactIcon /> }
                    title="Nobody here"
                    hint="No contact has this name. Add one with its address."
                />
            }
            .into_any();
        }
        view! {
            <ul class="flex flex-col">
                <For
                    each=move || found.get()
                    key=|contact| contact.address.clone()
                    let:contact
                >
                    {contact_row(contact, ask)}
                </For>
            </ul>
        }
        .into_any()
    };

    view! {
        <Panel title="Address book" hint=hint action=action>
            {top} {list}
            <Confirm
                is_open=is_leaving
                title="Remove this contact?"
                text=remove_words
                action="Remove"
                on_close=move |_: ()| is_leaving.set(false)
                on_confirm=remove
            />
        </Panel>
    }
}
