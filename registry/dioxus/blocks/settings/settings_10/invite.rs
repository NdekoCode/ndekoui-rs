use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MailIcon, MailPlusIcon, RefreshCwIcon, XIcon};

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
pub fn InviteForm(team: Signal<Team>) -> Element {
    let mut team = team;
    let email = team.read().email.clone();
    let error = team.read().email_error.clone();
    let role = team.read().role;
    let invite = move |event: FormEvent| {
        event.prevent_default();
        team.write().invite();
    };
    rsx! {
        form { novalidate: true, onsubmit: invite, class: "flex flex-col gap-2",
            div { class: "flex flex-col gap-2 @xl:flex-row @xl:items-start",
                Field { invalid: error.is_some(), class: "min-w-0 flex-1 gap-0",
                    FieldLabel { class: "sr-only", "Email to invite" }
                    Input {
                        r#type: "email",
                        value: email,
                        placeholder: "ana@studio.example",
                        autocomplete: "off",
                        on_value_change: move |text: String| team.write().change_email(text),
                    }
                    ErrorPresence { error }
                }
                div { class: "flex gap-2",
                    ChoiceMenu {
                        label: "Role",
                        value: role.label(),
                        choices: role_choices(&[Role::Admin, Role::Editor, Role::Viewer]),
                        on_change: move |label: String| team.write().role = Role::named(&label),
                        class: "w-28",
                    }
                    Button { r#type: "submit", class: "flex-1 @xl:flex-none",
                        MailPlusIcon {}
                        "Send invitation"
                    }
                }
            }
            p { class: "text-muted-foreground text-xs", "{role.label()}: {role.hint()}" }
        }
    }
}

#[component]
pub fn InvitationRow(invitation: Invitation, team: Signal<Team>) -> Element {
    let mut team = team;
    let email = invitation.email.clone();
    let revoked = invitation.email.clone();
    let shown = invitation.email.clone();
    rsx! {
        li { class: "flex items-center gap-3 py-2.5 transition-[opacity,translate] duration-200 starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none",
            span { "aria-hidden": "true", class: "bg-foreground/[0.05] text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-full",
                MailIcon { class: "size-4" }
            }
            div { class: "min-w-0 flex-1",
                p { class: "truncate text-[13px] font-medium", "{shown}" }
                p { class: "text-muted-foreground truncate text-xs",
                    if invitation.is_expired {
                        span { class: "@lg:hidden", "Expired, " }
                    }
                    "{invitation.role.label()}, {invitation.sent}"
                }
            }
            if invitation.is_expired {
                Badge { variant: BadgeVariant::Warning, class: "hidden @lg:inline-flex", "Expired" }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Send again to {shown}",
                onclick: move |_| team.write().resend(&email),
                RefreshCwIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Withdraw the invitation of {shown}",
                onclick: move |_| team.write().revoke(&revoked),
                XIcon {}
            }
        }
    }
}
