#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::combobox::{
    ComboboxChip as ComboboxChipPrimitive, ComboboxChipRemove as ComboboxChipRemovePrimitive,
    ComboboxChips as ComboboxChipsPrimitive, ComboboxClear as ComboboxClearPrimitive,
    ComboboxEmpty as ComboboxEmptyPrimitive, ComboboxGroup as ComboboxGroupPrimitive,
    ComboboxGroupLabel as ComboboxGroupLabelPrimitive, ComboboxIcon,
    ComboboxInput as ComboboxInputPrimitive, ComboboxInputGroup as ComboboxInputGroupPrimitive,
    ComboboxItem as ComboboxItemPrimitive, ComboboxItemIndicator,
    ComboboxList as ComboboxListPrimitive, ComboboxPopup, ComboboxPortal, ComboboxPositioner,
    ComboboxTrigger as ComboboxTriggerPrimitive,
};
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, XIcon};
pub use ndekoui_dioxus::position::{Align, Side};
use ndekoui_dioxus::separator::Separator as SeparatorPrimitive;

pub use ndekoui_dioxus::combobox::{ComboboxRoot as Combobox, ComboboxValue, ItemLabel};

use crate::components::lib::recipes::{
    CONTROL_RECIPE, ControlSize, MENU_ITEM, MENU_LABEL, MENU_POPUP, MENU_SEPARATOR,
};
use crate::components::ui::selected_mark::SelectedMark;

const ITEM_INDICATOR: &str = "absolute right-1.5 flex items-center transition-[scale,opacity] duration-150 ease-(--ease-out-strong) data-ending-style:scale-75 data-ending-style:opacity-0 data-starting-style:scale-75 data-starting-style:opacity-0";

const INPUT_GROUP: &str = "focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:ring-ring/25 flex min-h-8 cursor-text flex-wrap items-center gap-1 px-1.5 py-1 focus-within:ring-[3px]";

const INPUT: &str = "placeholder:text-muted-foreground/75 h-6 min-w-12 flex-1 bg-transparent px-1 text-base outline-none md:text-[13px]";

const TRIGGER: &str = "text-muted-foreground hover:bg-foreground/5 focus-visible:ring-ring/25 ms-auto flex size-6 shrink-0 items-center justify-center rounded-md transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const SELECT_TRIGGER: &str = "data-popup-open:border-foreground/30 data-placeholder:text-muted-foreground/75 flex cursor-pointer items-center justify-between gap-2 text-left";

const SELECT_TRIGGER_ICONS: &str =
    "[&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4";

const SELECT_VALUE: &str = "flex-1 truncate";

const SELECT_ICON: &str = "text-muted-foreground flex";

const ICON_SIZE: &str = "size-3.5";

const CLEAR: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 flex size-6 shrink-0 items-center justify-center rounded-md transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const CHIPS: &str = "flex w-full flex-wrap items-center gap-1";

const CHIP: &str = "bg-card text-foreground hairline-ring ring-foreground/12 focus-within:ring-ring/50 data-highlighted:bg-foreground/5 flex h-6 cursor-default items-center gap-1 rounded-md ps-2 pe-0.5 text-xs font-medium shadow-[0_1px_1px_rgb(0_0_0/0.04)] outline-none";

const CHIP_REMOVE: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground flex size-5 items-center justify-center rounded-[5px] outline-none";

const CHIP_REMOVE_ICON: &str = "size-3";

const POSITIONER: &str = "z-50 outline-none";

const CONTENT: &str = "w-(--anchor-width) max-w-(--available-width) overscroll-contain";

const EMPTY: &str = "text-muted-foreground px-2 py-6 text-center text-[13px] empty:hidden";

const LIST: &str = "outline-none";

const ITEM: &str = "pr-8";

#[component]
pub fn ComboboxInputGroup(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CONTROL_RECIPE, INPUT_GROUP, &caller_classes]);
    rsx! {
        ComboboxInputGroupPrimitive {
            class: classes,
            attributes,
            "data-slot": "combobox-input-group",
            {children}
        }
    }
}

#[component]
pub fn ComboboxInput(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    onkeydown: Option<Callback<KeyboardEvent, bool>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[INPUT, &caller_classes]);
    rsx! {
        ComboboxInputPrimitive {
            class: classes,
            disabled,
            onkeydown,
            attributes,
            "data-slot": "combobox-input",
        }
    }
}

#[component]
pub fn ComboboxTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TRIGGER, &caller_classes]);
    let drawn = draw_or_chevron(children);
    rsx! {
        ComboboxTriggerPrimitive {
            class: classes,
            disabled,
            attributes,
            "data-slot": "combobox-trigger",
            {drawn}
        }
    }
}

