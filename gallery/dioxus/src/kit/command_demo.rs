//! The command menu's demo, as `app/kit/_demos/overlays-live.tsx` draws it
//! in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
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
    on_run: Option<EventHandler<String>>,
) -> Element {
    rsx! {
        CommandList {
            CommandEmpty { "No command matches your search." }
            CommandGroup { heading: "Tasks",
                CommandItem { on_select: on_run,
                    PlusIcon {}
                    "Create task"
                    CommandShortcut { "C" }
                }
                CommandItem { on_select: on_run,
                    UserRoundPlusIcon {}
                    "Assign to me"
                    CommandShortcut { "I" }
                }
            }
            CommandSeparator {}
            CommandGroup { heading: "Go to",
                CommandItem { on_select: on_run,
                    InboxIcon {}
                    "Inbox"
                }
                CommandItem { on_select: on_run,
                    FolderIcon {}
                    "Projects"
                }
                CommandItem { on_select: on_run,
                    SettingsIcon {}
                    "Settings"
                }
            }
        }
    }
}

/// A command menu in the page, and the same commands in a palette.
#[component]
pub fn CommandDemo() -> Element {
    let mut is_palette_open = use_signal(|| false);
    let close_palette = move |_: String| is_palette_open.set(false);
    rsx! {
        div { class: "flex w-full flex-col items-center gap-4",
            Command { class: "hairline-ring ring-border w-full max-w-sm shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                CommandInput { placeholder: "Search commands" }
                CommandEntries {}
            }
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| is_palette_open.set(true),
                CommandIcon {}
                "Open the palette"
            }
            CommandDialog {
                open: is_palette_open(),
                on_open_change: move |open: bool| is_palette_open.set(open),
                CommandInput { placeholder: "Type a command or search" }
                CommandEntries { on_run: close_palette }
            }
        }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        CommandDemo {}
    }
}
