use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronLeftIcon, IconProps, PinIcon};

use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};

use super::data::PAGES;
use super::glyphs::icon_of;
use super::model::{Shell, path_text_of, pin_label_of};

#[component]
pub fn Search(shell: Signal<Shell>) -> Element {
    let mut shell = shell;
    let page = shell.read().page();
    let is_pinned = shell.read().is_pinned();
    let is_searching = shell.read().is_searching;
    rsx! {
        CommandDialog {
            open: is_searching,
            on_open_change: move |next: bool| shell.write().is_searching = next,
            title: "Search the kitchen",
            description: "Go to a page or run an action",
            CommandInput { placeholder: "Go to a page or run an action" }
            CommandList {
                CommandEmpty { "Nothing matches. Try the name of a dish or a supplier." }
                CommandGroup { heading: "Pages",
                    for page in PAGES.iter() {
                        CommandItem {
                            key: "{page.id}",
                            value: path_text_of(page),
                            on_select: move |_: String| shell.write().open(page.id),
                            {icon_of(page.id)(IconProps::default())}
                            span { class: "min-w-0 truncate", "{path_text_of(page)}" }
                        }
                    }
                }
                CommandGroup { heading: "Actions",
                    CommandItem {
                        value: "Pin or unpin this page",
                        on_select: move |_: String| {
                            shell.write().toggle_pin(page.id);
                            shell.write().is_searching = false;
                        },
                        PinIcon {}
                        "{pin_label_of(is_pinned)}"
                    }
                    CommandItem {
                        value: "Go back to the last page",
                        on_select: move |_: String| {
                            shell.write().go_back();
                            shell.write().is_searching = false;
                        },
                        ChevronLeftIcon {}
                        "Go back to the last page"
                    }
                }
            }
        }
    }
}
