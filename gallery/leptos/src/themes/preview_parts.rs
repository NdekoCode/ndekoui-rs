//! What the preview shows, as `preview-parts.tsx` draws it, its chart aside.

use leptos::prelude::*;
use ndekoui_leptos::use_id;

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
pub fn PreviewComposer() -> impl IntoView {
    let draft = RwSignal::new(DRAFT.to_string());
    let is_sending = RwSignal::new(false);
    let timer = use_timeouts();
    let current_draft = Signal::derive(move || Some(draft.get()));
    let change_draft = move |next: String| draft.set(next);
    let send = move || {
        timer.clear_all();
        is_sending.set(true);
        timer.schedule(move || is_sending.set(false), SEND_MS);
    };
    let stop = move || {
        timer.clear_all();
        is_sending.set(false);
    };
    view! {
        <PromptInput
            value=current_draft
            on_value_change=change_draft
            is_loading=is_sending
            on_submit=send
            class="w-full"
        >
            <PromptInputTextarea attr:aria-label="Message" attr:placeholder="Ask anything" />
            <PromptInputActions class="justify-between gap-2 pt-1">
                <span class="text-muted-foreground ps-2 text-xs">"Enter to send"</span>
                <PromptInputSubmit on_stop=stop />
            </PromptInputActions>
        </PromptInput>
    }
}

#[component]
pub fn PreviewButtons() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <Button>"Primary"</Button>
            <Button variant=ButtonVariant::Secondary>"Secondary"</Button>
            <Button variant=ButtonVariant::Outline>"Outline"</Button>
            <Button variant=ButtonVariant::Destructive>"Destructive"</Button>
        </div>
    }
}

#[component]
pub fn PreviewSwitch() -> impl IntoView {
    let id = use_id();
    let switch_id = id.clone();
    view! {
        <div class="flex items-center gap-2">
            <Switch id=switch_id default_checked=true />
            <Label attr:r#for=id>"Email alerts"</Label>
        </div>
    }
}

fn member_of(name: &'static str) -> impl IntoView {
    view! {
        <Avatar
            seed=name
            attr:role="img"
            attr:aria-label=name
            class="ring-background size-8 ring-2"
        />
    }
}

#[component]
fn PreviewPeople() -> impl IntoView {
    let members = MEMBERS.into_iter().map(member_of);
    let members = members.collect_view();
    view! {
        <div class="flex items-center gap-3">
            <div class="flex -space-x-2">{members}</div>
            <p class="text-muted-foreground text-xs">"and 3 others"</p>
        </div>
    }
}

#[component]
fn PreviewBadges() -> impl IntoView {
    view! {
        <div class="flex flex-wrap gap-1.5">
            <Badge>"Brand"</Badge>
            <Badge variant=BadgeVariant::Success>"Active"</Badge>
            <Badge variant=BadgeVariant::Warning>"Pending"</Badge>
            <Badge variant=BadgeVariant::Info>"Info"</Badge>
            <Badge variant=BadgeVariant::Destructive>"Failed"</Badge>
        </div>
    }
}

#[component]
fn PreviewField() -> impl IntoView {
    view! {
        <Field>
            <FieldLabel>"Project name"</FieldLabel>
            <Input attr:placeholder="Untitled project" />
        </Field>
    }
}

#[component]
pub fn PreviewSide() -> impl IntoView {
    view! {
        <div class="flex flex-col justify-between gap-4">
            <PreviewPeople />
            <PreviewBadges />
            <PreviewField />
        </div>
    }
}
