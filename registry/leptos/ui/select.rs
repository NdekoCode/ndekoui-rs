#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronDownIcon, ChevronUpIcon, ChevronsUpDownIcon};
use ndekoui_leptos::position::{Align, Side};
use ndekoui_leptos::select::{
    SelectGroup as SelectGroupPrimitive, SelectGroupLabel, SelectIcon,
    SelectItem as SelectItemPrimitive, SelectItemIndicator, SelectItemText, SelectList,
    SelectPopup, SelectPortal, SelectPositioner, SelectRoot, SelectScrollDownArrow,
    SelectScrollUpArrow, SelectTrigger as SelectTriggerPrimitive,
    SelectValue as SelectValuePrimitive,
};
use ndekoui_leptos::separator::Separator as SeparatorPrimitive;

pub use ndekoui_leptos::select::ItemLabel;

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

fn caller_classes(class: MaybeProp<String>) -> String {
    let caller_class = class.get();
    caller_class.unwrap_or_default()
}

/// A control that picks one value from a list. It draws the hidden input
/// that carries the value in a form.
#[component]
pub fn Select(
    /// The trigger's id; inside a field, the field gives one.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// The selected value, for a select the caller controls.
    #[prop(into, optional)]
    value: MaybeProp<Option<String>>,
    /// The value it starts with.
    #[prop(into, optional)]
    default_value: Option<String>,
    /// Runs when the user picks a value.
    #[prop(into, optional)]
    on_value_change: Option<Callback<Option<String>>>,
    /// Whether the list is open, for a select the caller controls.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Whether the list starts open.
    #[prop(optional)]
    default_open: bool,
    /// Runs when the list opens or closes.
    #[prop(into, optional)]
    on_open_change: Option<Callback<bool>>,
    /// The labels the trigger shows for the values.
    #[prop(into, optional)]
    items: Signal<Vec<ItemLabel>>,
    /// Draws the label the trigger shows for a value, for labels that are
    /// views.
    #[prop(into, optional)]
    label_view: Option<Callback<String, AnyView>>,
    /// The name of the value in a form.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Whether the user can browse the list but not change the value.
    #[prop(optional)]
    read_only: bool,
    /// Whether a form needs a value.
    #[prop(optional)]
    required: bool,
    /// Whether the open list locks the page's scroll and catches the
    /// presses outside it.
    #[prop(optional, default = true)]
    modal: bool,
    children: Children,
) -> impl IntoView {
    view! {
        <SelectRoot
            id=id
            value=value
            nostrip:default_value=default_value
            nostrip:on_value_change=on_value_change
            open=open
            default_open=default_open
            nostrip:on_open_change=on_open_change
            items=items
            nostrip:label_view=label_view
            name=name
            disabled=disabled
            read_only=read_only
            required=required
            modal=modal
        >
            {children()}
        </SelectRoot>
    }
}

/// The button that shows the value and opens the list. Its other
/// attributes reach the `<button>` through `attr:`.
#[component]
pub fn SelectTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<ControlSize>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] id: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let size_classes = size.get().class();
        let caller_classes = caller_classes(class);
        cn(&[
            CONTROL_RECIPE,
            size_classes,
            TRIGGER,
            TRIGGER_ICONS,
            &caller_classes,
        ])
    });
    // The trigger draws its content again as its attributes change.
    let children = StoredValue::new(children);
    view! {
        <SelectTriggerPrimitive class=classes disabled=disabled id=id attr:data-slot="select-trigger">
            {children.with_value(|children| children())}
            <SelectIcon class=ICON>
                <ChevronsUpDownIcon class=ICON_SIZE />
            </SelectIcon>
        </SelectTriggerPrimitive>
    }
}

/// The text of the value, or `placeholder` while none is picked.
#[component]
pub fn SelectValue(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[VALUE, &caller_classes])
    });
    view! {
        <SelectValuePrimitive
            class=classes
            placeholder=placeholder
            attr:data-slot="select-value"
        />
    }
}

/// The list that opens below the trigger, as wide as the trigger at
/// least.
#[component]
pub fn SelectContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] side: Option<Side>,
    #[prop(optional, default = 6.0)] side_offset: f64,
    #[prop(optional)] align: Option<Align>,
    children: ChildrenFn,
) -> impl IntoView {
    let side = side.unwrap_or(Side::Bottom);
    let align = align.unwrap_or(Align::Start);
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_POPUP, CONTENT, &caller_classes])
    });
    // The portal draws its content again each time the list opens.
    let children = StoredValue::new(children);
    view! {
        <SelectPortal>
            <SelectPositioner side=side side_offset=side_offset align=align class=POSITIONER>
                <SelectPopup class=classes attr:data-slot="select-content">
                    <SelectScrollUpArrow class=SCROLL_ARROW>
                        <ChevronUpIcon />
                    </SelectScrollUpArrow>
                    <SelectList>{children.with_value(|children| children())}</SelectList>
                    <SelectScrollDownArrow class=SCROLL_ARROW>
                        <ChevronDownIcon />
                    </SelectScrollDownArrow>
                </SelectPopup>
            </SelectPositioner>
        </SelectPortal>
    }
}

/// One option of the list, marked while it holds the value.
#[component]
pub fn SelectItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// The text typing matches, instead of the item's own text.
    #[prop(into, optional)]
    label: Option<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_ITEM, ITEM, &caller_classes])
    });
    view! {
        <SelectItemPrimitive
            value=value
            class=classes
            disabled=disabled
            nostrip:label=label
            attr:data-slot="select-item"
        >
            <SelectItemText class=ITEM_TEXT>{children()}</SelectItemText>
            <SelectItemIndicator class=ITEM_INDICATOR>
                <SelectedMark />
            </SelectItemIndicator>
        </SelectItemPrimitive>
    }
}

/// Options that belong together, for assistive technology.
#[component]
pub fn SelectGroup(children: Children) -> impl IntoView {
    view! { <SelectGroupPrimitive attr:data-slot="select-group">{children()}</SelectGroupPrimitive> }
}

/// The heading of a `SelectGroup`, which names it.
#[component]
pub fn SelectLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_LABEL, &caller_classes])
    });
    view! {
        <SelectGroupLabel class=classes attr:data-slot="select-label">
            {children()}
        </SelectGroupLabel>
    }
}

/// A line between groups of options.
#[component]
pub fn SelectSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_SEPARATOR, &caller_classes])
    });
    view! { <SeparatorPrimitive class=classes attr:data-slot="select-separator" /> }
}
