use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlusIcon, XIcon};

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

#[component]
fn InviteRow(session: Session, invite: Invite, position: usize, can_remove: bool) -> Element {
    let id = invite.id;
    let has_error = invite.error.is_some();
    rsx! {
        li { class: ROW,
            Field { invalid: has_error, class: "min-w-0 flex-1 gap-0",
                Input {
                    r#type: "email",
                    aria_label: "Email of person {position}",
                    autocomplete: "off",
                    placeholder: "name@company.com",
                    value: invite.email.clone(),
                    on_value_change: move |next: String| {
                        session
                            .change_invite(
                                id,
                                |invite| {
                                    invite.email = next;
                                    invite.error = None;
                                },
                            );
                    },
                }
                ErrorPresence { error: invite.error.clone() }
            }
            div { class: "w-28 shrink-0",
                ChoiceSelect {
                    label: "Role of person {position}",
                    options: &ROLES,
                    value: invite.role.clone(),
                    on_change: move |next: String| {
                        session.change_invite(id, |invite| invite.role = next);
                    },
                }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                aria_label: "Remove person {position}",
                disabled: !can_remove,
                onclick: move |_| session.remove_invite(id),
                XIcon {}
            }
        }
    }
}

#[component]
pub fn InviteStep(session: Session) -> Element {
    let invites = session.invites.cloned();
    let row_count = invites.len();
    let is_full = row_count == INVITE_LIMIT;
    let filled_count = filled_count_of(&invites);
    rsx! {
        StepTitle { title: "Who works with you?", takes_focus: true,
            "They get an email when the workspace is ready."
        }
        form {
            novalidate: true,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                session.save_invites();
            },
            class: "flex flex-col gap-5",
            ul { class: "flex flex-col gap-3",
                for (index , invite) in invites.into_iter().enumerate() {
                    InviteRow {
                        key: "{invite.id}",
                        session,
                        invite,
                        position: index + 1,
                        can_remove: row_count > 1,
                    }
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    disabled: is_full,
                    focusable_when_disabled: true,
                    onclick: move |_| session.add_invite(),
                    PlusIcon {}
                    "Add a person"
                }
                p { class: "text-muted-foreground text-xs tabular-nums", "Up to {INVITE_LIMIT} for now" }
            }
            div { class: "flex gap-2",
                BackButton { session, step: Step::Details }
                SubmitButton {
                    label: invites_label_of(filled_count),
                    working_label: "Saving",
                    is_working: false,
                    class: "min-w-0 flex-1",
                }
            }
        }
    }
}
