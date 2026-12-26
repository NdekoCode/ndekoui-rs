#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronDownIcon, ChevronUpIcon, ChevronsUpDownIcon};
pub use ndekoui_dioxus::position::{Align, Side};
pub use ndekoui_dioxus::select::ItemLabel;
use ndekoui_dioxus::select::{
    SelectGroup as SelectGroupPrimitive, SelectGroupLabel, SelectIcon,
    SelectItem as SelectItemPrimitive, SelectItemIndicator, SelectItemText, SelectList,
    SelectPopup, SelectPortal, SelectPositioner, SelectRoot, SelectScrollDownArrow,
    SelectScrollUpArrow, SelectTrigger as SelectTriggerPrimitive,
    SelectValue as SelectValuePrimitive,
};
use ndekoui_dioxus::separator::Separator as SeparatorPrimitive;

use crate::components::lib::recipes::{
    CONTROL_RECIPE, ControlSize, MENU_ITEM, MENU_LABEL, MENU_POPUP, MENU_SEPARATOR,
};
use crate::components::ui::selected_mark::SelectedMark;

const TRIGGER: &str = "data-popup-open:border-foreground/30 data-placeholder:text-muted-foreground/75 flex cursor-pointer items-center justify-between gap-2 text-left";

const TRIGGER_ICONS: &str =
    "[&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4";

const VALUE: &str = "flex-1 truncate";

const ICON: &str = "text-muted-foreground";

const ICON_SIZE: &str = "size-3.5";

const SCROLL_ARROW: &str = "flex h-5 w-full cursor-default items-center justify-center text-muted-foreground [&_svg]:size-3.5";

const POSITIONER: &str = "z-50 outline-none";

const CONTENT: &str = "min-w-(--anchor-width)";

const ITEM: &str = "pr-8";

const ITEM_TEXT: &str = "flex min-w-0 flex-1 items-center gap-2.5 truncate";

const ITEM_INDICATOR: &str = "absolute right-1.5 flex items-center transition-[scale,opacity] duration-150 ease-(--ease-out-strong) data-ending-style:scale-75 data-ending-style:opacity-0 data-starting-style:scale-75 data-starting-style:opacity-0";

#[component]
pub fn Select(
    id: Option<String>,
    value: Option<Option<String>>,
    #[props(into)] default_value: Option<String>,
    on_value_change: Option<EventHandler<Option<String>>>,
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    #[props(default)] items: Vec<ItemLabel>,
    label_view: Option<Callback<String, Element>>,
    #[props(into)] name: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] read_only: bool,
    #[props(default)] required: bool,
    #[props(default = true)] modal: bool,
    children: Element,
) -> Element {
    rsx! {
        SelectRoot {
            id,
            value,
            default_value,
            on_value_change,
            open,
            default_open,
            on_open_change,
            items,
            label_view,
            name,
            disabled,
            read_only,
            required,
            modal,
            {children}
        }
    }
}

#[component]
pub fn SelectTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] size: ControlSize,
    #[props(default)] disabled: bool,
    #[props(into)] id: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let size_classes = size.class();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        CONTROL_RECIPE,
        size_classes,
        TRIGGER,
        TRIGGER_ICONS,
        &caller_classes,
    ]);
    rsx! {
        SelectTriggerPrimitive {
            class: classes,
            disabled,
            id,
            attributes,
            "data-slot": "select-trigger",
            {children}
            SelectIcon { class: ICON,
                ChevronsUpDownIcon { class: ICON_SIZE }
            }
        }
    }
}

#[component]
pub fn SelectValue(
    #[props(into)] class: Option<String>,
    #[props(into)] placeholder: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[VALUE, &caller_classes]);
    rsx! {
        SelectValuePrimitive { class: classes, placeholder, "data-slot": "select-value" }
    }
}

#[component]
pub fn SelectContent(
    #[props(into)] class: Option<String>,
    #[props(default = Side::Bottom)] side: Side,
    #[props(default = 6.0)] side_offset: f64,
    #[props(default = Align::Start)] align: Align,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_POPUP, CONTENT, &caller_classes]);
    rsx! {
        SelectPortal {
            SelectPositioner { side, side_offset, align, class: POSITIONER,
                SelectPopup { class: classes, "data-slot": "select-content",
                    SelectScrollUpArrow { class: SCROLL_ARROW, ChevronUpIcon {} }
                    SelectList { {children} }
                    SelectScrollDownArrow { class: SCROLL_ARROW, ChevronDownIcon {} }
                }
            }
        }
    }
}

#[component]
pub fn SelectItem(
    #[props(into)] value: String,
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(into)] label: Option<String>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_ITEM, ITEM, &caller_classes]);
    rsx! {
        SelectItemPrimitive {
            value,
            class: classes,
            disabled,
            label,
            "data-slot": "select-item",
            SelectItemText { class: ITEM_TEXT, {children} }
            SelectItemIndicator { class: ITEM_INDICATOR, SelectedMark {} }
        }
    }
}

#[component]
pub fn SelectGroup(children: Element) -> Element {
    rsx! {
        SelectGroupPrimitive { "data-slot": "select-group", {children} }
    }
}

#[component]
pub fn SelectLabel(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_LABEL, &caller_classes]);
    rsx! {
        SelectGroupLabel { class: classes, "data-slot": "select-label", {children} }
    }
}

#[component]
pub fn SelectSeparator(#[props(into)] class: Option<String>) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_SEPARATOR, &caller_classes]);
    rsx! {
        SeparatorPrimitive { class: classes, "data-slot": "select-separator" }
    }
}
