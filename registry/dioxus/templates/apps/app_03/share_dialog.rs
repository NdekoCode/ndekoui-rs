use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::input::Input;
use crate::components::ui::switch::Switch;

use super::dom::hold_typing;
use super::model::email_problem;
use super::store::{Store, act};

#[component]
fn InviteForm(store: Store, guests: Vec<String>) -> Element {
    let mut email = use_signal(String::new);
    let mut problem = use_signal(|| None::<&'static str>);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let typed = email.peek().clone();
        let found = email_problem(&typed, &guests);
        problem.set(found);
        if found.is_none() {
            act(store, |recorder| recorder.invite(&typed));
            email.set(String::new());
        }
    };
    let change = move |text: String| {
        email.set(text);
        problem.set(None);
    };
    rsx! {
        form { onsubmit: submit, novalidate: true, class: "flex flex-col gap-1.5",
            div { class: "flex flex-col gap-2 sm:flex-row",
                Input {
                    r#type: "email",
                    aria_label: "Email address",
                    aria_invalid: "{problem().is_some()}",
                    placeholder: "name@company.example",
                    class: "min-w-0 sm:flex-1",
                    value: email(),
                    on_value_change: change,
                    onkeydown: move |event: KeyboardEvent| hold_typing(&event),
                }
                Button { r#type: "submit", "Give access" }
            }
            if let Some(text) = problem() {
                p { role: "alert", class: "text-destructive-ink text-xs", "{text}" }
            }
        }
    }
}

#[component]
fn GuestRow(store: Store, email: String) -> Element {
    let removed = email.clone();
    rsx! {
        li { class: "flex h-9 items-center gap-2.5 transition-opacity duration-150 starting:opacity-0",
            Avatar { seed: email.clone(), class: "size-6" }
            span { class: "min-w-0 flex-1 truncate text-[13px]", "{email}" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Remove the access of {email}",
                onclick: move |_| act(store, |recorder| recorder.uninvite(&removed)),
                XIcon {}
            }
        }
    }
}

#[component]
pub fn ShareDialog(store: Store) -> Element {
    let is_open = store.read().is_sharing;
    let meeting = store.read().meeting().cloned();
    let Some(meeting) = meeting else {
        return rsx! {};
    };
    let people = count_of(meeting.guests.len(), "person", Some("people"));
    let has_guests = !meeting.guests.is_empty();
    rsx! {
        Dialog {
            open: is_open,
            on_open_change: move |is_open: bool| act(store, |recorder| recorder.is_sharing = is_open),
            DialogContent { class: "sm:max-w-md",
                div { class: "flex flex-col gap-5",
                    DialogHeader {
                        DialogTitle { "Share this meeting" }
                        DialogDescription { "People you add can read the transcript, the summary and the actions." }
                    }
                    InviteForm { store, guests: meeting.guests.clone() }
                    if has_guests {
                        section { class: "flex flex-col gap-1",
                            h3 { class: "text-muted-foreground text-xs font-medium", "{people} with access" }
                            ul { class: "flex max-h-40 flex-col overflow-y-auto",
                                for email in meeting.guests.iter().cloned() {
                                    GuestRow { key: "{email}", store, email }
                                }
                            }
                        }
                    }
                    div { class: "bg-foreground/[0.04] flex flex-col gap-3 rounded-xl p-3",
                        label { class: "flex cursor-pointer items-center justify-between gap-3",
                            span { class: "flex flex-col",
                                span { class: "text-[13px] font-medium", "Anyone with the link" }
                                span { class: "text-muted-foreground text-xs", "They can read, but not change anything." }
                            }
                            Switch {
                                checked: meeting.is_link_on,
                                aria_label: "Anyone with the link can read",
                                on_checked_change: move |is_on: bool| act(store, |recorder| recorder.set_link(is_on)),
                            }
                        }
                        if meeting.is_link_on {
                            div { class: "flex items-center gap-2 transition-opacity duration-150 starting:opacity-0",
                                span { class: "bg-background text-muted-foreground min-w-0 flex-1 truncate rounded-md px-2.5 py-1.5 text-xs", {meeting.link()} }
                                CopyButton { text: meeting.link(), label: "Copy the link" }
                            }
                        }
                    }
                }
            }
        }
    }
}
