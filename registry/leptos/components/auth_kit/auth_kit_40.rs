use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{KeyIcon, PlusIcon, Trash2Icon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::{
    AccountPanel, ENTER, ICON_TILE, ROW, RowText,
};
use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

const READ: &str = "read";

const WRITE: &str = "write";

const ENDINGS: [&str; 4] = ["t4wq", "m8zc", "r2hn", "v6kd"];

const SECRET_MIDDLE: &str = "Lk8sPz3VbQn5TyXa";

#[derive(Clone, PartialEq, Eq)]
struct ApiKey {
    id: usize,
    name: String,
    ending: &'static str,
    access: String,
    used: &'static str,
}

#[derive(Clone, PartialEq, Eq)]
struct NewSecret {
    name: String,
    secret: String,
}

fn first_keys() -> Vec<ApiKey> {
    vec![
        ApiKey {
            id: 1,
            name: "Website build".to_string(),
            ending: "9fbe",
            access: READ.to_string(),
            used: "Last used 4 minutes ago",
        },
        ApiKey {
            id: 2,
            name: "Invoice export to the accounting tool".to_string(),
            ending: "k3ud",
            access: WRITE.to_string(),
            used: "Last used on 28 November",
        },
    ]
}

fn access_segments() -> Vec<Segment> {
    vec![
        Segment::new(READ, "Read"),
        Segment::new(WRITE, "Read and write"),
    ]
}

fn access_label_of(access: &str) -> &'static str {
    if access == WRITE {
        return "Read and write";
    }
    "Read"
}

fn key_line_of(key: &ApiKey) -> String {
    format!("hal_••••{}. {}", key.ending, key.used)
}

fn next_id_of(keys: &[ApiKey]) -> usize {
    let highest = keys.iter().map(|key| key.id).max();
    highest.unwrap_or_default() + 1
}

fn new_key(id: usize, name: &str, access: &str) -> ApiKey {
    ApiKey {
        id,
        name: name.to_string(),
        ending: ENDINGS[id % ENDINGS.len()],
        access: access.to_string(),
        used: "Never used",
    }
}

fn secret_of(key: &ApiKey) -> String {
    format!("hal_{SECRET_MIDDLE}{}", key.ending)
}

fn name_problem_of(name: &str, keys: &[ApiKey]) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Some("Name it after what will use it".to_string());
    }
    let is_taken = keys
        .iter()
        .any(|key| key.name.eq_ignore_ascii_case(trimmed));
    if is_taken {
        return Some("Another key already has this name".to_string());
    }
    None
}

#[component]
fn SecretNote(created: NewSecret, #[prop(into)] on_done: Callback<()>) -> impl IntoView {
    view! {
        <div
            role="status"
            class=cn(
                &["bg-success/10 mx-4 mb-4 flex flex-col gap-3 rounded-lg p-3 sm:mx-5", ENTER],
            )
        >
            <div class="flex flex-col gap-0.5">
                <span class="font-medium">{created.name} " is ready"</span>
                <span class="text-muted-foreground text-xs text-pretty">
                    "Copy the key now. We keep no readable copy, so it will not be shown again."
                </span>
            </div>
            <div class="bg-card hairline-ring ring-border flex h-9 items-center gap-2 rounded-md ps-3 pe-1">
                <code class="min-w-0 flex-1 truncate font-mono text-xs">
                    {created.secret.clone()}
                </code>
                <CopyButton text=created.secret label="Copy the key" />
            </div>
            <Button
                variant=ButtonVariant::Outline
                class="self-start"
                on_click=move |_| on_done.run(())
            >
                "I saved it"
            </Button>
        </div>
    }
}

#[component]
fn KeyRow(api_key: ApiKey, on_revoke: Callback<ApiKey>) -> impl IntoView {
    let name = api_key.name.clone();
    let line = key_line_of(&api_key);
    let access = access_label_of(&api_key.access);
    let label = format!("Revoke {name}");
    let revoked = StoredValue::new(api_key);
    view! {
        <li class=cn(&[ROW, ENTER])>
            <span class=ICON_TILE>
                <KeyIcon />
            </span>
            <RowText title=name line=line />
            <Badge variant=BadgeVariant::Secondary class="hidden sm:inline-flex">
                {access}
            </Badge>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="text-muted-foreground"
                attr:aria-label=label
                on_click=move |_| on_revoke.run(revoked.get_value())
            >
                <Trash2Icon class="size-4" />
            </Button>
        </li>
    }
}

