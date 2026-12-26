use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{EllipsisIcon, PlusIcon, XIcon};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::{ENTER, ROW, RowText, email_problem_of};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuTrigger,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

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
fn ProfileSection(shown_name: RwSignal<String>) -> impl IntoView {
    let saved = RwSignal::new((FIRST_NAME.to_string(), FIRST_TITLE.to_string()));
    let name = RwSignal::new(FIRST_NAME.to_string());
    let title = RwSignal::new(FIRST_TITLE.to_string());
    let has_changes = Signal::derive(move || saved.get() != (name.get(), title.get()));
    let is_nameless = Signal::derive(move || name.with(|name| name.trim().is_empty()));
    let is_blocked = Signal::derive(move || !has_changes.get() || is_nameless.get());
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_nameless.get_untracked() {
            return;
        }
        let next = (name.get_untracked(), title.get_untracked());
        shown_name.set(next.0.clone());
        saved.set(next);
        toast::success("Profile saved", ToastOptions::new());
    };
    let discard = move |_: ev::MouseEvent| {
        let (first_name, first_title) = saved.get_untracked();
        name.set(first_name);
        title.set(first_title);
    };
    let change_name = move |value: String| name.set(value);
    let change_title = move |value: String| title.set(value);
    view! {
        <form novalidate=true on:submit=save class=SECTION>
            <div class="grid gap-4 sm:grid-cols-2">
                <Field invalid=is_nameless class="gap-1.5">
                    <FieldLabel>"Full name"</FieldLabel>
                    <Input attr:autocomplete="name" value=name on_value_change=change_name />
                </Field>
                <Field class="gap-1.5">
                    <FieldLabel>"Job title"</FieldLabel>
                    <Input
                        attr:autocomplete="organization-title"
                        value=title
                        on_value_change=change_title
                    />
                </Field>
            </div>
            <div class="flex items-center justify-between gap-3">
                <p aria-live="polite" class="text-muted-foreground text-xs text-pretty">
                    <Show
                        when=move || is_nameless.get()
                        fallback=|| "Everyone in your organisations sees this"
                    >
                        <span class="text-destructive-ink">"Your name cannot be empty"</span>
                    </Show>
                </p>
                <div class="flex shrink-0 gap-1.5">
                    <Show when=move || has_changes.get()>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            class=ENTER
                            on_click=discard
                        >
                            "Discard"
                        </Button>
                    </Show>
                    <Button r#type="submit" disabled=is_blocked>
                        "Save"
                    </Button>
                </div>
            </div>
        </form>
    }
}

fn address_in(addresses: &[Address], email: &str) -> Option<Address> {
    let address = addresses.iter().find(|address| address.email == email);
    address.cloned()
}

#[component]
fn AddressRow(email: String, addresses: RwSignal<Vec<Address>>) -> impl IntoView {
    let label = format!("Actions for {email}");
    let title = email.clone();
    let email = StoredValue::new(email);
    let address = Memo::new(move |_| {
        email.with_value(|email| addresses.with(|addresses| address_in(addresses, email)))
    });
    let line = Signal::derive(move || {
        let current = address.get();
        let line = current.as_ref().map_or("", address_line_of);
        line.to_string()
    });
    let is_primary = Signal::derive(move || address.get().is_some_and(|row| row.is_primary));
    let is_verified = Signal::derive(move || address.get().is_some_and(|row| row.is_verified));
    let verify = move |_: ev::MouseEvent| {
        let email = email.get_value();
        addresses.update(|addresses| {
            for address in addresses.iter_mut() {
                if address.email == email {
                    address.is_verified = true;
                }
            }
        });
    };
    let make_primary = move |_: ev::MouseEvent| {
        let email = email.get_value();
        let next = addresses.with_untracked(|addresses| with_primary(addresses, &email));
        addresses.set(next);
    };
    let remove = move |_: ev::MouseEvent| {
        let email = email.get_value();
        addresses.update(|addresses| addresses.retain(|listed| listed.email != email));
    };
    let verify_item = move || {
        view! { <DropdownMenuItem on_click=verify>"I opened the link"</DropdownMenuItem> }
    };
    view! {
        <li class=cn(&[ROW, ENTER])>
            <RowText title=title line=line />
            <Show when=move || is_primary.get()>
                <Badge variant=BadgeVariant::Default>"Primary"</Badge>
            </Show>
            <Show when=move || !is_verified.get()>
                <Badge variant=BadgeVariant::Warning>"Unverified"</Badge>
            </Show>
            <DropdownMenu disabled=is_primary>
                <DropdownMenuTrigger
                    class=button_variants(ButtonVariant::Ghost, ButtonSize::IconSm)
                    disabled=is_primary
                    attr:aria-label=label
                >
                    <EllipsisIcon class="size-4" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-48">
                    <Show when=move || is_verified.get() fallback=verify_item>
                        <DropdownMenuItem on_click=make_primary>"Make primary"</DropdownMenuItem>
                    </Show>
                    <DropdownMenuItem
                        variant=DropdownMenuItemVariant::Destructive
                        on_click=remove
                    >
                        "Remove"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </li>
    }
}

