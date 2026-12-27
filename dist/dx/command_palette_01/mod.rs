use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CalendarIcon, CheckIcon, Icon, IconProps, ListIcon, MoonIcon, PackageIcon, PrinterIcon,
    ScanIcon, SearchIcon, SettingsIcon, ShoppingBagIcon, UserRoundPlusIcon,
};

use crate::components::button::{Button, ButtonVariant};
use crate::components::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandShortcut,
};
use crate::components::kbd::{Kbd, KbdGroup};

use self::parts::looks::{FOOT, HINT};

struct Action {
    name: &'static str,
    group: &'static str,
    icon: Icon,
    keys: &'static str,
    done: &'static str,
}

const GROUPS: [&str; 3] = ["Create", "Go to", "This shop"];

const ACTIONS: [Action; 9] = [
    Action {
        name: "New order",
        group: "Create",
        icon: ShoppingBagIcon,
        keys: "N",
        done: "A new order is ready to fill in",
    },
    Action {
        name: "New customer",
        group: "Create",
        icon: UserRoundPlusIcon,
        keys: "C",
        done: "A new customer card is open",
    },
    Action {
        name: "Scan a delivery note",
        group: "Create",
        icon: ScanIcon,
        keys: "S",
        done: "Hold the note in front of the camera",
    },
    Action {
        name: "Today",
        group: "Go to",
        icon: CalendarIcon,
        keys: "1",
        done: "Showing today",
    },
    Action {
        name: "Orders",
        group: "Go to",
        icon: ListIcon,
        keys: "2",
        done: "Showing the orders",
    },
    Action {
        name: "Stock",
        group: "Go to",
        icon: PackageIcon,
        keys: "3",
        done: "Showing the stock",
    },
    Action {
        name: "Print the labels",
        group: "This shop",
        icon: PrinterIcon,
        keys: "P",
        done: "12 labels sent to the printer",
    },
    Action {
        name: "Close for the day",
        group: "This shop",
        icon: MoonIcon,
        keys: "D",
        done: "The shop is closed until six",
    },
    Action {
        name: "Settings",
        group: "This shop",
        icon: SettingsIcon,
        keys: ",",
        done: "Showing the settings",
    },
];

fn actions_in(group: &str) -> Vec<usize> {
    let indexes = 0..ACTIONS.len();
    indexes
        .filter(|index| ACTIONS[*index].group == group)
        .collect()
}

fn action_for(key: &str) -> Option<usize> {
    let wanted = key.to_uppercase();
    ACTIONS.iter().position(|action| action.keys == wanted)
}

fn result_of(ran: Option<usize>) -> &'static str {
    match ran {
        Some(index) => ACTIONS[index].done,
        None => "Nothing has run yet",
    }
}

#[component]
pub fn CommandPalette01() -> Element {
    let mut is_open = use_signal(|| false);
    let mut ran = use_signal(|| None::<usize>);
    let mut run = move |index: usize| {
        ran.set(Some(index));
        is_open.set(false);
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let is_command = event.modifiers().meta() || event.modifiers().ctrl();
        let is_opening = is_command && key == "k";
        if is_opening {
            event.prevent_default();
            is_open.set(true);
            return;
        }
        let is_busy = is_command || *is_open.peek();
        if is_busy {
            return;
        }
        if let Some(index) = action_for(&key) {
            event.prevent_default();
            run(index);
        }
    };
    rsx! {
        section {
            aria_label: "Shop actions",
            class: "flex w-full max-w-md flex-col items-center gap-4",
            onkeydown: press_key,
            Button {
                variant: ButtonVariant::Outline,
                class: "w-full max-w-72 justify-start",
                aria_haspopup: "dialog",
                onclick: move |_| is_open.set(true),
                SearchIcon {}
                span { class: "text-muted-foreground flex-1 text-left font-normal",
                    "Find an action"
                }
                KbdGroup {
                    Kbd { "⌘" }
                    Kbd { "K" }
                }
            }
            p {
                role: "status",
                class: "text-muted-foreground flex min-h-5 items-center gap-1.5 text-xs [&_svg]:size-3.5",
                if ran.read().is_some() {
                    CheckIcon { class: "text-success-foreground" }
                }
                {result_of(*ran.read())}
            }
            CommandDialog {
                open: *is_open.read(),
                on_open_change: move |next: bool| is_open.set(next),
                title: "Shop actions",
                description: "Search an action, then press Enter to run it.",
                CommandInput { placeholder: "Search an action", aria_label: "Search an action" }
                CommandList {
                    CommandEmpty { "No action goes by that name" }
                    for group in GROUPS {
                        CommandGroup { key: "{group}", heading: group,
                            for index in actions_in(group) {
                                CommandItem {
                                    key: "{index}",
                                    value: ACTIONS[index].name,
                                    on_select: move |_: String| run(index),
                                    {(ACTIONS[index].icon)(IconProps::default())}
                                    span { class: "flex-1 truncate", {ACTIONS[index].name} }
                                    CommandShortcut { {ACTIONS[index].keys} }
                                }
                            }
                        }
                    }
                }
                div { class: FOOT,
                    span { class: HINT,
                        Kbd { "Enter" }
                        "run"
                    }
                    span { class: HINT,
                        Kbd { "Esc" }
                        "close"
                    }
                    span { class: "ml-auto", "The letters also work with the palette closed" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