fn draw_or_chevron(children: Option<Element>) -> Element {
    let Some(drawn) = children else {
        return rsx! {
            ChevronsUpDownIcon { class: ICON_SIZE }
        };
    };
    drawn
}

#[component]
pub fn ComboboxSelectTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] size: ControlSize,
    #[props(into)] placeholder: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let size_classes = size.class();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        CONTROL_RECIPE,
        size_classes,
        SELECT_TRIGGER,
        SELECT_TRIGGER_ICONS,
        &caller_classes,
    ]);
    let shown = chosen_value(children, placeholder);
    rsx! {
        ComboboxTriggerPrimitive {
            class: classes,
            disabled,
            attributes,
            "data-slot": "combobox-select-trigger",
            span { "data-slot": "combobox-select-value", class: SELECT_VALUE, {shown} }
            ComboboxIcon { class: SELECT_ICON,
                ChevronsUpDownIcon { class: ICON_SIZE }
            }
        }
    }
}

fn chosen_value(children: Option<Element>, placeholder: Option<String>) -> Element {
    let Some(drawn) = children else {
        return rsx! {
            ComboboxValue { placeholder }
        };
    };
    drawn
}

#[component]
pub fn ComboboxClear(
    #[props(into)] class: Option<String>,
    #[props(into, default = "Clear".to_string())] label: String,
    #[props(default)] disabled: bool,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CLEAR, &caller_classes]);
    rsx! {
        ComboboxClearPrimitive {
            class: classes,
            disabled,
            "data-slot": "combobox-clear",
            "aria-label": label,
            XIcon { class: ICON_SIZE }
        }
    }
}

#[component]
pub fn ComboboxChips(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CHIPS, &caller_classes]);
    rsx! {
        ComboboxChipsPrimitive {
            class: classes,
            attributes,
            "data-slot": "combobox-chips",
            {children}
        }
    }
}

#[component]
pub fn ComboboxChip(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CHIP, &caller_classes]);
    rsx! {
        ComboboxChipPrimitive {
            class: classes,
            attributes,
            "data-slot": "combobox-chip",
            {children}
        }
    }
}

#[component]
pub fn ComboboxChipRemove(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CHIP_REMOVE, &caller_classes]);
    rsx! {
        ComboboxChipRemovePrimitive {
            class: classes,
            disabled,
            attributes,
            "data-slot": "combobox-chip-remove",
            XIcon { class: CHIP_REMOVE_ICON }
        }
    }
}

#[component]
pub fn ComboboxContent(
    #[props(into)] class: Option<String>,
    #[props(default = Side::Bottom)] side: Side,
    #[props(default = 6.0)] side_offset: f64,
    #[props(default = Align::Start)] align: Align,
    #[props(default)] align_offset: f64,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_POPUP, CONTENT, &caller_classes]);
    rsx! {
        ComboboxPortal {
            ComboboxPositioner {
                side,
                side_offset,
                align,
                align_offset,
                class: POSITIONER,
                ComboboxPopup {
                    class: classes,
                    attributes,
                    "data-slot": "combobox-content",
                    {children}
                }
            }
        }
    }
}

#[component]
pub fn ComboboxEmpty(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[EMPTY, &caller_classes]);
    rsx! {
        ComboboxEmptyPrimitive {
            class: classes,
            attributes,
            "data-slot": "combobox-empty",
            {children}
        }
    }
}

#[component]
pub fn ComboboxList(
    #[props(into)] class: Option<String>,
    each: Option<Callback<ItemLabel, Element>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[LIST, &caller_classes]);
    rsx! {
        ComboboxListPrimitive {
            class: classes,
            each,
            attributes,
            "data-slot": "combobox-list",
            {children}
        }
    }
}

#[component]
pub fn ComboboxItem(
    #[props(into)] value: String,
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_ITEM, ITEM, &caller_classes]);
    rsx! {
        ComboboxItemPrimitive {
            value,
            class: classes,
            disabled,
            attributes,
            "data-slot": "combobox-item",
            {children}
            ComboboxItemIndicator { class: ITEM_INDICATOR,
                SelectedMark {}
            }
        }
    }
}

#[component]
pub fn ComboboxGroup(children: Element) -> Element {
    rsx! {
        ComboboxGroupPrimitive { "data-slot": "combobox-group", {children} }
    }
}

#[component]
pub fn ComboboxGroupLabel(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_LABEL, &caller_classes]);
    rsx! {
        ComboboxGroupLabelPrimitive { class: classes, "data-slot": "combobox-group-label", {children} }
    }
}

#[component]
pub fn ComboboxSeparator(#[props(into)] class: Option<String>) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[MENU_SEPARATOR, &caller_classes]);
    rsx! {
        SeparatorPrimitive { class: classes, "data-slot": "combobox-separator" }
    }
}
