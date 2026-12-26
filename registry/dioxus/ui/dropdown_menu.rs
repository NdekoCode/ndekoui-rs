#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronRightIcon;
use ndekoui_dioxus::menu::{
    MenuCheckboxItem, MenuCheckboxItemIndicator, MenuGroup, MenuGroupLabel, MenuItem, MenuPopup,
    MenuPortal, MenuPositioner, MenuRadioGroup, MenuRadioItem, MenuRadioItemIndicator, MenuRoot,
    MenuSubmenuRoot, MenuSubmenuTrigger, MenuTrigger,
};
pub use ndekoui_dioxus::position::{Align, Side};
use ndekoui_dioxus::separator::Separator as SeparatorPrimitive;

use crate::components::lib::recipes::{
    MENU_ITEM, MENU_ITEM_DESTRUCTIVE, MENU_LABEL, MENU_POPUP, MENU_SEPARATOR, MENU_SHORTCUT,
};
use crate::components::ui::selected_mark::SelectedMark;

const ITEM_INDICATOR: &str = "absolute right-1.5 flex items-center transition-[scale,opacity] duration-150 ease-(--ease-out-strong) data-ending-style:scale-75 data-ending-style:opacity-0 data-starting-style:scale-75 data-starting-style:opacity-0";

const POSITIONER: &str = "z-50 outline-none";

const INSET: &str = "data-inset:pl-8";

const CHECKABLE: &str = "pr-8";

const SUB_TRIGGER: &str = "data-popup-open:bg-foreground/5 data-inset:pl-8";

const SUB_CONTENT: &str = "min-w-40";

const CHEVRON: &str = "ml-auto size-3.5";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropdownMenuItemVariant {
    #[default]
    Default,
    Destructive,
}

impl DropdownMenuItemVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
        }
    }
}

fn inset_attribute(inset: bool) -> Option<&'static str> {
    inset.then_some("")
}

fn destructive_classes(variant: DropdownMenuItemVariant) -> &'static str {
    let is_destructive = variant == DropdownMenuItemVariant::Destructive;
    if is_destructive {
        return MENU_ITEM_DESTRUCTIVE;
    }
    ""
}

#[component]
pub fn DropdownMenu(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    #[props(default = true)] modal: bool,
    #[props(default)] disabled: bool,
    children: Element,
) -> Element {
    rsx! {
        MenuRoot {
            open,
            default_open,
            on_open_change,
            modal,
            disabled,
            {children}
        }
    }
}

#[component]
pub fn DropdownMenuTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuTrigger {
            class,
            disabled,
            attributes,
            "data-slot": "dropdown-menu-trigger",
            {children}
        }
    }
}

#[derive(Clone, Copy)]
struct ContentPlacement {
    side: Side,
    side_offset: f64,
    align: Align,
    align_offset: f64,
}

fn menu_content(
    slot: &'static str,
    placement: ContentPlacement,
    class: Option<String>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_POPUP, &caller_classes]);
    rsx! {
        MenuPortal {
            MenuPositioner {
                side: placement.side,
                side_offset: placement.side_offset,
                align: placement.align,
                align_offset: placement.align_offset,
                class: POSITIONER,
                MenuPopup { class: classes, "data-slot": slot, {children} }
            }
        }
    }
}

#[component]
pub fn DropdownMenuContent(
    #[props(into)] class: Option<String>,
    #[props(default = Side::Bottom)] side: Side,
    #[props(default = 6.0)] side_offset: f64,
    #[props(default = Align::Start)] align: Align,
    #[props(default)] align_offset: f64,
    children: Element,
) -> Element {
    let placement = ContentPlacement {
        side,
        side_offset,
        align,
        align_offset,
    };
    menu_content("dropdown-menu-content", placement, class, children)
}

#[component]
pub fn DropdownMenuGroup(children: Element) -> Element {
    rsx! {
        MenuGroup { "data-slot": "dropdown-menu-group", {children} }
    }
}

#[component]
pub fn DropdownMenuLabel(
    #[props(into)] class: Option<String>,
    #[props(default)] inset: bool,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_LABEL, INSET, &caller_classes]);
    rsx! {
        div {
            "data-slot": "dropdown-menu-label",
            "data-inset": inset_attribute(inset),
            class: classes,
            {children}
        }
    }
}

