//! What the preview shows, as `preview-parts.tsx` draws it, its chart aside.

use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_prompt_input::{
    PromptInput, PromptInputActions, PromptInputSubmit, PromptInputTextarea,
};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

const DRAFT: &str = "Summarise what shipped this week and who needs a reply.";

const SEND_MS: u64 = 1400;

const MEMBERS: [&str; 4] = ["Amani Kabongo", "Grace Mbuyi", "Joel Mukendi", "Lea Mwamba"];

#[component]
pub fn PreviewComposer() -> Element {
    let mut draft = use_signal(|| DRAFT.to_string());
    let mut is_sending = use_signal(|| false);
    let timer = use_timeouts();
    let change_draft = move |next: String| draft.set(next);
    let send = move |()| {
        timer.clear_all();
        is_sending.set(true);
        timer.schedule(move || is_sending.set(false), SEND_MS);
    };
    let stop = move |()| {
        timer.clear_all();
        is_sending.set(false);
    };
    rsx! {
        PromptInput {
            value: draft(),
            on_value_change: change_draft,
            is_loading: is_sending(),
            on_submit: send,
            class: "w-full",
            PromptInputTextarea { aria_label: "Message", placeholder: "Ask anything" }
            PromptInputActions { class: "justify-between gap-2 pt-1",
                span { class: "text-muted-foreground ps-2 text-xs", "Enter to send" }
                PromptInputSubmit { on_stop: stop }
            }
        }
    }
}

#[component]
pub fn PreviewButtons() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            Button { "Primary" }
            Button { variant: ButtonVariant::Secondary, "Secondary" }
            Button { variant: ButtonVariant::Outline, "Outline" }
            Button { variant: ButtonVariant::Destructive, "Destructive" }
        }
    }
}

#[component]
pub fn PreviewSwitch() -> Element {
    let id = use_id();
    rsx! {
        div { class: "flex items-center gap-2",
            Switch { id: id.clone(), default_checked: true }
            Label { r#for: id, "Email alerts" }
        }
    }
}

#[component]
fn PreviewPeople() -> Element {
    rsx! {
        div { class: "flex items-center gap-3",
            div { class: "flex -space-x-2",
                for name in MEMBERS {
                    Avatar {
                        key: "{name}",
                        seed: name,
                        role: "img",
                        "aria-label": name,
                        class: "ring-background size-8 ring-2",
                    }
                }
            }
            p { class: "text-muted-foreground text-xs", "and 3 others" }
        }
    }
}

#[component]
fn PreviewBadges() -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-1.5",
            Badge { "Brand" }
            Badge { variant: BadgeVariant::Success, "Active" }
            Badge { variant: BadgeVariant::Warning, "Pending" }
            Badge { variant: BadgeVariant::Info, "Info" }
            Badge { variant: BadgeVariant::Destructive, "Failed" }
        }
    }
}

#[component]
fn PreviewField() -> Element {
    rsx! {
        Field {
            FieldLabel { "Project name" }
            Input { placeholder: "Untitled project" }
        }
    }
}

#[component]
pub fn PreviewSide() -> Element {
    rsx! {
        div { class: "flex flex-col justify-between gap-4",
            PreviewPeople {}
            PreviewBadges {}
            PreviewField {}
        }
    }
}
