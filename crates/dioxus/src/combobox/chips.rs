//! The chips of a combobox with several values, as Base UI's
//! `Combobox.Chips`, `Combobox.Chip` and `Combobox.ChipRemove`.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::combobox::{ChipFocus, ChipKey, chip_key_down};
use ndekoui_core::popup::OpenChangeReason;

use super::input::{chip_prefix, focus_chip, press_input_area};
use super::{Combobox, TRUE, key_interaction, use_combobox};
use crate::button::Button;
use crate::id::use_id;

const TOOLBAR: &str = "toolbar";
const ENTER: &str = "Enter";
const SPACE: &str = " ";

static NEXT_CHIP: AtomicU64 = AtomicU64::new(0);

/// What a chip tells its remove button.
#[derive(Clone, Copy)]
struct ChipState {
    number: u64,
}

/// The box around the chips, as Base UI's `Combobox.Chips`: a toolbar
/// once a value is chosen, and a press on it reaches the input.
#[component]
pub fn ComboboxChips(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let combobox = use_combobox().combobox;
    let has_values = combobox.has_value();
    let role = has_values.then_some(TOOLBAR);
    let made_id = use_id();
    let mut in_page = use_signal(|| false);
    let mounted_id = made_id.clone();
    let mounted = move |_event: MountedEvent| {
        in_page.set(true);
        let mut held = combobox.chips_id;
        held.set(Some(mounted_id.clone()));
    };
    use_drop(move || {
        let mut held = combobox.chips_id;
        let _ = held.try_write().map(|mut id| *id = None);
    });
    let id = in_page().then_some(made_id);
    let mouse_down = move |event: MouseEvent| {
        event.stop_propagation();
        press_input_area(combobox, &event);
    };
    rsx! {
        div {
            id,
            role,
            class,
            onmounted: mounted,
            onmousedown: mouse_down,
            ..attributes,
            {children}
        }
    }
}

/// A chosen value, as Base UI's `Combobox.Chip`: the arrow keys move
/// between the chips and back to the input, and Backspace or Delete takes
/// its value out.
#[component]
pub fn ComboboxChip(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let combobox = use_combobox().combobox;
    let number = use_hook(|| NEXT_CHIP.fetch_add(1, Ordering::Relaxed));
    use_hook(move || {
        let mut chips = combobox.chips;
        chips.write().push(number);
    });
    use_drop(move || {
        let mut chips = combobox.chips;
        let _ = chips
            .try_write()
            .map(|mut held| held.retain(|kept| *kept != number));
    });
    let mut in_page = use_signal(|| false);
    let mounted = move |_event: MountedEvent| in_page.set(true);
    let prefix = chip_prefix(combobox);
    let mark = in_page().then(|| format!("{prefix}{number}"));
    let is_disabled = (combobox.disabled)();
    let aria_disabled = is_disabled.then_some(TRUE);
    let aria_readonly = combobox.read_only.then_some(TRUE);
    let key_down = move |event: KeyboardEvent| chip_key(combobox, number, &event);
    use_context_provider(|| ChipState { number });
    rsx! {
        div {
            tabindex: -1,
            "aria-disabled": aria_disabled,
            "aria-readonly": aria_readonly,
            class,
            "data-ndekoui-combobox-chip": mark,
            onmounted: mounted,
            onkeydown: key_down,
            ..attributes,
            {children}
        }
    }
}

fn chip_index(combobox: Combobox, number: u64) -> Option<usize> {
    let chips = combobox.chips.peek();
    chips.iter().position(|kept| *kept == number)
}

fn chip_key(combobox: Combobox, number: u64, event: &KeyboardEvent) {
    let is_disabled = *combobox.disabled.peek();
    let ignores = is_disabled || combobox.read_only;
    if ignores {
        return;
    }
    let Some(index) = chip_index(combobox, number) else {
        return;
    };
    let key = event.key().to_string();
    let held = event.modifiers();
    let ctrl = held.ctrl();
    let meta = held.meta();
    let alt = held.alt();
    let has_command = ctrl || meta || alt;
    let chip_count = combobox.chips.peek().len();
    let value_count = combobox.values.peek().len();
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
        combobox.set_open(
            true,
            OpenChangeReason::ListNavigation,
            key_interaction(),
            false,
        );
    }
    match action.focus {
        ChipFocus::Stay => {}
        ChipFocus::Chip(next) => focus_chip(combobox, next),
        ChipFocus::Input => combobox.focus_input(),
    }
}

/// The button that takes a chip's value out, as Base UI's
/// `Combobox.ChipRemove`.
#[component]
pub fn ComboboxChipRemove(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let combobox = use_combobox().combobox;
    let state = try_use_context::<ChipState>();
    let state = state.expect("ComboboxChipRemove is drawn inside ComboboxChip");
    let number = state.number;
    let from_root = (combobox.disabled)();
    let locked = disabled || from_root;
    let is_disabled = locked || combobox.read_only;
    let mouse_down = move |event: MouseEvent| {
        event.stop_propagation();
        event.prevent_default();
    };
    let click = move |event: MouseEvent| {
        remove_chip(combobox, number);
        event.stop_propagation();
    };
    let key_down = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let is_enter = key == ENTER;
        let is_space = key == SPACE;
        let removes = is_enter || is_space;
        if !removes {
            return;
        }
        remove_chip(combobox, number);
        event.prevent_default();
        event.stop_propagation();
    };
    rsx! {
        Button {
            class,
            disabled: is_disabled,
            focusable_when_disabled: true,
            tabindex: -1,
            onmousedown: mouse_down,
            onclick: click,
            onkeydown: key_down,
            attributes,
            {children}
        }
    }
}

fn remove_chip(combobox: Combobox, number: u64) {
    let Some(index) = chip_index(combobox, number) else {
        return;
    };
    let values = combobox.values.peek().clone();
    let removed = values.get(index).cloned();
    let active_value = active_value_of(combobox);
    let clears_highlight = removed.is_some() && removed == active_value;
    if clears_highlight {
        combobox.highlight(None);
    }
    combobox.remove_value_at(index);
    combobox.focus_input();
}

/// The value of the highlighted item.
fn active_value_of(combobox: Combobox) -> Option<String> {
    let active = (*combobox.active.peek())?;
    let items = combobox.items.peek();
    let mark = items.get(active)?.mark.clone();
    drop(items);
    let values = combobox.item_values.peek();
    let found = values.iter().find(|entry| entry.mark == mark)?;
    Some(found.value.clone())
}
