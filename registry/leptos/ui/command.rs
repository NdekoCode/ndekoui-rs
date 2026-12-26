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

#[component]
pub fn Command(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] label: String,
    children: Children,
) -> impl IntoView {
    let classes = classes_with(COMMAND, class);
    view! {
        <CommandRoot label=label class=Signal::derive(classes) attr:data-slot="command">
            {children()}
        </CommandRoot>
    }
}

#[component]
pub fn CommandDialog(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional, default = "Command palette".into())] title: String,
    #[prop(into, optional, default = "Search for a command to run.".into())] description: String,
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn CommandInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] aria_label: MaybeProp<String>,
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

#[component]
pub fn CommandList(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_with(LIST, class);
    view! {
        <CommandListPrimitive class=Signal::derive(classes) attr:data-slot="command-list">
            {children()}
        </CommandListPrimitive>
    }
}

#[component]
pub fn CommandEmpty(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = classes_with(EMPTY, class);
    view! {
        <CommandEmptyPrimitive class=Signal::derive(classes) attr:data-slot="command-empty">
            {children()}
        </CommandEmptyPrimitive>
    }
}

#[component]
pub fn CommandGroup(
    #[prop(into, optional)] heading: Option<String>,
    #[prop(optional)] force_mount: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn CommandSeparator(
    #[prop(optional)] always_render: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn CommandItem(
    #[prop(into, optional)] value: Option<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(optional)] force_mount: bool,
    #[prop(into, optional)] on_select: Option<Callback<String>>,
    #[prop(into, optional)] class: MaybeProp<String>,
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

#[component]
pub fn CommandShortcut(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = classes_with(SHORTCUT, class);
    view! {
        <kbd data-slot="command-shortcut" class=classes>
            {children()}
        </kbd>
    }
}
