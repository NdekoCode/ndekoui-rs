use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{KeyIcon, PlusIcon};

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

fn secret_view(secret: String, on_close: Callback<()>) -> impl IntoView {
    let copied_secret = secret.clone();
    view! {
        <DialogHeader>
            <DialogTitle>"Copy your key now"</DialogTitle>
            <DialogDescription>
                "It is shown once. If you lose it, revoke it and create another."
            </DialogDescription>
        </DialogHeader>
        <div
            role="status"
            class="bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1.5 pr-2 pl-3"
        >
            <span class="min-w-0 flex-1 text-[13px] font-medium break-all">{secret}</span>
            <CopyButton text=copied_secret label="Copy the key" />
        </div>
        <Button
            size=ButtonSize::Lg
            class="w-full"
            on_click=move |_: ev::MouseEvent| on_close.run(())
        >
            "I saved the key"
        </Button>
    }
}

#[component]
fn KeyForm(console: Console, #[prop(into)] on_close: Callback<()>) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let scope = RwSignal::new(KEY_SCOPES[0].to_string());
    let secret = RwSignal::new(None::<String>);

    let create = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let problem = name.with_untracked(|name| required_problem_of(name, "Name the key"));
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        let typed = name.get_untracked();
        let id = console.create_key(typed.trim(), &scope.get_untracked());
        secret.set(Some(secret_of(id)));
    };

    move || {
        if let Some(secret) = secret.get() {
            return secret_view(secret, on_close).into_any();
        }
        view! {
            <DialogHeader>
                <DialogTitle>"Create an API key"</DialogTitle>
                <DialogDescription>"Name it after the tool that will use it."</DialogDescription>
            </DialogHeader>
            <form
                data-auth-page="true"
                novalidate=true
                on:submit=create
                class="flex flex-col gap-4"
            >
                <TextField
                    label="Name"
                    placeholder="Label printer"
                    value=name
                    error=error
                />
                <ChoiceSelect
                    label="What the key can do"
                    options=&KEY_SCOPES
                    value=scope
                    on_change=move |next: String| scope.set(next)
                />
                <Button r#type="submit" size=ButtonSize::Lg class="w-full">
                    "Create key"
                </Button>
            </form>
        }
        .into_any()
    }
}

#[component]
fn KeyRow(console: Console, api_key: ApiKey) -> impl IntoView {
    let id = api_key.id;
    let tail = tail_of(id);
    let revoke_label = format!("Revoke {}", api_key.name);
    let line = format!("{}, {tail}. {}", api_key.scope, api_key.created);
    view! {
        <PanelRow
            lead=move || {
                view! {
                    <RowMark>
                        <KeyIcon class="size-4" />
                    </RowMark>
                }
            }
            title=api_key.name
            line=line
        >
            <Button
                variant=ButtonVariant::Outline
                attr:aria-label=revoke_label
                on_click=move |_: ev::MouseEvent| console.ask_about(Ask::RevokeKey(id))
            >
                "Revoke"
            </Button>
        </PanelRow>
    }
}

#[component]
pub fn KeysPage(console: Console) -> impl IntoView {
    let is_creating = RwSignal::new(false);
    let is_empty = Memo::new(move |_| console.keys.with(Vec::is_empty));
    let list = move || {
        if is_empty.get() {
            return view! {
                <EmptyState
                    title="No keys"
                    description="Create one when a tool needs to read or write your data."
                    icon=move || view! { <KeyIcon /> }
                />
            }
            .into_any();
        }
        view! {
            <RowPanel label="API keys">
                <For
                    each=move || console.keys.get()
                    key=|api_key| api_key.id
                    children=move |api_key| view! { <KeyRow console=console api_key=api_key /> }
                />
            </RowPanel>
        }
        .into_any()
    };
    view! {
        <div class="flex justify-end">
            <Button on_click=move |_: ev::MouseEvent| is_creating.set(true)>
                <PlusIcon />
                "Create a key"
            </Button>
        </div>
        {list}
        <Dialog open=is_creating on_open_change=move |next: bool| is_creating.set(next)>
            <DialogContent class="max-w-sm">
                <KeyForm console=console on_close=move |_: ()| is_creating.set(false) />
            </DialogContent>
        </Dialog>
    }
}
