use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PlusIcon, XIcon};

use crate::components::ui::auth_card::{ErrorPresence, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::Field;
use crate::components::ui::input::Input;

use super::choice_select::ChoiceSelect;
use super::data::{INVITE_LIMIT, Invite, ROLES, Step, filled_count_of, invites_label_of};
use super::parts::StepTitle;
use super::session::Session;
use super::steps::BackButton;

const ROW: &str = "flex items-start gap-2 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-1.5 starting:opacity-0 motion-reduce:starting:translate-y-0";

fn invite_at(session: Session, id: usize) -> Invite {
    let found = session
        .invites
        .with(|invites| invites.iter().find(|invite| invite.id == id).cloned());
    found.unwrap_or_else(|| Invite::blank(id))
}

fn position_of(session: Session, id: usize) -> usize {
    let index = session
        .invites
        .with(|invites| invites.iter().position(|invite| invite.id == id));
    index.unwrap_or_default() + 1
}

#[component]
fn InviteRow(session: Session, id: usize) -> impl IntoView {
    let invite = Memo::new(move |_| invite_at(session, id));
    let position = Memo::new(move |_| position_of(session, id));
    let email = Signal::derive(move || invite.get().email);
    let role = Signal::derive(move || invite.get().role);
    let error = Signal::derive(move || invite.get().error);
    let has_error = Signal::derive(move || error.get().is_some());
    let is_alone = Signal::derive(move || session.invites.with(Vec::len) == 1);
    let role_label = Signal::derive(move || format!("Role of person {}", position.get()));
    let change_email = move |next: String| {
        session.change_invite(id, |invite| {
            invite.email = next;
            invite.error = None;
        });
    };
    let change_role = move |next: String| {
        session.change_invite(id, |invite| invite.role = next);
    };
    view! {
        <li class=ROW>
            <Field invalid=has_error class="min-w-0 flex-1 gap-0">
                <Input
                    attr:r#type="email"
                    attr:aria-label=move || format!("Email of person {}", position.get())
                    attr:autocomplete="off"
                    attr:placeholder="name@company.com"
                    value=email
                    on_value_change=change_email
                />
                <ErrorPresence error=error />
            </Field>
            <div class="w-28 shrink-0">
                <ChoiceSelect
                    label=role_label
                    options=&ROLES
                    value=role
                    on_change=change_role
                />
            </div>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label=move || format!("Remove person {}", position.get())
                disabled=is_alone
                on_click=move |_: ev::MouseEvent| session.remove_invite(id)
            >
                <XIcon />
            </Button>
        </li>
    }
}

#[component]
pub fn InviteStep(session: Session) -> impl IntoView {
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        session.save_invites();
    };
    let is_full = Signal::derive(move || session.invites.with(Vec::len) == INVITE_LIMIT);
    let submit_label = Signal::derive(move || {
        let filled_count = session.invites.with(|invites| filled_count_of(invites));
        invites_label_of(filled_count)
    });
    view! {
        <StepTitle title="Who works with you?" takes_focus=true>
            "They get an email when the workspace is ready."
        </StepTitle>
        <form novalidate=true on:submit=submit class="flex flex-col gap-5">
            <ul class="flex flex-col gap-3">
                <For
                    each=move || session.invites.get()
                    key=|invite| invite.id
                    children=move |invite| view! { <InviteRow session=session id=invite.id /> }
                />
            </ul>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    disabled=is_full
                    focusable_when_disabled=true
                    on_click=move |_: ev::MouseEvent| session.add_invite()
                >
                    <PlusIcon />
                    "Add a person"
                </Button>
                <p class="text-muted-foreground text-xs tabular-nums">
                    {format!("Up to {INVITE_LIMIT} for now")}
                </p>
            </div>
            <div class="flex gap-2">
                <BackButton session=session step=Step::Details />
                <SubmitButton
                    label=submit_label
                    working_label="Saving"
                    is_working=false
                    class="min-w-0 flex-1"
                />
            </div>
        </form>
    }
}
