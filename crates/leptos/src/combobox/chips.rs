//! The chips of a combobox with several values.

use std::sync::atomic::{AtomicU64, Ordering};

use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_core::combobox::{ChipFocus, ChipKey, chip_key_down};
use ndekoui_core::popup::OpenChangeReason;
use web_sys::{Element, Event};

use super::input::{SlotNode, focus_chip, press_input_area};
use super::{Combobox, Entry, TRUE, use_combobox};
use crate::button::Button;

const TOOLBAR: &str = "toolbar";

/// The number of the next chip, which keeps it apart from the others.
static NEXT_CHIP: AtomicU64 = AtomicU64::new(0);

/// What a chip's remove button reads.
#[derive(Clone, Copy)]
struct ChipState {
    number: u64,
}

/// The box that holds the chips and the input, as Base UI's
/// `Combobox.Chips`: a toolbar while values are chosen, and a press on it
/// focuses the input and opens the list. Attributes given to it land on
/// its `<div>`.
#[component]
pub fn ComboboxChips(
    /// The box's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let combobox = use_combobox().combobox;
    let role = move || {
        let has_values = combobox.has_value();
        has_values.then_some(TOOLBAR)
    };
    let node = SlotNode {
        element: combobox.chips_container,
    };
    on_cleanup(move || {
        let _ = combobox.chips_container.try_set(None);
    });
    let mouse_down = move |event: ev::MouseEvent| {
        press_input_area(combobox, &event, |_| false);
    };
    view! {
        <AttributeInterceptor let:attrs>
            <div
                node_ref=node
                role={role}
                {..attrs}
                class=move || class.get()
                on:mousedown=mouse_down
            >
                {children()}
            </div>
        </AttributeInterceptor>
    }
}

/// One chosen value, as Base UI's `Combobox.Chip`: the arrow keys step
/// between chips and back to the input, Backspace or Delete removes it.
/// Attributes given to it land on its `<div>`.
#[component]
pub fn ComboboxChip(
    /// The chip's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The chip's `<div>`, for a caller that moves it, as a chip drawn as
    /// a `motion.div`; else one the chip keeps.
    #[prop(optional)]
    node_ref: Option<NodeRef<html::Div>>,
    children: ChildrenFn,
) -> impl IntoView {
    let combobox = use_combobox().combobox;
    let number = NEXT_CHIP.fetch_add(1, Ordering::Relaxed);
    let node = node_ref.unwrap_or_default();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(loaded) = node.get() else {
            return;
        };
        let element: Element = loaded.into();
        let entry = Entry {
            number,
            element,
            value: String::new(),
        };
        super::join_entry(combobox.chips, entry);
    });
    on_cleanup(move || super::leave_entry(combobox.chips, number));
    let aria_disabled = move || {
        let is_disabled = combobox.disabled.get();
        is_disabled.then_some(TRUE)
    };
    let aria_readonly = combobox.read_only.then_some(TRUE);
    let key_down = move |event: ev::KeyboardEvent| chip_key(combobox, number, &event);
    let state = ChipState { number };
    view! {
        <AttributeInterceptor let:attrs>
            <div
                node_ref=node
                tabindex=-1
                aria-disabled=aria_disabled
                aria-readonly={aria_readonly}
                {..attrs}
                class=move || class.get()
                on:keydown=key_down
            >
                {
                    let children = children.clone();
                    view! { <Provider value=state>{children()}</Provider> }
                }
            </div>
        </AttributeInterceptor>
    }
}

/// The place of the chip among the drawn chips.
fn chip_index(combobox: Combobox, number: u64) -> Option<usize> {
    combobox
        .chips
        .with_untracked(|entries| entries.iter().position(|entry| entry.number == number))
}

/// A key on a chip, as Base UI's `ComboboxChip`.
fn chip_key(combobox: Combobox, number: u64, event: &ev::KeyboardEvent) {
    let is_disabled = combobox.disabled.get_untracked();
    let ignores = is_disabled || combobox.read_only;
    if ignores {
        return;
    }
    let Some(index) = chip_index(combobox, number) else {
        return;
    };
    let key = event.key();
    let ctrl = event.ctrl_key();
    let meta = event.meta_key();
    let alt = event.alt_key();
    let has_command = ctrl || meta || alt;
    let chip_count = combobox.chips.with_untracked(Vec::len);
    let value_count = combobox.values.with_untracked(Vec::len);
    let action = chip_key_down(ChipKey {
        key: &key,
        has_command_modifier: has_command,
        index,
        chip_count,
        value_count,
        is_rtl: false,
    });
    if action.prevents_default {
        event.prevent_default();
    }
    if action.stops {
        event.stop_propagation();
    }
    if action.removes {
        combobox.highlight(None);
        combobox.remove_value_at(index);
    }
    if action.opens {
        let as_event: &Event = event.as_ref();
        combobox.set_open(
            true,
            OpenChangeReason::ListNavigation,
            Some(as_event.clone()),
            false,
        );
    }
    match action.focus {
        ChipFocus::Stay => {}
        ChipFocus::Chip(next) => focus_chip(combobox, next),
        ChipFocus::Input => combobox.focus_input(),
    }
}

/// The button that takes its chip's value out, as Base UI's
/// `Combobox.ChipRemove`, then gives the focus to the input. Attributes
/// given to it land on its `<button>`.
#[component]
pub fn ComboboxChipRemove(
    /// The button's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the button ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let combobox = use_combobox().combobox;
    let state = use_context::<ChipState>();
    let state = state.expect("ComboboxChipRemove is drawn inside ComboboxChip");
    let number = state.number;
    let is_disabled = Signal::derive(move || {
        let own = disabled.get();
        let shared = combobox.disabled.get();
        let locked = own || shared;
        locked || combobox.read_only
    });
    let on_mouse_down = Callback::new(move |event: ev::MouseEvent| {
        event.prevent_default();
    });
    let on_click = Callback::new(move |event: ev::MouseEvent| {
        remove_chip(combobox, number);
        event.stop_propagation();
    });
    let on_key_down = Callback::new(move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_enter = key == "Enter";
        let is_space = key == " ";
        let removes = is_enter || is_space;
        if !removes {
            return;
        }
        remove_chip(combobox, number);
        event.prevent_default();
        event.stop_propagation();
    });
    view! {
        <Button
            class=class
            disabled=is_disabled
            focusable_when_disabled=true
            tabindex=-1
            on_mouse_down=on_mouse_down
            on_click=on_click
            on_key_down=on_key_down
        >
            {children()}
        </Button>
    }
}

/// Takes the chip's value out, clears a highlight on its item, and gives
/// the focus to the input.
fn remove_chip(combobox: Combobox, number: u64) {
    let Some(index) = chip_index(combobox, number) else {
        return;
    };
    let removed = combobox
        .values
        .with_untracked(|values| values.get(index).cloned());
    let active = combobox.active.get_untracked();
    let active_value = active.and_then(|active| {
        combobox
            .items_drawn
            .with_untracked(|entries| entries.get(active).map(|entry| entry.value.clone()))
    });
    let clears_highlight = removed.is_some() && removed == active_value;
    if clears_highlight {
        combobox.highlight(None);
    }
    combobox.remove_value_at(index);
    combobox.focus_input();
}
