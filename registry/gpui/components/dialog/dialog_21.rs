use ndekoui_gpui::icons::{
    ArrowUpRightIcon, CircleFadingPlusIcon, FileInputIcon, FolderPlusIcon, Icon, SearchIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::{html, page};

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandSeparator, CommandShortcut,
};
use crate::components::ui::kbd::Kbd;

fn control_size_look() -> Look {
    Look::new().h_8().px_2p5()
}

fn search_trigger_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .w_64()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .text_left()
}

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

fn follow_shortcut(script: CopyValue<Option<Script>>, is_open: Signal<bool>) {
    let running = follow_shortcut_script();
    script.set(Some(running));
    spawn(toggle_on_shortcut(running, is_open));
}

async fn toggle_on_shortcut(script: Script, is_open: Signal<bool>) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        is_open.toggle();
    }
}

fn stop_shortcut(script: CopyValue<Option<Script>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

pub struct Dialog21 {
    key: Key,
}

component!(Dialog21);
ndekoui_gpui::default_new!(Dialog21);

#[allow(dead_code)]
impl Dialog21 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog21 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let script = use_hook(window, cx, || CopyValue::new(None::<Script>));
        use_effect(window, cx, {
            let is_open = is_open.clone();
            let script = script.clone();
            move || follow_shortcut(script, is_open)
        });
        use_drop(window, cx, move || stop_shortcut(script));
        let search_trigger = cn([control_recipe(), control_size_look(), search_trigger_look()]);
        div()
            .child(
                html::button()
                    .look(search_trigger)
                    .on_click({
                        let is_open = is_open.clone();
                        move |_| is_open.set(true)
                    })
                    .child(
                        SearchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground.opacity(0.8))
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(div().look(Look::new().flex_grow_1()).child("Search"))
                    .child(Kbd::new().child("⌘K")),
            )
            .child(
                CommandDialog::new()
                    .open(is_open())
                    .on_open_change({
                        let is_open = is_open.clone();
                        move |next| is_open.set(next)
                    })
                    .child(CommandInput::new().placeholder("Type a command or search"))
                    .child(
                        CommandList::new()
                            .child(CommandEmpty::new().child("No command matches this search."))
                            .child(CommandGroup::new().heading("Quick start").children(
                                QUICK_ACTIONS.into_iter().map(|action| {
                                    CommandItem::new()
                                        .key(action.label)
                                        .on_select({
                                            let is_open = is_open.clone();
                                            move |_| is_open.set(false)
                                        })
                                        .child((action.icon).draw().into_any_element())
                                        .child(action.label)
                                        .child(CommandShortcut::new().child(action.shortcut))
                                }),
                            ))
                            .child(CommandSeparator::new())
                            .child(CommandGroup::new().heading("Navigation").children(
                                DESTINATIONS.into_iter().map(|destination| {
                                    CommandItem::new()
                                        .key(destination)
                                        .on_select({
                                            let is_open = is_open.clone();
                                            move |_| is_open.set(false)
                                        })
                                        .child(ArrowUpRightIcon::new())
                                        .child(destination)
                                }),
                            )),
                    ),
            )
            .into_any_element()
    }
}

pub(super) fn follow_shortcut_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let is_wanted = pressed.has_command() && pressed.is_letter("k");
            if is_wanted {
                let _ = item.send(true);
            }
            is_wanted
        });
        let _ = item.recv::<bool>().await;
    })
}
