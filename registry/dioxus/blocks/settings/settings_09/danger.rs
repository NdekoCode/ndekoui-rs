use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowLeftRightIcon, CheckIcon, Trash2Icon};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};
use crate::components::ui::input::Input;

use super::CARD;
use super::model::{Danger, HEIRS, Organization};

const ROW: &str =
    "flex flex-col items-start gap-3 @lg:flex-row @lg:items-center @lg:justify-between";

const HEIR: &str = "focus-visible:ring-ring/25 flex cursor-pointer items-center gap-3 rounded-lg p-2.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn heir_look_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "bg-primary/10";
    }
    "bg-foreground/[0.03] hover:bg-foreground/[0.06]"
}

#[component]
fn TransferDialog(organization: Signal<Organization>) -> Element {
    let mut organization = organization;
    let is_open = organization.read().is_asking(Danger::Transfer);
    let heir = organization.read().heir;
    rsx! {
        Dialog {
            open: is_open,
            on_open_change: move |next: bool| {
                if !next {
                    organization.write().stop_asking();
                }
            },
            DialogContent { class: "max-w-sm",
                DialogHeader {
                    DialogTitle { "Choose the next owner" }
                    DialogDescription { "You stay in the organization as an admin." }
                }
                div { role: "group", aria_label: "Admins", class: "flex flex-col gap-1.5",
                    for (name, hint) in HEIRS {
                        button {
                            key: "{name}",
                            r#type: "button",
                            aria_pressed: "{heir == Some(name)}",
                            onclick: move |_| organization.write().heir = Some(name),
                            class: cn(&[HEIR, heir_look_of(heir == Some(name))]),
                            Avatar { seed: name, class: "size-8" }
                            span { class: "min-w-0 flex-1",
                                span { class: "block truncate text-[13px] font-medium", "{name}" }
                                span { class: "text-muted-foreground block text-xs", "{hint}" }
                            }
                            if heir == Some(name) {
                                CheckIcon { class: "text-primary-ink size-4" }
                            }
                        }
                    }
                }
                DialogFooter {
                    Button {
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| organization.write().stop_asking(),
                        "Cancel"
                    }
                    Button {
                        disabled: heir.is_none(),
                        onclick: move |_| organization.write().transfer(),
                        "Transfer ownership"
                    }
                }
            }
        }
    }
}

#[component]
fn DeleteDialog(organization: Signal<Organization>) -> Element {
    let mut organization = organization;
    let is_open = organization.read().is_asking(Danger::Delete);
    let name = organization.read().name();
    let typed = organization.read().typed.clone();
    let can_delete = organization.read().can_delete();
    rsx! {
        AlertDialog {
            open: is_open,
            on_open_change: move |next: bool| {
                if !next {
                    organization.write().stop_asking();
                }
            },
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "Delete {name}" }
                    AlertDialogDescription {
                        "Everyone loses access in 14 days. Until then you can change your mind. Type {name} to go on."
                    }
                }
                Input {
                    aria_label: "Type the name of the organization",
                    placeholder: name,
                    autocomplete: "off",
                    value: typed,
                    on_value_change: move |text: String| organization.write().typed = text,
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Keep it" }
                    AlertDialogAction {
                        variant: ButtonVariant::Destructive,
                        disabled: !can_delete,
                        onclick: move |_| organization.write().delete(),
                        Trash2Icon {}
                        "Delete organization"
                    }
                }
            }
        }
    }
}

#[component]
pub fn DangerZone(organization: Signal<Organization>) -> Element {
    let mut organization = organization;
    let is_deleting = organization.read().is_deleting;
    rsx! {
        section { class: cn(&[CARD, "flex flex-col gap-6 p-5"]),
            h2 { class: "text-sm font-medium", "Hard to undo" }
            div { class: ROW,
                div { class: "min-w-0",
                    p { class: "text-[13px] font-medium", "Give the organization to someone else" }
                    p { class: "text-muted-foreground text-xs", "Only an admin can become the owner." }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    class: "shrink-0",
                    disabled: is_deleting,
                    onclick: move |_| organization.write().ask(Danger::Transfer),
                    ArrowLeftRightIcon {}
                    "Transfer ownership"
                }
            }
            div { class: ROW,
                div { class: "min-w-0",
                    p { class: "text-[13px] font-medium", "Delete the organization" }
                    p { class: "text-muted-foreground text-xs", "Projects, files and members go away after 14 days." }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    class: "text-destructive-ink shrink-0",
                    disabled: is_deleting,
                    onclick: move |_| organization.write().ask(Danger::Delete),
                    Trash2Icon {}
                    "Delete organization"
                }
            }
            TransferDialog { organization }
            DeleteDialog { organization }
        }
    }
}
