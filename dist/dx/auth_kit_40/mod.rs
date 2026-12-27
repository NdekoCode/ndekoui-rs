use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{KeyIcon, PlusIcon, Trash2Icon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_40::parts::account_kit::{
    AccountPanel, ENTER, ICON_TILE, ROW, RowText,
};
use crate::components::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::auth_card::ErrorPresence;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::copy_button::CopyButton;
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::segments::{Segment, Segments};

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
fn SecretNote(created: NewSecret, on_done: EventHandler<()>) -> Element {
    rsx! {
        div { role: "status", class: cn(&["bg-success/10 mx-4 mb-4 flex flex-col gap-3 rounded-lg p-3 sm:mx-5", ENTER]),
            div { class: "flex flex-col gap-0.5",
                span { class: "font-medium", "{created.name} is ready" }
                span { class: "text-muted-foreground text-xs text-pretty",
                    "Copy the key now. We keep no readable copy, so it will not be shown again."
                }
            }
            div { class: "bg-card hairline-ring ring-border flex h-9 items-center gap-2 rounded-md ps-3 pe-1",
                code { class: "min-w-0 flex-1 truncate font-mono text-xs", "{created.secret}" }
                CopyButton { text: created.secret.clone(), label: "Copy the key" }
            }
            Button {
                variant: ButtonVariant::Outline,
                class: "self-start",
                onclick: move |_| on_done.call(()),
                "I saved it"
            }
        }
    }
}

#[component]
pub fn AuthKit40() -> Element {
    let mut keys = use_signal(first_keys);
    let mut is_creating = use_signal(|| false);
    let mut name = use_signal(String::new);
    let mut name_error = use_signal(|| None::<String>);
    let mut access = use_signal(|| READ.to_string());
    let mut created = use_signal(|| None::<NewSecret>);
    let mut target = use_signal(|| None::<ApiKey>);
    let mut is_asking = use_signal(|| false);
    let mut name_field = use_signal(|| None::<Rc<MountedData>>);
    let has_error = name_error.read().is_some();
    let list = keys();
    let is_empty = list.is_empty();
    use_effect(move || {
        if !is_creating() {
            return;
        }
        let Some(field) = name_field.peek().clone() else {
            return;
        };
        spawn(async move {
            let _ = field.set_focus(true).await;
        });
    });
    let create = move |event: FormEvent| {
        event.prevent_default();
        let problem = name_problem_of(&name.peek(), &keys.peek());
        let has_problem = problem.is_some();
        name_error.set(problem);
        if has_problem {
            return;
        }
        let id = next_id_of(&keys.peek());
        let key = new_key(id, name.peek().trim(), &access.peek());
        let secret = secret_of(&key);
        let key_name = key.name.clone();
        created.set(Some(NewSecret {
            name: key_name,
            secret,
        }));
        keys.write().insert(0, key);
        name.set(String::new());
        is_creating.set(false);
    };
    let cancel = move |_: MouseEvent| {
        name.set(String::new());
        name_error.set(None);
        is_creating.set(false);
    };
    let revoke = move |_: MouseEvent| {
        let Some(key) = target.peek().clone() else {
            return;
        };
        keys.write().retain(|listed| listed.id != key.id);
        is_asking.set(false);
        let is_new = created
            .peek()
            .as_ref()
            .is_some_and(|secret| secret.name == key.name);
        if is_new {
            created.set(None);
        }
        toast::success(format!("{} revoked", key.name), ToastOptions::new());
    };

    rsx! {
        AccountPanel {
            class: "max-w-2xl",
            title: "API keys",
            line: "A key acts in your name. Give each tool its own.",
            action: rsx! {
                if !is_creating() {
                    Button { class: ENTER, onclick: move |_| is_creating.set(true),
                        PlusIcon {}
                        "Create a key"
                    }
                }
            },
            Fold { open: is_creating(),
                form { novalidate: true, onsubmit: create, class: "bg-foreground/[0.03] mx-4 mb-4 flex flex-col gap-4 rounded-lg p-3 sm:mx-5",
                    Field { invalid: has_error, class: "gap-0",
                        FieldLabel { class: "mb-1.5", "What is it for" }
                        Input {
                            autocomplete: "off",
                            placeholder: "Nightly backup",
                            value: name(),
                            onmounted: move |event: MountedEvent| name_field.set(Some(event.data())),
                            on_value_change: move |value: String| {
                                name.set(value);
                                name_error.set(None);
                            },
                        }
                        ErrorPresence { error: name_error() }
                    }
                    div { class: "flex flex-wrap items-center justify-between gap-3",
                        Segments {
                            value: access(),
                            segments: access_segments(),
                            label: "Access",
                            on_value_change: move |value: String| access.set(value),
                        }
                        div { class: "flex gap-1.5",
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                onclick: cancel,
                                "Cancel"
                            }
                            Button { r#type: "submit", "Create key" }
                        }
                    }
                }
            }
            if let Some(secret) = created() {
                SecretNote { created: secret, on_done: move |_: ()| created.set(None) }
            }
            if is_empty {
                p { class: "bg-foreground/[0.03] text-muted-foreground mx-4 mb-4 rounded-lg px-4 py-8 text-center text-pretty sm:mx-5",
                    "No key yet. Nothing outside Halden can act in your name."
                }
            }
            ul { class: "hairline-divide-y divide-border flex flex-col pb-1",
                for key in list {
                    li { key: "{key.id}", class: cn(&[ROW, ENTER]),
                        span { class: ICON_TILE, KeyIcon {} }
                        RowText { title: key.name.clone(), line: key_line_of(&key) }
                        Badge { variant: BadgeVariant::Secondary, class: "hidden sm:inline-flex",
                            {access_label_of(&key.access)}
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            class: "text-muted-foreground",
                            aria_label: "Revoke {key.name}",
                            onclick: move |_| {
                                target.set(Some(key.clone()));
                                is_asking.set(true);
                            },
                            Trash2Icon { class: "size-4" }
                        }
                    }
                }
            }
            AlertDialog {
                open: is_asking(),
                on_open_change: move |is_open: bool| is_asking.set(is_open),
                AlertDialogContent {
                    if let Some(key) = target() {
                        AlertDialogHeader {
                            AlertDialogTitle { "Revoke {key.name}" }
                            AlertDialogDescription {
                                "Whatever uses it is refused from now on. A revoked key cannot be restored."
                            }
                        }
                        AlertDialogFooter {
                            AlertDialogCancel { "Keep the key" }
                            AlertDialogAction {
                                variant: ButtonVariant::Destructive,
                                onclick: revoke,
                                "Revoke key"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
