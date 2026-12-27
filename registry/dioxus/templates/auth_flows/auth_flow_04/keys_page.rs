use dioxus::prelude::*;
use ndekoui_dioxus::icons::{KeyIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::empty_state::EmptyState;

use super::choice_select::ChoiceSelect;
use super::console::Console;
use super::data::{ApiKey, Ask, KEY_SCOPES, secret_of, tail_of};
use super::panel::{PanelRow, RowMark, RowPanel};
use super::parts::{TextField, focus_problem};
use super::rules::required_problem_of;

#[component]
fn KeyForm(console: Console, on_close: EventHandler<()>) -> Element {
    let name = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut scope = use_signal(|| KEY_SCOPES[0].to_string());
    let mut secret = use_signal(|| None::<String>);

    let create = move |event: FormEvent| {
        event.prevent_default();
        let problem = required_problem_of(&name.peek(), "Name the key");
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        let id = console.create_key(name.peek().trim(), &scope.peek());
        secret.set(Some(secret_of(id)));
    };

    if let Some(secret) = secret() {
        return rsx! {
            DialogHeader {
                DialogTitle { "Copy your key now" }
                DialogDescription { "It is shown once. If you lose it, revoke it and create another." }
            }
            div { role: "status", class: "bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1.5 pr-2 pl-3",
                span { class: "min-w-0 flex-1 text-[13px] font-medium break-all", "{secret}" }
                CopyButton { text: secret.clone(), label: "Copy the key" }
            }
            Button {
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| on_close.call(()),
                "I saved the key"
            }
        };
    }

    rsx! {
        DialogHeader {
            DialogTitle { "Create an API key" }
            DialogDescription { "Name it after the tool that will use it." }
        }
        form {
            "data-auth-page": "true",
            novalidate: true,
            onsubmit: create,
            class: "flex flex-col gap-4",
            TextField {
                label: "Name",
                placeholder: "Label printer",
                value: name,
                error,
            }
            ChoiceSelect {
                label: "What the key can do",
                options: &KEY_SCOPES,
                value: scope(),
                on_change: move |next: String| scope.set(next),
            }
            Button { r#type: "submit", size: ButtonSize::Lg, class: "w-full", "Create key" }
        }
    }
}

#[component]
fn KeyRow(console: Console, api_key: ApiKey) -> Element {
    let id = api_key.id;
    rsx! {
        PanelRow {
            lead: rsx! {
                RowMark {
                    KeyIcon { class: "size-4" }
                }
            },
            title: api_key.name.clone(),
            line: "{api_key.scope}, {tail_of(id)}. {api_key.created}",
            Button {
                variant: ButtonVariant::Outline,
                aria_label: "Revoke {api_key.name}",
                onclick: move |_| console.ask_about(Ask::RevokeKey(id)),
                "Revoke"
            }
        }
    }
}

#[component]
pub fn KeysPage(console: Console) -> Element {
    let mut is_creating = use_signal(|| false);
    let keys = console.keys.cloned();
    rsx! {
        div { class: "flex justify-end",
            Button { onclick: move |_| is_creating.set(true),
                PlusIcon {}
                "Create a key"
            }
        }
        if keys.is_empty() {
            EmptyState {
                title: "No keys",
                description: "Create one when a tool needs to read or write your data.",
                icon: rsx! {
                    KeyIcon {}
                },
            }
        } else {
            RowPanel { label: "API keys",
                for api_key in keys {
                    KeyRow { key: "{api_key.id}", console, api_key }
                }
            }
        }
        Dialog {
            open: is_creating(),
            on_open_change: move |next: bool| is_creating.set(next),
            DialogContent { class: "max-w-sm",
                KeyForm { console, on_close: move |_| is_creating.set(false) }
            }
        }
    }
}
