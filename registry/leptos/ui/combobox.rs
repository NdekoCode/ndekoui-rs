#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::combobox::{
    ComboboxChip as ComboboxChipPrimitive, ComboboxChipRemove as ComboboxChipRemovePrimitive,
    ComboboxChips as ComboboxChipsPrimitive, ComboboxClear as ComboboxClearPrimitive,
    ComboboxEmpty as ComboboxEmptyPrimitive, ComboboxGroup as ComboboxGroupPrimitive,
    ComboboxGroupLabel as ComboboxGroupLabelPrimitive, ComboboxIcon,
    ComboboxInput as ComboboxInputPrimitive, ComboboxInputGroup as ComboboxInputGroupPrimitive,
    ComboboxItem as ComboboxItemPrimitive, ComboboxItemIndicator,
    ComboboxList as ComboboxListPrimitive, ComboboxPopup, ComboboxPortal, ComboboxPositioner,
    ComboboxTrigger as ComboboxTriggerPrimitive,
};
use ndekoui_leptos::icons::{ChevronsUpDownIcon, XIcon};
use ndekoui_leptos::position::{Align, Side};
use ndekoui_leptos::separator::Separator as SeparatorPrimitive;

pub use ndekoui_leptos::combobox::{ComboboxRoot as Combobox, ComboboxValue, ItemLabel};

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

fn caller_classes(class: MaybeProp<String>) -> String {
    let caller_class = class.get();
    caller_class.unwrap_or_default()
}

/// The box around the input and its chips, drawn like a control. Its other
/// attributes reach the `<div>` through `attr:`.
#[component]
pub fn ComboboxInputGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[CONTROL_RECIPE, INPUT_GROUP, &caller_classes])
    });
    view! {
        <ComboboxInputGroupPrimitive class=classes attr:data-slot="combobox-input-group">
            {children()}
        </ComboboxInputGroupPrimitive>
    }
}

/// The text field that filters the list. Its other attributes reach the
/// `<input>` through `attr:`. `on_key_down` runs first on a key and, by
/// returning `true`, keeps the field's own handling from running.
#[component]
pub fn ComboboxInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_key_down: Option<Callback<leptos::ev::KeyboardEvent, bool>>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[INPUT, &caller_classes])
    });
    view! {
        <ComboboxInputPrimitive
            class=classes
            disabled=disabled
            nostrip:on_key_down=on_key_down
            attr:data-slot="combobox-input"
        />
    }
}

/// A small button beside the input that opens the list, a chevron unless
/// `children` draw something else.
#[component]
pub fn ComboboxTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[TRIGGER, &caller_classes])
    });
    let children = StoredValue::new(children);
    view! {
        <ComboboxTriggerPrimitive
            class=classes
            disabled=disabled
            attr:data-slot="combobox-trigger"
        >
            {move || draw_or_chevron(children)}
        </ComboboxTriggerPrimitive>
    }
}

fn draw_or_chevron(children: StoredValue<Option<ChildrenFn>>) -> AnyView {
    let drawn = children.with_value(|children| children.as_ref().map(|children| children()));
    let Some(drawn) = drawn else {
        return view! { <ChevronsUpDownIcon class=ICON_SIZE /> }.into_any();
    };
    drawn.into_any()
}

/// A trigger drawn like the select trigger: it shows the chosen value or
/// the placeholder and opens the list. Put the `ComboboxInput` inside
/// `ComboboxContent` to search from the popup.
#[component]
pub fn ComboboxSelectTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<ControlSize>,
    /// Shown while nothing is chosen. Ignored when children are given.
    #[prop(into, optional)]
    placeholder: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let size_classes = size.get().class();
        let caller_classes = caller_classes(class);
        cn(&[
            CONTROL_RECIPE,
            size_classes,
            SELECT_TRIGGER,
            SELECT_TRIGGER_ICONS,
            &caller_classes,
        ])
    });
    let children = StoredValue::new(children);
    view! {
        <ComboboxTriggerPrimitive
            class=classes
            disabled=disabled
            attr:data-slot="combobox-select-trigger"
        >
            <span data-slot="combobox-select-value" class=SELECT_VALUE>
                {move || chosen_value(children, placeholder)}
            </span>
            <ComboboxIcon class=SELECT_ICON>
                <ChevronsUpDownIcon class=ICON_SIZE />
            </ComboboxIcon>
        </ComboboxTriggerPrimitive>
    }
}

fn chosen_value(
    children: StoredValue<Option<ChildrenFn>>,
    placeholder: MaybeProp<String>,
) -> AnyView {
    let drawn = children.with_value(|children| children.as_ref().map(|children| children()));
    let Some(drawn) = drawn else {
        return view! { <ComboboxValue placeholder=placeholder /> }.into_any();
    };
    drawn.into_any()
}

