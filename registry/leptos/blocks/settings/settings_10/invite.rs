use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MailIcon, MailPlusIcon, RefreshCwIcon, XIcon};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::model::{Invitation, Role, Team};

pub fn role_choices(roles: &[Role]) -> Vec<Choice> {
    let roles = roles.iter();
    let choices = roles.map(|role| Choice::new(role.label(), role.label()));
    choices.collect()
}

#[component]
pub fn InviteForm(team: RwSignal<Team>) -> impl IntoView {
    let email = Signal::derive(move || team.with(|team| team.email.clone()));
    let error = Signal::derive(move || team.with(|team| team.email_error.clone()));
    let has_error = Signal::derive(move || error.get().is_some());
    let role = Memo::new(move |_| team.with(|team| team.role));
    let role_label = Signal::derive(move || role.get().label().to_string());
    let choices = role_choices(&[Role::Admin, Role::Editor, Role::Viewer]);
    let change_role = Callback::new(move |label: String| {
        team.update(|team| team.role = Role::named(&label));
    });
    let invite = move |event: ev::SubmitEvent| {
        event.prevent_default();
        team.update(Team::invite);
    };
    view! {
        <form novalidate=true on:submit=invite class="flex flex-col gap-2">
            <div class="flex flex-col gap-2 @xl:flex-row @xl:items-start">
                <Field invalid=has_error class="min-w-0 flex-1 gap-0">
                    <FieldLabel class="sr-only">"Email to invite"</FieldLabel>
                    <Input
                        attr:r#type="email"
                        value=email
                        attr:placeholder="ana@studio.example"
                        attr:autocomplete="off"
                        on_value_change=move |text: String| {
                            team.update(|team| team.change_email(text));
                        }
                    />
                    <ErrorPresence error=error />
                </Field>
                <div class="flex gap-2">
                    <ChoiceMenu
                        label="Role"
                        value=role_label
                        choices=choices
                        on_change=change_role
                        class="w-28"
                    />
                    <Button r#type="submit" class="flex-1 @xl:flex-none">
                        <MailPlusIcon />
                        "Send invitation"
                    </Button>
                </div>
            </div>
            <p class="text-muted-foreground text-xs">
                {move || role.get().label()} ": " {move || role.get().hint()}
            </p>
        </form>
    }
}

#[component]
pub fn InvitationRow(invitation: Invitation, team: RwSignal<Team>) -> impl IntoView {
    let email = invitation.email.clone();
    let revoked = invitation.email.clone();
    let resend_label = format!("Send again to {}", invitation.email);
    let revoke_label = format!("Withdraw the invitation of {}", invitation.email);
    let expired = invitation.is_expired.then(|| {
        view! {
            <Badge variant=BadgeVariant::Warning class="hidden @lg:inline-flex">
                "Expired"
            </Badge>
        }
    });
    let expired_on_phone = invitation
        .is_expired
        .then(|| view! { <span class="@lg:hidden">"Expired, "</span> });
    view! {
        <li class="flex items-center gap-3 py-2.5 transition-[opacity,translate] duration-200 starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none">
            <span
                aria-hidden="true"
                class="bg-foreground/[0.05] text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-full"
            >
                <MailIcon class="size-4" />
            </span>
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] font-medium">{invitation.email}</p>
                <p class="text-muted-foreground truncate text-xs">
                    {expired_on_phone} {invitation.role.label()} ", " {invitation.sent}
                </p>
            </div>
            {expired}
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=resend_label
                on_click=move |_| team.update(|team| team.resend(&email))
            >
                <RefreshCwIcon />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=revoke_label
                on_click=move |_| team.update(|team| team.revoke(&revoked))
            >
                <XIcon />
            </Button>
        </li>
    }
}
