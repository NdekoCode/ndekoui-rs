use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, PlusIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::recipes::{CONTROL_RECIPE, ControlSize};
use crate::components::ui::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList, CommandSeparator,
};
use crate::components::ui::label::Label;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::ui::selected_mark::SelectedMark;

/// An organization the field can pick.
#[derive(Clone, Copy, PartialEq)]
struct Organization {
    value: &'static str,
    label: &'static str,
}

const ORGANIZATIONS: [Organization; 2] = [
    Organization {
        value: "lumen",
        label: "Lumen Labs",
    },
    Organization {
        value: "kivu",
        label: "Kivu Studio",
    },
];

const TRIGGER: &str = "flex cursor-pointer items-center justify-between gap-2 text-left";
const TRIGGER_OPEN: &str = "data-popup-open:border-foreground/30";

fn label_of(value: &str) -> &'static str {
    let found = ORGANIZATIONS
        .iter()
        .find(|organization| organization.value == value);
    let Some(organization) = found else {
        return "Pick an organization";
    };
    organization.label
}

/// An organization picker: a searchable list in a popover, with a
/// "New organization" command that stays whatever the search.
#[component]
pub fn Select42() -> Element {
    let id = use_id();
    let mut is_open = use_signal(|| false);
    let mut value = use_signal(|| "lumen");
    let trigger_class = cn(&[
        CONTROL_RECIPE,
        ControlSize::Default.class(),
        TRIGGER,
        TRIGGER_OPEN,
    ]);
    let current = value();
    let current_label = label_of(current);
    let change_open = move |(next, _reason): (bool, OpenChangeReason)| {
        is_open.set(next);
    };
    let start_new_organization = move |_: String| {
        is_open.set(false);
    };
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-1.5",
            Label { r#for: "{id}", "Organization" }
            Popover { open: is_open(), on_open_change: change_open,
                PopoverTrigger { id: id.clone(), class: trigger_class,
                    span { class: "flex-1 truncate", "{current_label}" }
                    ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
                }
                PopoverContent { align: Align::Start, class: "w-(--anchor-width) p-0",
                    Command {
                        CommandInput { placeholder: "Find an organization" }
                        CommandList {
                            CommandEmpty { "No organization matches your search." }
                            CommandGroup {
                                for organization in ORGANIZATIONS {
                                    CommandItem {
                                        key: "{organization.value}",
                                        value: organization.label,
                                        on_select: move |_: String| {
                                            value.set(organization.value);
                                            is_open.set(false);
                                        },
                                        span { class: "truncate", "{organization.label}" }
                                        if organization.value == current {
                                            SelectedMark {
                                                label: "Selected",
                                                class: "ms-auto",
                                            }
                                        }
                                    }
                                }
                            }
                            CommandSeparator { always_render: true }
                            CommandGroup { force_mount: true,
                                CommandItem {
                                    force_mount: true,
                                    value: "new-organization",
                                    on_select: start_new_organization,
                                    PlusIcon {}
                                    "New organization"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