/// A button that clears the value, named by `label`.
#[component]
pub fn ComboboxClear(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional, default = "Clear".to_string())] label: String,
    #[prop(into, optional)] disabled: Signal<bool>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[CLEAR, &caller_classes])
    });
    view! {
        <ComboboxClearPrimitive
            class=classes
            disabled=disabled
            attr:data-slot="combobox-clear"
            attr:aria-label=label
        >
            <XIcon class=ICON_SIZE />
        </ComboboxClearPrimitive>
    }
}

/// The row of chips, one per chosen value, with the input at its end.
#[component]
pub fn ComboboxChips(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[CHIPS, &caller_classes])
    });
    view! {
        <ComboboxChipsPrimitive class=classes attr:data-slot="combobox-chips">
            {children()}
        </ComboboxChipsPrimitive>
    }
}

/// One chosen value, drawn as a chip. `node_ref` hands its `<div>` to a
/// caller that moves it.
#[component]
pub fn ComboboxChip(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] node_ref: Option<NodeRef<leptos::html::Div>>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[CHIP, &caller_classes])
    });
    view! {
        <ComboboxChipPrimitive
            class=classes
            nostrip:node_ref=node_ref
            attr:data-slot="combobox-chip"
        >
            {children()}
        </ComboboxChipPrimitive>
    }
}

/// The button inside a chip that takes its value out.
#[component]
pub fn ComboboxChipRemove(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[CHIP_REMOVE, &caller_classes])
    });
    view! {
        <ComboboxChipRemovePrimitive
            class=classes
            disabled=disabled
            attr:data-slot="combobox-chip-remove"
        >
            <XIcon class=CHIP_REMOVE_ICON />
        </ComboboxChipRemovePrimitive>
    }
}

/// The popup that opens below the input, as wide as its anchor.
#[component]
pub fn ComboboxContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] side: Option<Side>,
    #[prop(optional, default = 6.0)] side_offset: f64,
    #[prop(optional)] align: Option<Align>,
    #[prop(optional)] align_offset: f64,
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
        <ComboboxPortal>
            <ComboboxPositioner
                side=side
                side_offset=side_offset
                align=align
                align_offset=align_offset
                class=POSITIONER
            >
                <ComboboxPopup class=classes attr:data-slot="combobox-content">
                    {children.with_value(|children| children())}
                </ComboboxPopup>
            </ComboboxPositioner>
        </ComboboxPortal>
    }
}

/// The text the popup shows while the query keeps no item.
#[component]
pub fn ComboboxEmpty(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[EMPTY, &caller_classes])
    });
    view! {
        <ComboboxEmptyPrimitive class=classes attr:data-slot="combobox-empty">
            {children()}
        </ComboboxEmptyPrimitive>
    }
}

/// The list of items: `each` draws one item from each item the query
/// keeps, or `children` draw the items.
#[component]
pub fn ComboboxList(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] each: Option<Callback<ItemLabel, AnyView>>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[LIST, &caller_classes])
    });
    view! {
        <ComboboxListPrimitive
            class=classes
            nostrip:each=each
            nostrip:children=children
            attr:data-slot="combobox-list"
        />
    }
}

/// One item of the list, marked while it holds a chosen value.
#[component]
pub fn ComboboxItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_ITEM, ITEM, &caller_classes])
    });
    view! {
        <ComboboxItemPrimitive
            value=value
            class=classes
            disabled=disabled
            attr:data-slot="combobox-item"
        >
            {children()}
            <ComboboxItemIndicator class=ITEM_INDICATOR>
                <SelectedMark />
            </ComboboxItemIndicator>
        </ComboboxItemPrimitive>
    }
}

/// Items that belong together, for assistive technology.
#[component]
pub fn ComboboxGroup(children: Children) -> impl IntoView {
    view! { <ComboboxGroupPrimitive attr:data-slot="combobox-group">{children()}</ComboboxGroupPrimitive> }
}

/// The heading of a `ComboboxGroup`, which names it.
#[component]
pub fn ComboboxGroupLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_LABEL, &caller_classes])
    });
    view! {
        <ComboboxGroupLabelPrimitive class=classes attr:data-slot="combobox-group-label">
            {children()}
        </ComboboxGroupLabelPrimitive>
    }
}

/// A line between groups of items.
#[component]
pub fn ComboboxSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = caller_classes(class);
        cn(&[MENU_SEPARATOR, &caller_classes])
    });
    view! { <SeparatorPrimitive class=classes attr:data-slot="combobox-separator" /> }
}
