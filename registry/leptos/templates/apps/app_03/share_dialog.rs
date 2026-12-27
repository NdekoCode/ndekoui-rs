use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;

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
fn InviteForm(store: Store, guests: Memo<Vec<String>>) -> impl IntoView {
    let email = RwSignal::new(String::new());
    let problem = RwSignal::new(None::<&'static str>);
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let typed = email.get_untracked();
        let found = guests.with_untracked(|guests| email_problem(&typed, guests));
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
    let alert = move || {
        let text = problem.get()?;
        Some(view! {
            <p role="alert" class="text-destructive-ink text-xs">
                {text}
            </p>
        })
    };
    view! {
        <form on:submit=submit novalidate=true class="flex flex-col gap-1.5">
            <div class="flex flex-col gap-2 sm:flex-row">
                <Input
                    attr:r#type="email"
                    attr:aria-label="Email address"
                    attr:aria-invalid=move || problem.get().is_some().to_string()
                    attr:placeholder="name@company.example"
                    class="min-w-0 sm:flex-1"
                    value=email
                    on_value_change=change
                    on:keydown=move |event: ev::KeyboardEvent| hold_typing(&event)
                />
                <Button r#type="submit">"Give access"</Button>
            </div>
            {alert}
        </form>
    }
}

fn guest_row(store: Store, email: String) -> impl IntoView {
    let label = format!("Remove the access of {email}");
    let shown = email.clone();
    let seed = email.clone();
    let remove = move |_: ev::MouseEvent| act(store, |recorder| recorder.uninvite(&email));
    view! {
        <li class="flex h-9 items-center gap-2.5 transition-opacity duration-150 starting:opacity-0">
            <Avatar seed=seed class="size-6" />
            <span class="min-w-0 flex-1 truncate text-[13px]">{shown}</span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=label
                on_click=remove
            >
                <XIcon />
            </Button>
        </li>
    }
}

#[component]
fn LinkAccess(store: Store) -> impl IntoView {
    let is_on = Memo::new(move |_| {
        store.with(|recorder| recorder.meeting().is_some_and(|meeting| meeting.is_link_on))
    });
    let link = Signal::derive(move || {
        let link = store.with(|recorder| recorder.meeting().map(|meeting| meeting.link()));
        link.unwrap_or_default()
    });
    let change = move |is_on: bool| act(store, |recorder| recorder.set_link(is_on));
    view! {
        <div class="bg-foreground/[0.04] flex flex-col gap-3 rounded-xl p-3">
            <label class="flex cursor-pointer items-center justify-between gap-3">
                <span class="flex flex-col">
                    <span class="text-[13px] font-medium">"Anyone with the link"</span>
                    <span class="text-muted-foreground text-xs">
                        "They can read, but not change anything."
                    </span>
                </span>
                <Switch
                    checked=is_on
                    attr:aria-label="Anyone with the link can read"
                    on_checked_change=change
                />
            </label>
            <Show when=move || is_on.get()>
                <div class="flex items-center gap-2 transition-opacity duration-150 starting:opacity-0">
                    <span class="bg-background text-muted-foreground min-w-0 flex-1 truncate rounded-md px-2.5 py-1.5 text-xs">
                        {move || link.get()}
                    </span>
                    <CopyButton text=link label="Copy the link" />
                </div>
            </Show>
        </div>
    }
}

#[component]
pub fn ShareDialog(store: Store) -> impl IntoView {
    let is_open = Memo::new(move |_| store.with(|recorder| recorder.is_sharing));
    let guests = Memo::new(move |_| {
        let guests =
            store.with(|recorder| recorder.meeting().map(|meeting| meeting.guests.clone()));
        guests.unwrap_or_default()
    });
    let people = move || {
        let people = count_of(guests.with(Vec::len), "person", Some("people"));
        format!("{people} with access")
    };
    let change = move |is_open: bool| act(store, |recorder| recorder.is_sharing = is_open);
    view! {
        <Dialog open=is_open on_open_change=change>
            <DialogContent class="sm:max-w-md">
                <div class="flex flex-col gap-5">
                    <DialogHeader>
                        <DialogTitle>"Share this meeting"</DialogTitle>
                        <DialogDescription>
                            "People you add can read the transcript, the summary and the actions."
                        </DialogDescription>
                    </DialogHeader>
                    <InviteForm store=store guests=guests />
                    <Show when=move || guests.with(|guests| !guests.is_empty())>
                        <section class="flex flex-col gap-1">
                            <h3 class="text-muted-foreground text-xs font-medium">{people}</h3>
                            <ul class="flex max-h-40 flex-col overflow-y-auto">
                                <For
                                    each=move || guests.get()
                                    key=|email| email.clone()
                                    children=move |email| guest_row(store, email)
                                />
                            </ul>
                        </section>
                    </Show>
                    <LinkAccess store=store />
                </div>
            </DialogContent>
        </Dialog>
    }
}
