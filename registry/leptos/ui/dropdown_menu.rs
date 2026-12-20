#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronRightIcon;
use ndekoui_leptos::menu::{
    MenuCheckboxItem, MenuCheckboxItemIndicator, MenuGroup, MenuGroupLabel, MenuItem, MenuPopup,
    MenuPortal, MenuPositioner, MenuRadioGroup, MenuRadioItem, MenuRadioItemIndicator, MenuRoot,
    MenuSubmenuRoot, MenuSubmenuTrigger, MenuTrigger,
};
use ndekoui_leptos::position::{Align, Side};
use ndekoui_leptos::separator::Separator as SeparatorPrimitive;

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

/// The look of an item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DropdownMenuItemVariant {
    #[default]
    Default,
    /// An action that destroys something, drawn in the destructive ink.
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

fn caller_classes(class: MaybeProp<String>) -> String {
    let caller_class = class.get();
    caller_class.unwrap_or_default()
}

/// `data-inset`, present on an inset row.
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

/// A menu of actions that opens from a button. It draws no element.
#[component]
pub fn DropdownMenu(
    /// Whether the menu is open, for a menu the caller controls.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Whether the menu starts open.
    #[prop(optional)]
    default_open: bool,
    /// Runs when the menu opens or closes.
    #[prop(into, optional)]
    on_open_change: Option<Callback<bool>>,
    /// Whether the open menu locks the page's scroll and catches the
    /// presses outside it.
    #[prop(optional, default = true)]
    modal: bool,
    /// Whether the menu ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <MenuRoot
            open=open
            default_open=default_open
            nostrip:on_open_change=on_open_change
            modal=modal
            disabled=disabled
        >
            {children()}
        </MenuRoot>
    }
}

/// The button that opens the menu. Give it a button's look with `class`
/// (`button_variants`); its other attributes reach the `<button>` through
/// `attr:`.
#[component]
pub fn DropdownMenuTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] tabindex: MaybeProp<i32>,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        <MenuTrigger
            class=class
            disabled=disabled
            tabindex=tabindex
            attr:data-slot="dropdown-menu-trigger"
        >
            {children()}
        </MenuTrigger>
    }
}

/// The popup of the menu, below its trigger by default.
#[component]
pub fn DropdownMenuContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional, default = Side::Bottom)] side: Side,
    #[prop(optional, default = 6.0)] side_offset: f64,
    #[prop(optional, default = Align::Start)] align: Align,
    #[prop(optional)] align_offset: f64,
    children: ChildrenFn,
) -> impl IntoView {
    let placement = ContentPlacement {
        side,
        side_offset,
        align,
        align_offset,
    };
    menu_content("dropdown-menu-content", placement, class, children)
}

/// Where a popup goes beside its trigger.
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
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_POPUP, &caller_classes])
    });
    // The portal draws its content again each time the menu opens.
    let children = StoredValue::new(children);
    view! {
        <MenuPortal>
            <MenuPositioner
                side=placement.side
                side_offset=placement.side_offset
                align=placement.align
                align_offset=placement.align_offset
                class=POSITIONER
            >
                <MenuPopup class=classes attr:data-slot=slot>
                    {children.with_value(|children| children())}
                </MenuPopup>
            </MenuPositioner>
        </MenuPortal>
    }
}

/// Items that belong together, for assistive technology.
#[component]
pub fn DropdownMenuGroup(children: Children) -> impl IntoView {
    view! { <MenuGroup attr:data-slot="dropdown-menu-group">{children()}</MenuGroup> }
}

/// A heading among the items, which labels nothing for assistive
/// technology; `DropdownMenuGroupLabel` labels a group.
#[component]
pub fn DropdownMenuLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Lines the label up with the text of items that show an icon.
    #[prop(optional)]
    inset: bool,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_LABEL, INSET, &caller_classes])
    };
    view! {
        <div data-slot="dropdown-menu-label" data-inset=inset_attribute(inset) class=classes>
            {children()}
        </div>
    }
}

/// The label of a `DropdownMenuGroup`.
#[component]
pub fn DropdownMenuGroupLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_LABEL, &caller_classes])
    });
    view! {
        <MenuGroupLabel class=classes attr:data-slot="dropdown-menu-group-label">
            {children()}
        </MenuGroupLabel>
    }
}

