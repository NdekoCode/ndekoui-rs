use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ArrowUpRightIcon, CircleFadingPlusIcon, FileInputIcon, FolderPlusIcon, Icon, IconProps,
    SearchIcon,
};

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandSeparator, CommandShortcut,
};
use crate::components::ui::kbd::Kbd;

/// A control's default size, as the recipes' `CONTROL_SIZES.default`.
const CONTROL_SIZE: &str = "h-8 px-2.5";

const SEARCH_TRIGGER_LOOK: &str =
    "text-muted-foreground inline-flex w-64 cursor-pointer items-center gap-2 text-start";

/// A command of the quick start group.
struct QuickAction {
    label: &'static str,
    shortcut: &'static str,
    icon: Icon,
}

const QUICK_ACTIONS: [QuickAction; 3] = [
    QuickAction {
        label: "New folder",
        shortcut: "⌘N",
        icon: FolderPlusIcon,
    },
    QuickAction {
        label: "Import document",
        shortcut: "⌘I",
        icon: FileInputIcon,
    },
    QuickAction {
        label: "Add block",
        shortcut: "⌘B",
        icon: CircleFadingPlusIcon,
    },
];

const DESTINATIONS: [&str; 3] = ["Go to dashboard", "Go to apps", "Go to connections"];

/// Whether the key is ⌘K or Ctrl+K.
fn is_palette_shortcut(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    let lower_key = key.to_lowercase();
    let is_k_key = lower_key == "k";
    let has_modifier = event.meta_key() || event.ctrl_key();
    is_k_key && has_modifier
}

fn quick_action_of(
    action: &'static QuickAction,
    on_select: Callback<String>,
) -> impl IntoView + use<> {
    let glyph = (action.icon)(IconProps::builder().build());
    view! {
        <CommandItem on_select=on_select>
            {glyph}
            <span>{action.label}</span>
            <CommandShortcut>{action.shortcut}</CommandShortcut>
        </CommandItem>
    }
}

fn destination_of(destination: &'static str, on_select: Callback<String>) -> impl IntoView + use<> {
    view! {
        <CommandItem on_select=on_select>
            <ArrowUpRightIcon />
            <span>{destination}</span>
        </CommandItem>
    }
}

/// A search field that opens a command palette, also with ⌘K or Ctrl+K
/// from anywhere on the page.
#[component]
pub fn Dialog21() -> impl IntoView {
    let is_open = RwSignal::new(false);
    // Effects never run on the server, which has no window to listen on.
    Effect::new(move |_| {
        let shortcut = window_event_listener(ev::keydown, move |event| {
            if !is_palette_shortcut(&event) {
                return;
            }
            event.prevent_default();
            is_open.update(|current| *current = !*current);
        });
        on_cleanup(move || shortcut.remove());
    });
    let search_trigger = cn(&[CONTROL_RECIPE, CONTROL_SIZE, SEARCH_TRIGGER_LOOK]);
    let open_palette = move |_| is_open.set(true);
    let close_palette = Callback::new(move |_: String| is_open.set(false));
    let quick_actions = move || {
        let rows = QUICK_ACTIONS
            .iter()
            .map(|action| quick_action_of(action, close_palette));
        rows.collect_view()
    };
    let destinations = move || {
        let rows = DESTINATIONS
            .into_iter()
            .map(|destination| destination_of(destination, close_palette));
        rows.collect_view()
    };
    let change_open = move |next: bool| is_open.set(next);
    view! {
        <button type="button" class=search_trigger on:click=open_palette>
            <SearchIcon class="text-muted-foreground/80 size-4 shrink-0" />
            <span class="grow">"Search"</span>
            <Kbd>"⌘K"</Kbd>
        </button>
        <CommandDialog open=is_open on_open_change=change_open>
            <CommandInput placeholder="Type a command or search" />
            <CommandList>
                <CommandEmpty>"No command matches this search."</CommandEmpty>
                <CommandGroup heading="Quick start">{quick_actions}</CommandGroup>
                <CommandSeparator />
                <CommandGroup heading="Navigation">{destinations}</CommandGroup>
            </CommandList>
        </CommandDialog>
    }
}