#[component]
pub fn DropdownMenuGroupLabel(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_LABEL, &caller_classes]);
    rsx! {
        MenuGroupLabel { class: classes, "data-slot": "dropdown-menu-group-label", {children} }
    }
}

#[component]
pub fn DropdownMenuItem(
    #[props(into)] class: Option<String>,
    #[props(default)] inset: bool,
    #[props(default)] variant: DropdownMenuItemVariant,
    #[props(default)] disabled: bool,
    #[props(default = true)] close_on_click: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(into)] label: Option<String>,
    children: Element,
) -> Element {
    let destructive = destructive_classes(variant);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_ITEM, destructive, INSET, &caller_classes]);
    rsx! {
        MenuItem {
            class: classes,
            disabled,
            close_on_click,
            onclick,
            label,
            "data-slot": "dropdown-menu-item",
            "data-inset": inset_attribute(inset),
            "data-variant": variant.as_str(),
            {children}
        }
    }
}

#[component]
pub fn DropdownMenuCheckboxItem(
    #[props(into)] class: Option<String>,
    checked: Option<bool>,
    #[props(default)] default_checked: bool,
    on_checked_change: Option<EventHandler<bool>>,
    #[props(default)] disabled: bool,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_ITEM, CHECKABLE, &caller_classes]);
    rsx! {
        MenuCheckboxItem {
            class: classes,
            checked,
            default_checked,
            on_checked_change,
            disabled,
            "data-slot": "dropdown-menu-checkbox-item",
            {children}
            MenuCheckboxItemIndicator { class: ITEM_INDICATOR,
                SelectedMark {}
            }
        }
    }
}

#[component]
pub fn DropdownMenuRadioGroup(
    #[props(into)] value: Option<String>,
    #[props(into)] default_value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    children: Element,
) -> Element {
    rsx! {
        MenuRadioGroup {
            value,
            default_value,
            on_value_change,
            "data-slot": "dropdown-menu-radio-group",
            {children}
        }
    }
}

#[component]
pub fn DropdownMenuRadioItem(
    #[props(into)] value: String,
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] close_on_click: bool,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_ITEM, CHECKABLE, &caller_classes]);
    rsx! {
        MenuRadioItem {
            value,
            class: classes,
            disabled,
            close_on_click,
            "data-slot": "dropdown-menu-radio-item",
            {children}
            MenuRadioItemIndicator { class: ITEM_INDICATOR,
                SelectedMark {}
            }
        }
    }
}

#[component]
pub fn DropdownMenuSeparator(#[props(into)] class: Option<String>) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_SEPARATOR, &caller_classes]);
    rsx! {
        SeparatorPrimitive { class: classes, "data-slot": "dropdown-menu-separator" }
    }
}

#[component]
pub fn DropdownMenuShortcut(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_SHORTCUT, &caller_classes]);
    rsx! {
        span { "data-slot": "dropdown-menu-shortcut", class: classes, {children} }
    }
}

#[component]
pub fn DropdownMenuSub(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    rsx! {
        MenuSubmenuRoot { open, default_open, on_open_change, {children} }
    }
}

#[component]
pub fn DropdownMenuSubTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] inset: bool,
    #[props(default)] disabled: bool,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_ITEM, SUB_TRIGGER, &caller_classes]);
    rsx! {
        MenuSubmenuTrigger {
            class: classes,
            disabled,
            "data-slot": "dropdown-menu-sub-trigger",
            "data-inset": inset_attribute(inset),
            {children}
            ChevronRightIcon { class: CHEVRON }
        }
    }
}

#[component]
pub fn DropdownMenuSubContent(
    #[props(into)] class: Option<String>,
    #[props(default = 2.0)] side_offset: f64,
    #[props(default = -4.0)] align_offset: f64,
    children: Element,
) -> Element {
    let placement = ContentPlacement {
        side: Side::Right,
        side_offset,
        align: Align::Start,
        align_offset,
    };
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SUB_CONTENT, &caller_classes]);
    menu_content(
        "dropdown-menu-sub-content",
        placement,
        Some(classes),
        children,
    )
}
