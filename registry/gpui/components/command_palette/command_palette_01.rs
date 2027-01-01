use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CalendarIcon, CheckIcon, Icon, ListIcon, MoonIcon, PackageIcon, PrinterIcon, ScanIcon,
    SearchIcon, SettingsIcon, ShoppingBagIcon, UserRoundPlusIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandShortcut,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};

use super::parts::looks::{foot_look, hint_look};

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

pub struct CommandPalette01 {
    key: Key,
}

component!(CommandPalette01);
ndekoui_gpui::default_new!(CommandPalette01);

#[allow(dead_code)]
impl CommandPalette01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CommandPalette01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let ran = use_signal(window, cx, || None::<usize>);
        let run = {
            let is_open = is_open.clone();
            let ran = ran.clone();
            move |index: usize| {
                ran.set(Some(index));
                is_open.set(false);
            }
        };
        let press_key = {
            let is_open = is_open.clone();
            let run = run.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let is_command =
                    event.keystroke.modifiers.platform || event.keystroke.modifiers.control;
                let is_opening = is_command && key == "k";
                if is_opening {
                    prevent_default();
                    is_open.set(true);
                    return;
                }
                let is_busy = is_command || *is_open.peek();
                if is_busy {
                    return;
                }
                if let Some(index) = action_for(&key) {
                    prevent_default();
                    run(index);
                }
            }
        };
        html::tag()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .items_center()
                    .gap_4(),
            )
            .role(Role::Region)
            .aria_label("Shop actions")
            .on_key_down(press_key)
            .child(
                Button::new()
                    .look(Look::new().w_full().max_w_72().justify_start())
                    .variant(ButtonVariant::Outline)
                    .aria_haspopup("dialog")
                    .on_click({
                        let is_open = is_open.clone();
                        move |_| is_open.set(true)
                    })
                    .child(SearchIcon::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_1()
                                    .text_left()
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child("Find an action"),
                    )
                    .child(
                        KbdGroup::new()
                            .child(Kbd::new().child("⌘"))
                            .child(Kbd::new().child("K")),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .min_h_5()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .svg_look(|look| look.size_3p5()),
                    )
                    .role(Role::Status)
                    .when(ran.read().is_some(), |parent| {
                        parent.child(
                            CheckIcon::new()
                                .look(Look::new().text_color(theme().success_foreground)),
                        )
                    })
                    .child(result_of(*ran.read())),
            )
            .child(
                CommandDialog::new()
                    .open(*is_open.read())
                    .on_open_change(move |next: bool| is_open.set(next))
                    .title("Shop actions")
                    .description("Search an action, then press Enter to run it.")
                    .child(
                        CommandInput::new()
                            .placeholder("Search an action")
                            .aria_label("Search an action"),
                    )
                    .child(
                        CommandList::new()
                            .child(CommandEmpty::new().child("No action goes by that name"))
                            .children(GROUPS.into_iter().map(|group| {
                                CommandGroup::new().key(group).heading(group).children(
                                    actions_in(group).into_iter().map(|index| {
                                        CommandItem::new()
                                            .key(index)
                                            .value(ACTIONS[index].name)
                                            .on_select({
                                                let index = index.clone();
                                                let run = run.clone();
                                                move |_: String| run(index)
                                            })
                                            .child((ACTIONS[index].icon).draw().into_any_element())
                                            .child(
                                                div()
                                                    .look(Look::new().flex_1().truncate())
                                                    .child(ACTIONS[index].name),
                                            )
                                            .child(
                                                CommandShortcut::new().child(ACTIONS[index].keys),
                                            )
                                    }),
                                )
                            })),
                    )
                    .child(
                        div()
                            .look(foot_look())
                            .child(
                                div()
                                    .look(hint_look())
                                    .child(Kbd::new().child("Enter"))
                                    .child("run"),
                            )
                            .child(
                                div()
                                    .look(hint_look())
                                    .child(Kbd::new().child("Esc"))
                                    .child("close"),
                            )
                            .child(
                                div()
                                    .look(Look::new().ml_auto())
                                    .child("The letters also work with the palette closed"),
                            ),
                    ),
            )
    }
}