#[component]
fn EmailSection() -> impl IntoView {
    let addresses = RwSignal::new(first_addresses());
    let is_adding = RwSignal::new(false);
    let draft = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let add = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let typed = draft.get_untracked();
        let problem = addresses.with_untracked(|addresses| new_email_problem_of(&typed, addresses));
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            return;
        }
        let email = typed.trim().to_lowercase();
        addresses.update(|addresses| {
            addresses.push(Address {
                email,
                is_primary: false,
                is_verified: false,
            });
        });
        draft.set(String::new());
        is_adding.set(false);
        toast::success("Check that inbox for a link", ToastOptions::new());
    };
    let change_draft = move |value: String| {
        draft.set(value);
        error.set(None);
    };
    let toggle = move |_: ev::MouseEvent| {
        draft.set(String::new());
        error.set(None);
        is_adding.update(|is_open| *is_open = !*is_open);
    };
    view! {
        <ul class="hairline-divide-y divide-border flex flex-col">
            <For
                each=move || addresses.get()
                key=|address| address.email.clone()
                let:address
            >
                <AddressRow email=address.email addresses=addresses />
            </For>
        </ul>
        <Fold open=is_adding>
            <form
                novalidate=true
                on:submit=add
                class="flex items-start gap-2 px-4 pt-3 sm:px-5"
            >
                <Field invalid=has_error class="min-w-0 flex-1 gap-0">
                    <Input
                        attr:r#type="email"
                        attr:aria-label="New email"
                        attr:placeholder="name@company.com"
                        value=draft
                        on_value_change=change_draft
                    />
                    <ErrorPresence error=error />
                </Field>
                <Button r#type="submit">"Add email"</Button>
            </form>
        </Fold>
        <div class="px-3 py-3 sm:px-4">
            <Button
                variant=ButtonVariant::Ghost
                attr:aria-expanded=move || is_adding.get().to_string()
                on_click=toggle
            >
                <Show
                    when=move || is_adding.get()
                    fallback=|| {
                        view! {
                            <PlusIcon />
                            "Add an email"
                        }
                    }
                >
                    <XIcon />
                    "Cancel"
                </Show>
            </Button>
        </div>
    }
}

#[component]
fn AccountSection() -> impl IntoView {
    let connected = RwSignal::new([true, true, false]);
    let rows = ACCOUNTS
        .into_iter()
        .enumerate()
        .map(move |(index, account)| {
            let is_connected = move || connected.with(|states| states[index]);
            let line = Signal::derive(move || account_line_of(account, is_connected()).to_string());
            let action = move || connect_action_of(is_connected());
            let label = move || format!("{} {}", action(), account.name);
            let toggle = move |_: ev::MouseEvent| {
                connected.update(|states| states[index] = !states[index]);
            };
            view! {
                <li class=ROW>
                    <BrandTile brand=account.brand />
                    <RowText title=account.name line=line />
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        class="rounded-md"
                        attr:aria-label=label
                        on_click=toggle
                    >
                        {action}
                    </Button>
                </li>
            }
        });
    view! {
        <ul class="hairline-divide-y divide-border flex flex-col">{rows.collect_view()}</ul>
        <p class="text-muted-foreground px-4 py-3 text-xs text-pretty sm:px-5">
            "A connected account lets you sign in without typing your email."
        </p>
    }
}

#[component]
pub fn AuthKit31() -> impl IntoView {
    let shown_name = RwSignal::new(FIRST_NAME.to_string());
    view! {
        <section aria-label="Your account" class=PANEL>
            <header class="flex items-center gap-3 px-4 pt-4 pb-3 sm:px-5">
                <Avatar seed=FIRST_NAME class="size-11" />
                <div class="flex min-w-0 flex-col">
                    <h2 class="truncate text-sm font-medium">{move || shown_name.get()}</h2>
                    <p class="text-muted-foreground truncate text-xs">"Member since March"</p>
                </div>
            </header>
            <Tabs default_value="profile">
                <TabsList variant=TabsListVariant::Underline class="px-2 sm:px-3">
                    <TabsTab value="profile">"Profile"</TabsTab>
                    <TabsTab value="emails">"Emails"</TabsTab>
                    <TabsTab value="accounts">"Accounts"</TabsTab>
                </TabsList>
                <TabsPanel value="profile" keep_mounted=true>
                    <ProfileSection shown_name=shown_name />
                </TabsPanel>
                <TabsPanel value="emails" keep_mounted=true>
                    <EmailSection />
                </TabsPanel>
                <TabsPanel value="accounts" keep_mounted=true>
                    <AccountSection />
                </TabsPanel>
            </Tabs>
        </section>
    }
}
