//! The command menu's demo, as `app/kit/_demos/overlays-live.tsx` draws it
//! in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CommandIcon, FolderIcon, InboxIcon, PlusIcon, SettingsIcon, UserRoundPlusIcon,
};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::command::{
    Command, CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandSeparator, CommandShortcut,
};

/// The demo's commands, which `on_run` runs.
#[component]
fn CommandEntries(
    /// Runs when a command is chosen.
    #[prop(into, optional)]
    on_run: Option<Callback<String>>,
) -> impl IntoView {
    view! {
        <CommandList>
            <CommandEmpty>"No command matches your search."</CommandEmpty>
            <CommandGroup heading="Tasks">
                <CommandItem nostrip:on_select=on_run>
                    <PlusIcon />
                    "Create task"
                    <CommandShortcut>"C"</CommandShortcut>
                </CommandItem>
                <CommandItem nostrip:on_select=on_run>
                    <UserRoundPlusIcon />
                    "Assign to me"
                    <CommandShortcut>"I"</CommandShortcut>
                </CommandItem>
            </CommandGroup>
            <CommandSeparator />
            <CommandGroup heading="Go to">
                <CommandItem nostrip:on_select=on_run>
                    <InboxIcon />
                    "Inbox"
                </CommandItem>
                <CommandItem nostrip:on_select=on_run>
                    <FolderIcon />
                    "Projects"
                </CommandItem>
                <CommandItem nostrip:on_select=on_run>
                    <SettingsIcon />
                    "Settings"
                </CommandItem>
            </CommandGroup>
        </CommandList>
    }
}

/// A command menu in the page, and the same commands in a palette.
#[component]
pub fn CommandDemo() -> impl IntoView {
    let is_palette_open = RwSignal::new(false);
    let open_palette = Callback::new(move |_| is_palette_open.set(true));
    let close_palette = Callback::new(move |_: String| is_palette_open.set(false));
    let change_open = Callback::new(move |open: bool| is_palette_open.set(open));
    view! {
        <div class="flex w-full flex-col items-center gap-4">
            <Command class="hairline-ring ring-border w-full max-w-sm shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                <CommandInput placeholder="Search commands" />
                <CommandEntries />
            </Command>
            <Button variant=ButtonVariant::Outline on_click=open_palette>
                <CommandIcon />
                "Open the palette"
            </Button>
            <CommandDialog open=is_palette_open on_open_change=change_open>
                <CommandInput placeholder="Type a command or search" />
                <CommandEntries on_run=close_palette />
            </CommandDialog>
        </div>
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <CommandDemo /> }.into_any()
}