#[component]
pub fn AuthKit40() -> impl IntoView {
    let keys = RwSignal::new(first_keys());
    let is_creating = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(None::<String>);
    let access = RwSignal::new(READ.to_string());
    let created = RwSignal::new(None::<NewSecret>);
    let target = RwSignal::new(None::<ApiKey>);
    let is_asking = RwSignal::new(false);
    let name_field = NodeRef::<leptos::html::Input>::new();
    let focus_name = move || {
        let Some(input) = name_field.get_untracked() else {
            return;
        };
        let _ = input.focus();
    };
    Effect::new(move |_| {
        if is_creating.get() {
            request_animation_frame(focus_name);
        }
    });
    let has_error = Signal::derive(move || name_error.with(Option::is_some));
    let is_empty = move || keys.with(Vec::is_empty);
    let create = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let typed = name.get_untracked();
        let problem = keys.with_untracked(|keys| name_problem_of(&typed, keys));
        let has_problem = problem.is_some();
        name_error.set(problem);
        if has_problem {
            return;
        }
        let id = keys.with_untracked(|keys| next_id_of(keys));
        let key = new_key(id, typed.trim(), &access.get_untracked());
        let secret = secret_of(&key);
        let key_name = key.name.clone();
        created.set(Some(NewSecret {
            name: key_name,
            secret,
        }));
        keys.update(|keys| keys.insert(0, key));
        name.set(String::new());
        is_creating.set(false);
    };
    let revoke = move |_: ev::MouseEvent| {
        let Some(key) = target.get_untracked() else {
            return;
        };
        keys.update(|keys| keys.retain(|listed| listed.id != key.id));
        is_asking.set(false);
        let is_new = created.with_untracked(|created| {
            created
                .as_ref()
                .is_some_and(|secret| secret.name == key.name)
        });
        if is_new {
            created.set(None);
        }
        toast::success(format!("{} revoked", key.name), ToastOptions::new());
    };
    let ask = Callback::new(move |key: ApiKey| {
        target.set(Some(key));
        is_asking.set(true);
    });
    let change_name = move |value: String| {
        name.set(value);
        name_error.set(None);
    };
    let change_access = move |value: String| access.set(value);
    let change_asking = move |is_open: bool| is_asking.set(is_open);
    let start = move |_: ev::MouseEvent| is_creating.set(true);
    let cancel = move |_: ev::MouseEvent| {
        name.set(String::new());
        name_error.set(None);
        is_creating.set(false);
    };
    let secret_note = move || {
        let secret = created.get()?;
        let forget = move |()| created.set(None);
        Some(view! { <SecretNote created=secret on_done=forget /> })
    };
    let question = move || {
        let key = target.get()?;
        let question = view! {
            <AlertDialogHeader>
                <AlertDialogTitle>"Revoke " {key.name}</AlertDialogTitle>
                <AlertDialogDescription>
                    "Whatever uses it is refused from now on. A revoked key cannot be restored."
                </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>"Keep the key"</AlertDialogCancel>
                <AlertDialogAction variant=ButtonVariant::Destructive on_click=revoke>
                    "Revoke key"
                </AlertDialogAction>
            </AlertDialogFooter>
        };
        Some(question)
    };

    view! {
        <AccountPanel
            class="max-w-2xl"
            title="API keys"
            line="A key acts in your name. Give each tool its own."
            action=move || {
                view! {
                    <Show when=move || !is_creating.get()>
                        <Button class=ENTER on_click=start>
                            <PlusIcon />
                            "Create a key"
                        </Button>
                    </Show>
                }
            }
        >
            <Fold open=is_creating>
                <form
                    novalidate=true
                    on:submit=create
                    class="bg-foreground/[0.03] mx-4 mb-4 flex flex-col gap-4 rounded-lg p-3 sm:mx-5"
                >
                    <Field invalid=has_error class="gap-0">
                        <FieldLabel class="mb-1.5">"What is it for"</FieldLabel>
                        <Input
                            node_ref=name_field
                            attr:autocomplete="off"
                            attr:placeholder="Nightly backup"
                            value=name
                            on_value_change=change_name
                        />
                        <ErrorPresence error=name_error />
                    </Field>
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <Segments
                            value=access
                            segments=access_segments()
                            label="Access"
                            on_value_change=change_access
                        />
                        <div class="flex gap-1.5">
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Ghost
                                on_click=cancel
                            >
                                "Cancel"
                            </Button>
                            <Button r#type="submit">"Create key"</Button>
                        </div>
                    </div>
                </form>
            </Fold>
            {secret_note}
            <Show when=is_empty>
                <p class="bg-foreground/[0.03] text-muted-foreground mx-4 mb-4 rounded-lg px-4 py-8 text-center text-pretty sm:mx-5">
                    "No key yet. Nothing outside Halden can act in your name."
                </p>
            </Show>
            <ul class="hairline-divide-y divide-border flex flex-col pb-1">
                <For each=move || keys.get() key=|key| key.id let:row>
                    <KeyRow api_key=row on_revoke=ask />
                </For>
            </ul>
            <AlertDialog open=is_asking on_open_change=change_asking>
                <AlertDialogContent>{question}</AlertDialogContent>
            </AlertDialog>
        </AccountPanel>
    }
}
