use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowLeftIcon, ChevronRightIcon, PlusIcon, UsersIcon};

use crate::components::ui::auth_card::SubmitButton;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::choices::{ChoiceChips, ColorChoice};
use super::data::{ADDRESS_HOST, INVITE_CODE, ORGANISATION, SIZES, Step, Way};
use super::parts::{PreviewNote, StepTitle, TextField};
use super::rules::slug_of;
use super::session::Session;

const WAY: &str = "bg-card hairline-ring ring-border hover:ring-foreground/20 focus-visible:ring-ring/25 group flex w-full cursor-pointer items-center gap-4 rounded-xl p-4 text-left outline-none transition-[box-shadow,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.99] motion-reduce:active:scale-100";

const WAY_MARK: &str =
    "keycap-3d text-primary-ink flex size-10 shrink-0 items-center justify-center rounded-lg";

fn address_line_of(name: &str) -> String {
    let slug = slug_of(name);
    if slug.is_empty() {
        return format!("Your address will end in {ADDRESS_HOST}");
    }
    format!("Your address will be {slug}.{ADDRESS_HOST}")
}

#[component]
pub fn BackButton(session: Session, step: Step) -> Element {
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Outline,
            size: ButtonSize::Lg,
            onclick: move |_| session.go_to(step),
            ArrowLeftIcon {}
            "Back"
        }
    }
}

#[component]
pub fn ChoiceStep(session: Session) -> Element {
    let takes_focus = *session.has_moved.peek();
    rsx! {
        StepTitle { title: "Where will you work?", takes_focus,
            "Start an organisation, or join one that already exists."
        }
        div { class: "flex flex-col gap-3",
            button { r#type: "button", class: WAY, onclick: move |_| session.start(Way::Create),
                span { "aria-hidden": "true", class: WAY_MARK,
                    PlusIcon { class: "size-4.5" }
                }
                span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    span { class: "text-sm font-medium", "Create an organisation" }
                    span { class: "text-muted-foreground text-[13px]", "You name it, invite people and pick a plan." }
                }
                ChevronRightIcon { class: "text-muted-foreground size-4" }
            }
            button { r#type: "button", class: WAY, onclick: move |_| session.start(Way::Join),
                span { "aria-hidden": "true", class: WAY_MARK,
                    UsersIcon { class: "size-4.5" }
                }
                span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    span { class: "text-sm font-medium", "Join with an invitation" }
                    span { class: "text-muted-foreground text-[13px]", "Someone sent you a code." }
                }
                ChevronRightIcon { class: "text-muted-foreground size-4" }
            }
        }
    }
}

#[component]
pub fn DetailsStep(session: Session) -> Element {
    rsx! {
        StepTitle { title: "Name your organisation", takes_focus: true, "Members see the name and the colour." }
        form {
            novalidate: true,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                session.save_details();
            },
            class: "flex flex-col gap-5",
            div { class: "flex flex-col gap-1.5",
                TextField {
                    label: "Organisation name",
                    autocomplete: "organization",
                    placeholder: "Quarry Lane Repairs",
                    value: session.name,
                    error: session.name_error,
                }
                p { class: "text-muted-foreground text-xs break-all", {address_line_of(&session.name.read())} }
            }
            ChoiceChips { label: "How many people?", options: &SIZES, value: session.size }
            ColorChoice { label: "Colour", value: session.color }
            div { class: "flex gap-2",
                BackButton { session, step: Step::Choice }
                SubmitButton {
                    label: "Continue",
                    working_label: "Saving",
                    is_working: false,
                    class: "min-w-0 flex-1",
                }
            }
        }
    }
}

#[component]
pub fn CodeStep(session: Session) -> Element {
    rsx! {
        StepTitle { title: "Enter your invitation code", takes_focus: true,
            "It is at the bottom of the email you received."
        }
        form {
            novalidate: true,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                session.check_invitation();
            },
            class: "flex flex-col gap-4",
            TextField {
                label: "Invitation code",
                placeholder: "ABC-0000",
                value: session.code,
                error: session.code_error,
                read_only: session.is_checking.cloned(),
            }
            PreviewNote { text: "The code in this preview is", secret: INVITE_CODE }
            div { class: "flex gap-2",
                BackButton { session, step: Step::Choice }
                SubmitButton {
                    label: "Find the organisation",
                    working_label: "Looking",
                    is_working: session.is_checking.cloned(),
                    class: "min-w-0 flex-1",
                }
            }
        }
    }
}

#[component]
pub fn OrganisationStep(session: Session) -> Element {
    rsx! {
        StepTitle { title: "Is this the right place?", takes_focus: true,
            "{ORGANISATION.invited_by} invited you as a member."
        }
        div { class: "bg-card hairline-ring ring-border flex items-center gap-4 rounded-xl p-4",
            CompanyMark { seed: ORGANISATION.name, size: CompanyMarkSize::Lg }
            div { class: "min-w-0 flex-1",
                p { class: "truncate text-sm font-medium", "{ORGANISATION.name}" }
                p { class: "text-muted-foreground truncate text-xs", "{ORGANISATION.line}" }
            }
            div { "aria-hidden": "true", class: "flex -space-x-2 max-sm:hidden",
                for member in ORGANISATION.members {
                    Avatar { key: "{member}", seed: member, class: "ring-card size-7 ring-2" }
                }
            }
        }
        div { class: "flex gap-2",
            BackButton { session, step: Step::Code }
            Button {
                size: ButtonSize::Lg,
                class: "min-w-0 flex-1",
                onclick: move |_| session.prepare(),
                "Join {ORGANISATION.name}"
            }
        }
    }
}
