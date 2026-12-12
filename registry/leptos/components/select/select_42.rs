use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, PlusIcon};
use ndekoui_leptos::{cn, use_id};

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
#[derive(Clone, Copy)]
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
pub fn Select42() -> impl IntoView {
    let id = use_id();
    let is_open = RwSignal::new(false);
    let value = RwSignal::new("lumen");
    let trigger_class = cn(&[
        CONTROL_RECIPE,
        ControlSize::Default.class(),
        TRIGGER,
        TRIGGER_OPEN,
    ]);
    let change_open = Callback::new(move |(next, _reason): (bool, OpenChangeReason)| {
        is_open.set(next);
    });
    let start_new_organization = Callback::new(move |_: String| {
        is_open.set(false);
    });
    let items = move || {
        ORGANIZATIONS
            .into_iter()
            .map(|organization| {
                let choice = organization.value;
                let is_selected = move || value.get() == choice;
                let select_organization = Callback::new(move |_: String| {
                    value.set(choice);
                    is_open.set(false);
                });
                view! {
                    <CommandItem value=organization.label on_select=select_organization>
                        <span class="truncate">{organization.label}</span>
                        <Show when=is_selected>
                            <SelectedMark label="Selected" class="ms-auto" />
                        </Show>
                    </CommandItem>
                }
            })
            .collect_view()
    };
    let current_label = move || label_of(value.get());
    view! {
        <div class="flex w-full max-w-xs flex-col gap-1.5">
            <Label attr:r#for=id.clone()>"Organization"</Label>
            <Popover open=is_open on_open_change=change_open>
                <PopoverTrigger id=id.clone() class=trigger_class>
                    <span class="flex-1 truncate">{current_label}</span>
                    <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
                </PopoverTrigger>
                <PopoverContent align=Align::Start class="w-(--anchor-width) p-0">
                    <Command>
                        <CommandInput placeholder="Find an organization" />
                        <CommandList>
                            <CommandEmpty>"No organization matches your search."</CommandEmpty>
                            <CommandGroup>{items}</CommandGroup>
                            <CommandSeparator always_render=true />
                            <CommandGroup force_mount=true>
                                <CommandItem
                                    force_mount=true
                                    value="new-organization"
                                    on_select=start_new_organization
                                >
                                    <PlusIcon />
                                    "New organization"
                                </CommandItem>
                            </CommandGroup>
                        </CommandList>
                    </Command>
                </PopoverContent>
            </Popover>
        </div>
    }
}
