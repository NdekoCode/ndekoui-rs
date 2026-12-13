//! A command menu: a search field over grouped commands that the search
//! filters and ranks, as ndekoui's `command` draws cmdk's `Command`, alone
//! or in a dialog.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::command::{
    CommandEmpty as CommandEmptyPrimitive, CommandGroup as CommandGroupPrimitive,
    CommandInput as CommandInputPrimitive, CommandItem as CommandItemPrimitive,
    CommandList as CommandListPrimitive, CommandRoot,
    CommandSeparator as CommandSeparatorPrimitive,
};
use ndekoui_dioxus::icons::SearchIcon;

use crate::components::lib::recipes::MENU_SEPARATOR;
use crate::components::ui::dialog::{Dialog, DialogContent, DialogDescription, DialogTitle};

const COMMAND: &str =
    "bg-popover text-popover-foreground flex size-full flex-col overflow-hidden rounded-xl";
const DIALOG_COMMAND: &str =
    "rounded-none bg-transparent **:data-[slot=command-input-wrapper]:h-12";
const DIALOG_CONTENT: &str = "max-w-lg overflow-hidden p-0";
const INPUT_WRAPPER: &str = "hairline-b border-border flex h-10 items-center gap-2 px-3";
const INPUT_ICON: &str = "text-muted-foreground size-4 shrink-0";
const INPUT: &str = "placeholder:text-muted-foreground/75 flex h-full w-full bg-transparent text-[13px] outline-none disabled:cursor-not-allowed disabled:opacity-50";
const LIST: &str = "max-h-80 flex-1 scroll-py-1 overflow-x-hidden overflow-y-auto p-1";
const EMPTY: &str = "text-muted-foreground py-6 text-center text-[13px]";
const GROUP: &str = "text-foreground **:[[cmdk-group-heading]]:text-muted-foreground overflow-hidden **:[[cmdk-group-heading]]:px-2 **:[[cmdk-group-heading]]:py-1.5 **:[[cmdk-group-heading]]:text-xs **:[[cmdk-group-heading]]:font-medium";
const ITEM: &str = "data-[selected=true]:bg-foreground/5 [&_svg:not([class*='text-'])]:text-muted-foreground relative flex h-8 cursor-default items-center gap-2.5 rounded-md px-2 text-[13px] outline-none select-none data-[disabled=true]:pointer-events-none data-[disabled=true]:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4";
const SHORTCUT: &str = "keycap-3d text-muted-foreground ms-auto inline-flex h-5 min-w-5 items-center justify-center rounded-[5px] px-1 font-sans text-[11px] font-medium";

fn classes_with(base: &str, class: Option<String>) -> String {
    let caller_classes = class.unwrap_or_default();
    cn(&[base, &caller_classes])
}

/// The menu.
#[component]
pub fn Command(
    /// Classes added to the menu's.
    #[props(into)]
    class: Option<String>,
    /// The menu's name for screen readers.
    #[props(into, default)]
    label: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_with(COMMAND, class);
    rsx! {
        CommandRoot { label, class: classes, "data-slot": "command", attributes, {children} }
    }
}

/// The menu in a dialog, opened without motion, as a command palette.
#[component]
pub fn CommandDialog(
    /// Whether the dialog is open, for a dialog the caller controls.
    open: Option<bool>,
    /// Runs when the dialog opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    /// The dialog's title, for screen readers.
    #[props(into, default = "Command palette".to_string())]
    title: String,
    /// The dialog's description, for screen readers.
    #[props(into, default = "Search for a command to run.".to_string())]
    description: String,
    /// Classes added to the dialog's.
    #[props(into)]
    class: Option<String>,
    children: Element,
) -> Element {
    let content_class = classes_with(DIALOG_CONTENT, class);
    rsx! {
        Dialog { open, on_open_change,
            DialogContent {
                show_close_button: false,
                instant: true,
                animate_size: false,
                content_class: "gap-0",
                class: content_class,
                DialogTitle { class: "sr-only", {title} }
                DialogDescription { class: "sr-only", {description} }
                Command { class: DIALOG_COMMAND, {children} }
            }
        }
    }
}

/// The search field, after a magnifier.
#[component]
pub fn CommandInput(
    /// Classes added to the field's.
    #[props(into)]
    class: Option<String>,
    /// The search, when the caller holds it.
    #[props(into)]
    value: Option<String>,
    /// Called with each search typed.
    on_value_change: Option<EventHandler<String>>,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let classes = classes_with(INPUT, class);
    rsx! {
        div { "data-slot": "command-input-wrapper", class: INPUT_WRAPPER,
            SearchIcon { class: INPUT_ICON }
            CommandInputPrimitive {
                class: classes,
                value,
                on_value_change,
                "data-slot": "command-input",
                attributes,
            }
        }
    }
}

/// The scrolling list of commands.
#[component]
pub fn CommandList(
    /// Classes added to the list's.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_with(LIST, class);
    rsx! {
        CommandListPrimitive { class: classes, "data-slot": "command-list", attributes, {children} }
    }
}

/// What shows while no command matches.
#[component]
pub fn CommandEmpty(
    /// Classes added to the line's.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_with(EMPTY, class);
    rsx! {
        CommandEmptyPrimitive { class: classes, "data-slot": "command-empty", attributes, {children} }
    }
}

/// Commands under a heading.
#[component]
pub fn CommandGroup(
    /// The heading.
    #[props(into)]
    heading: Option<String>,
    /// Whether the group shows whatever the search.
    #[props(default)]
    force_mount: bool,
    /// Classes added to the group's.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_with(GROUP, class);
    rsx! {
        CommandGroupPrimitive {
            heading,
            force_mount,
            class: classes,
            "data-slot": "command-group",
            attributes,
            {children}
        }
    }
}

/// A line between groups.
#[component]
pub fn CommandSeparator(
    /// Whether the line stays while the search has text.
    #[props(default)]
    always_render: bool,
    /// Classes added to the line's.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let classes = classes_with(MENU_SEPARATOR, class);
    rsx! {
        CommandSeparatorPrimitive {
            always_render,
            class: classes,
            "data-slot": "command-separator",
            attributes,
        }
    }
}

/// A command.
#[component]
pub fn CommandItem(
    /// The value the search reads, else the item's text.
    #[props(into)]
    value: Option<String>,
    /// Whether the command is off.
    #[props(default)]
    disabled: bool,
    /// Whether the command shows whatever the search.
    #[props(default)]
    force_mount: bool,
    /// Runs when the command is chosen.
    on_select: Option<EventHandler<String>>,
    /// Classes added to the item's.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_with(ITEM, class);
    rsx! {
        CommandItemPrimitive {
            value,
            disabled,
            force_mount,
            on_select,
            class: classes,
            "data-slot": "command-item",
            attributes,
            {children}
        }
    }
}

/// The key that runs a command, at the end of its line.
#[component]
pub fn CommandShortcut(
    /// Classes added to the key's.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_with(SHORTCUT, class);
    rsx! {
        kbd { "data-slot": "command-shortcut", class: classes, ..attributes, {children} }
    }
}
