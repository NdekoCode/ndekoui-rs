use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CalendarIcon, CheckIcon, Icon, IconProps, ListIcon, MoonIcon, PackageIcon, PrinterIcon,
    ScanIcon, SearchIcon, SettingsIcon, ShoppingBagIcon, UserRoundPlusIcon,
};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandShortcut,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};

use super::parts::looks::{FOOT, HINT};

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
pub fn CommandPalette01() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let ran = RwSignal::new(None::<usize>);
    let run = move |index: usize| {
        ran.set(Some(index));
        is_open.set(false);
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_command = event.meta_key() || event.ctrl_key();
        let is_opening = is_command && key == "k";
        if is_opening {
            event.prevent_default();
            is_open.set(true);
            return;
        }
        let is_busy = is_command || *is_open.read_untracked();
        if is_busy {
            return;
        }
        if let Some(index) = action_for(&key) {
            event.prevent_default();
            run(index);
        }
    };
    view! {
        <section
            aria-label="Shop actions"
            class="flex w-full max-w-md flex-col items-center gap-4"
            on:keydown=press_key
        >
            <Button
                variant=ButtonVariant::Outline
                class="w-full max-w-72 justify-start"
                attr:aria-haspopup="dialog"
                on_click=move |_: ev::MouseEvent| is_open.set(true)
            >
                <SearchIcon />
                <span class="text-muted-foreground flex-1 text-left font-normal">
                    "Find an action"
                </span>
                <KbdGroup>
                    <Kbd>"⌘"</Kbd>
                    <Kbd>"K"</Kbd>
                </KbdGroup>
            </Button>
            <p
                role="status"
                class="text-muted-foreground flex min-h-5 items-center gap-1.5 text-xs [&_svg]:size-3.5"
            >
                <Show when=move || ran.read().is_some()>
                    <CheckIcon class="text-success-foreground" />
                </Show>
                {move || result_of(*ran.read())}
            </p>
            <CommandDialog
                open=Signal::derive(move || *is_open.read())
                on_open_change=move |next: bool| is_open.set(next)
                title="Shop actions"
                description="Search an action, then press Enter to run it."
            >
                <CommandInput placeholder="Search an action" aria_label="Search an action" />
                <CommandList>
                    <CommandEmpty>"No action goes by that name"</CommandEmpty>
                    <For each=move || GROUPS key=|group| *group let:group>
                        <CommandGroup heading=group>
                            <For each=move || actions_in(group) key=|index| *index let:index>
                                <CommandItem
                                    value=ACTIONS[index].name
                                    on_select=move |_: String| run(index)
                                >
                                    {(ACTIONS[index].icon)(IconProps::builder().build())}
                                    <span class="flex-1 truncate">{ACTIONS[index].name}</span>
                                    <CommandShortcut>{ACTIONS[index].keys}</CommandShortcut>
                                </CommandItem>
                            </For>
                        </CommandGroup>
                    </For>
                </CommandList>
                <div class=FOOT>
                    <span class=HINT>
                        <Kbd>"Enter"</Kbd>
                        "run"
                    </span>
                    <span class=HINT>
                        <Kbd>"Esc"</Kbd>
                        "close"
                    </span>
                    <span class="ml-auto">"The letters also work with the palette closed"</span>
                </div>
            </CommandDialog>
        </section>
    }
}
