//! A command menu: a search field over grouped commands that the search
//! filters and ranks, as ndekoui's `command` draws cmdk's `Command`, alone
//! or in a dialog.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::command::{
    CommandEmpty as CommandEmptyPrimitive, CommandGroup as CommandGroupPrimitive,
    CommandInput as CommandInputPrimitive, CommandItem as CommandItemPrimitive,
    CommandList as CommandListPrimitive, CommandRoot,
    CommandSeparator as CommandSeparatorPrimitive,
};
use ndekoui_leptos::icons::SearchIcon;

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

fn classes_with(
    base: &'static str,
    class: MaybeProp<String>,
) -> impl Fn() -> String + Send + Sync + 'static {
    move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[base, &caller_classes])
    }
}

/// The menu.
#[component]
pub fn Command(
    /// Classes added to the menu's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The menu's name for screen readers.
    #[prop(into, optional)]
    label: String,
    children: Children,
) -> impl IntoView {
    let classes = classes_with(COMMAND, class);
    view! {
        <CommandRoot label=label class=Signal::derive(classes) attr:data-slot="command">
            {children()}
        </CommandRoot>
    }
}

/// The menu in a dialog, opened without motion, as a command palette.
#[component]
pub fn CommandDialog(
    /// Whether the dialog is open, for a dialog the caller controls.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Runs when the dialog opens or closes.
    #[prop(into, optional)]
    on_open_change: Option<Callback<bool>>,
    /// The dialog's title, for screen readers.
    #[prop(into, optional, default = "Command palette".into())]
    title: String,
    /// The dialog's description, for screen readers.
    #[prop(into, optional, default = "Search for a command to run.".into())]
    description: String,
    /// Classes added to the dialog's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let content_class = classes_with(DIALOG_CONTENT, class);
    let title = StoredValue::new(title);
    let description = StoredValue::new(description);
    let children = StoredValue::new(children);
    view! {
        <Dialog open=open nostrip:on_open_change=on_open_change>
            <DialogContent
                show_close_button=false
                instant=true
                animate_size=false
                content_class="gap-0"
                class=Signal::derive(content_class)
            >
                <DialogTitle class="sr-only">{title.get_value()}</DialogTitle>
                <DialogDescription class="sr-only">{description.get_value()}</DialogDescription>
                <Command class=DIALOG_COMMAND>{children.with_value(|children| children())}</Command>
            </DialogContent>
        </Dialog>
    }
}

/// The search field, after a magnifier.
#[component]
pub fn CommandInput(
    /// Classes added to the field's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The text shown while the field is empty.
    #[prop(into, optional)]
    placeholder: MaybeProp<String>,
    /// The search, when the caller holds it.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Called with each search typed.
    #[prop(into, optional)]
    on_value_change: Option<Callback<String>>,
    /// The field's name for screen readers, on the field itself rather than
    /// on its wrapper.
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
) -> impl IntoView {
    let classes = classes_with(INPUT, class);
    view! {
        <div data-slot="command-input-wrapper" class=INPUT_WRAPPER>
            <SearchIcon class=INPUT_ICON />
            <CommandInputPrimitive
                class=Signal::derive(classes)
                placeholder=placeholder
                value=value
                nostrip:on_value_change=on_value_change
                attr:data-slot="command-input"
                attr:aria-label=move || aria_label.get()
            />
        </div>
    }
}

/// The scrolling list of commands.
#[component]
pub fn CommandList(
    /// Classes added to the list's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_with(LIST, class);
    view! {
        <CommandListPrimitive class=Signal::derive(classes) attr:data-slot="command-list">
            {children()}
        </CommandListPrimitive>
    }
}

/// What shows while no command matches.
#[component]
pub fn CommandEmpty(
    /// Classes added to the line's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = classes_with(EMPTY, class);
    view! {
        <CommandEmptyPrimitive class=Signal::derive(classes) attr:data-slot="command-empty">
            {children()}
        </CommandEmptyPrimitive>
    }
}

/// Commands under a heading.
#[component]
pub fn CommandGroup(
    /// The heading.
    #[prop(into, optional)]
    heading: Option<String>,
    /// Whether the group shows whatever the search.
    #[prop(optional)]
    force_mount: bool,
    /// Classes added to the group's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_with(GROUP, class);
    view! {
        <CommandGroupPrimitive
            nostrip:heading=heading
            force_mount=force_mount
            class=Signal::derive(classes)
            attr:data-slot="command-group"
        >
            {children()}
        </CommandGroupPrimitive>
    }
}

/// A line between groups.
#[component]
pub fn CommandSeparator(
    /// Whether the line stays while the search has text.
    #[prop(optional)]
    always_render: bool,
    /// Classes added to the line's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let classes = classes_with(MENU_SEPARATOR, class);
    view! {
        <CommandSeparatorPrimitive
            always_render=always_render
            class=Signal::derive(classes)
            attr:data-slot="command-separator"
        />
    }
}

/// A command.
#[component]
pub fn CommandItem(
    /// The value the search reads, else the item's text.
    #[prop(into, optional)]
    value: Option<String>,
    /// Whether the command is off.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether the command shows whatever the search.
    #[prop(optional)]
    force_mount: bool,
    /// Runs when the command is chosen.
    #[prop(into, optional)]
    on_select: Option<Callback<String>>,
    /// Classes added to the item's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_with(ITEM, class);
    view! {
        <CommandItemPrimitive
            nostrip:value=value
            disabled=disabled
            force_mount=force_mount
            nostrip:on_select=on_select
            class=Signal::derive(classes)
            attr:data-slot="command-item"
        >
            {children()}
        </CommandItemPrimitive>
    }
}

/// The key that runs a command, at the end of its line.
#[component]
pub fn CommandShortcut(
    /// Classes added to the key's.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_with(SHORTCUT, class);
    view! {
        <kbd data-slot="command-shortcut" class=classes>
            {children()}
        </kbd>
    }
}
