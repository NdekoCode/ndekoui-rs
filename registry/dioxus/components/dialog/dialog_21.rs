use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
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

/// Sends a message for each ⌘K or Ctrl+K pressed anywhere on the page,
/// after keeping the browser's own shortcut from running, until it hears
/// back. A script listens, since Dioxus desktop and mobile run Rust outside
/// the webview.
const FOLLOW_SHORTCUT: &str = r#"
const togglePalette = (event) => {
  const isKKey = event.key.toLowerCase() === "k";
  const hasModifier = event.metaKey || event.ctrlKey;
  if (!isKKey || !hasModifier) {
    return;
  }
  event.preventDefault();
  dioxus.send(true);
};
document.addEventListener("keydown", togglePalette);
await dioxus.recv();
document.removeEventListener("keydown", togglePalette);
"#;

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

/// Starts listening for the shortcut on the page.
fn follow_shortcut(mut script: CopyValue<Option<Eval>>, is_open: Signal<bool>) {
    let running = document::eval(FOLLOW_SHORTCUT);
    script.set(Some(running));
    spawn(toggle_on_shortcut(running, is_open));
}

/// Opens or closes the palette at each shortcut the script sends.
async fn toggle_on_shortcut(mut script: Eval, mut is_open: Signal<bool>) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        is_open.toggle();
    }
}

/// Tells the script to stop listening.
fn stop_shortcut(script: CopyValue<Option<Eval>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

/// A search field that opens a command palette, also with ⌘K or Ctrl+K
/// from anywhere on the page.
#[component]
pub fn Dialog21() -> Element {
    let mut is_open = use_signal(|| false);
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run after mount, and never on the server.
    use_effect(move || follow_shortcut(script, is_open));
    use_drop(move || stop_shortcut(script));
    let search_trigger = cn(&[CONTROL_RECIPE, CONTROL_SIZE, SEARCH_TRIGGER_LOOK]);
    rsx! {
        button {
            r#type: "button",
            class: search_trigger,
            onclick: move |_| is_open.set(true),
            SearchIcon { class: "text-muted-foreground/80 size-4 shrink-0" }
            span { class: "grow", "Search" }
            Kbd { "⌘K" }
        }
        CommandDialog { open: is_open(), on_open_change: move |next| is_open.set(next),
            CommandInput { placeholder: "Type a command or search" }
            CommandList {
                CommandEmpty { "No command matches this search." }
                CommandGroup { heading: "Quick start",
                    for action in QUICK_ACTIONS {
                        CommandItem {
                            key: "{action.label}",
                            on_select: move |_| is_open.set(false),
                            {(action.icon)(IconProps::default())}
                            span { "{action.label}" }
                            CommandShortcut { "{action.shortcut}" }
                        }
                    }
                }
                CommandSeparator {}
                CommandGroup { heading: "Navigation",
                    for destination in DESTINATIONS {
                        CommandItem {
                            key: "{destination}",
                            on_select: move |_| is_open.set(false),
                            ArrowUpRightIcon {}
                            span { "{destination}" }
                        }
                    }
                }
            }
        }
    }
}