/// One action of the menu.
#[component]
pub fn DropdownMenuItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Lines the item up with the text of items that show an icon.
    #[prop(optional)]
    inset: bool,
    #[prop(optional)] variant: DropdownMenuItemVariant,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Whether a press closes the menu.
    #[prop(optional, default = true)]
    close_on_click: bool,
    #[prop(into, optional)] on_click: Option<Callback<leptos::ev::MouseEvent>>,
    /// The text typing matches, instead of the item's own text.
    #[prop(into, optional)]
    label: Option<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let destructive = destructive_classes(variant);
        let caller_classes = caller_classes(class);
        cn(&[MENU_ITEM, destructive, INSET, &caller_classes])
    });
    view! {
        <MenuItem
            class=classes
            disabled=disabled
            close_on_click=close_on_click
            nostrip:on_click=on_click
            nostrip:label=label
            attr:data-slot="dropdown-menu-item"
            attr:data-inset=inset_attribute(inset)
            attr:data-variant=variant.as_str()
        >
            {children()}
        </MenuItem>
    }
}

/// An item that turns a setting on or off, with a mark while it is on.
#[component]
pub fn DropdownMenuCheckboxItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] checked: MaybeProp<bool>,
    #[prop(optional)] default_checked: bool,
    #[prop(into, optional)] on_checked_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_ITEM, CHECKABLE, &caller_classes])
    });
    view! {
        <MenuCheckboxItem
            class=classes
            checked=checked
            default_checked=default_checked
            nostrip:on_checked_change=on_checked_change
            disabled=disabled
            attr:data-slot="dropdown-menu-checkbox-item"
        >
            {children()}
            <MenuCheckboxItemIndicator class=ITEM_INDICATOR>
                <SelectedMark />
            </MenuCheckboxItemIndicator>
        </MenuCheckboxItem>
    }
}

/// Radio items that share one value.
#[component]
pub fn DropdownMenuRadioGroup(
    #[prop(into, optional)] value: MaybeProp<String>,
    #[prop(into, optional)] default_value: Option<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    children: Children,
) -> impl IntoView {
    view! {
        <MenuRadioGroup
            value=value
            nostrip:default_value=default_value
            nostrip:on_value_change=on_value_change
            attr:data-slot="dropdown-menu-radio-group"
        >
            {children()}
        </MenuRadioGroup>
    }
}

/// One choice of a `DropdownMenuRadioGroup`, with a mark while chosen.
#[component]
pub fn DropdownMenuRadioItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Whether a press closes the menu.
    #[prop(optional)]
    close_on_click: bool,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_ITEM, CHECKABLE, &caller_classes])
    });
    view! {
        <MenuRadioItem
            value=value
            class=classes
            disabled=disabled
            close_on_click=close_on_click
            attr:data-slot="dropdown-menu-radio-item"
        >
            {children()}
            <MenuRadioItemIndicator class=ITEM_INDICATOR>
                <SelectedMark />
            </MenuRadioItemIndicator>
        </MenuRadioItem>
    }
}

/// A line between groups of items.
#[component]
pub fn DropdownMenuSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_SEPARATOR, &caller_classes])
    });
    view! { <SeparatorPrimitive class=classes attr:data-slot="dropdown-menu-separator" /> }
}

/// The keys of an item's shortcut, at the end of its row.
#[component]
pub fn DropdownMenuShortcut(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_SHORTCUT, &caller_classes])
    };
    view! {
        <span data-slot="dropdown-menu-shortcut" class=classes>
            {children()}
        </span>
    }
}

/// A submenu: a `DropdownMenuSubTrigger` among the items and its
/// `DropdownMenuSubContent`.
#[component]
pub fn DropdownMenuSub(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    view! {
        <MenuSubmenuRoot open=open default_open=default_open nostrip:on_open_change=on_open_change>
            {children()}
        </MenuSubmenuRoot>
    }
}

/// The item that opens a submenu, with a chevron at its end.
#[component]
pub fn DropdownMenuSubTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Lines the item up with the text of items that show an icon.
    #[prop(optional)]
    inset: bool,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_ITEM, SUB_TRIGGER, &caller_classes])
    });
    view! {
        <MenuSubmenuTrigger
            class=classes
            disabled=disabled
            attr:data-slot="dropdown-menu-sub-trigger"
            attr:data-inset=inset_attribute(inset)
        >
            {children()}
            <ChevronRightIcon class=CHEVRON />
        </MenuSubmenuTrigger>
    }
}

/// The popup of a submenu, beside its trigger.
#[component]
pub fn DropdownMenuSubContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional, default = 2.0)] side_offset: f64,
    #[prop(optional, default = -4.0)] align_offset: f64,
    children: ChildrenFn,
) -> impl IntoView {
    let placement = ContentPlacement {
        side: Side::Right,
        side_offset,
        align: Align::Start,
        align_offset,
    };
    let classes = MaybeProp::derive(move || {
        let caller_classes = caller_classes(class);
        let joined = cn(&[SUB_CONTENT, &caller_classes]);
        Some(joined)
    });
    menu_content("dropdown-menu-sub-content", placement, classes, children)
}
