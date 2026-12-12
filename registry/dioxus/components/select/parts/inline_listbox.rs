//! A list of options drawn inline next to its trigger, which keeps the
//! focus and names the highlighted row.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::selected_mark::SelectedMark;

/// One row of the list.
#[derive(Clone, Copy, PartialEq)]
pub struct ListOption {
    pub value: &'static str,
    pub label: &'static str,
}

/// A row is `h-8` and the list is `p-1`: a list that opens around its
/// trigger lines the rows up with these.
pub const OPTION_HEIGHT_PX: f64 = 32.0;

pub const LISTBOX_PADDING_PX: f64 = 4.0;

const MARK: &str =
    "absolute right-1.5 transition-[scale,opacity] duration-150 ease-(--ease-out-strong)";
const LISTBOX: &str = "surface-raised rounded-xl p-1 outline-none";
const OPTION: &str = "cursor-pointer pr-8";

/// Finds the row under a point of the page, inside the list marked
/// `__LIST__`.
const OPTION_AT: &str = r#"
const listbox = document.getElementById("__LIST__");
if (!listbox) {
  return null;
}
const hit = document.elementFromPoint(__X__, __Y__);
const option = hit ? hit.closest("[data-option]") : null;
if (!option || !listbox.contains(option)) {
  return null;
}
return option.dataset.option ?? null;
"#;

fn mark_state_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "scale-100 opacity-100";
    }
    "scale-75 opacity-0 duration-100"
}

fn bool_text(is_set: bool) -> &'static str {
    if is_set {
        return "true";
    }
    "false"
}

fn highlight_attribute_of(is_highlighted: bool) -> Option<&'static str> {
    if is_highlighted {
        return Some("");
    }
    None
}

pub fn option_id_of(list_id: &str, value: &str) -> String {
    format!("{list_id}-{value}")
}

pub fn index_of_option(options: &[ListOption], value: &str) -> Option<usize> {
    options.iter().position(|option| option.value == value)
}

pub fn label_of_value(options: &[ListOption], value: &str) -> &'static str {
    let found = options.iter().find(|candidate| candidate.value == value);
    let Some(option) = found else {
        return "";
    };
    option.label
}

fn index_below(current: Option<usize>, last_index: usize) -> usize {
    let Some(current) = current else {
        return 0;
    };
    let next = current + 1;
    next.min(last_index)
}

fn index_above(current: Option<usize>) -> usize {
    let Some(current) = current else {
        return 0;
    };
    current.saturating_sub(1)
}

/// The row a key moves the highlight to, if the key moves it.
pub fn next_highlight_of(
    options: &[ListOption],
    current: Option<&str>,
    key: &str,
) -> Option<&'static str> {
    let last_index = options.len().checked_sub(1)?;
    let current_index = current.and_then(|current| index_of_option(options, current));
    let index = match key {
        "ArrowDown" => index_below(current_index, last_index),
        "ArrowUp" => index_above(current_index),
        "Home" => 0,
        "End" => last_index,
        _ => return None,
    };
    Some(options[index].value)
}

/// With the pointer captured by the trigger, the row under it has to be
/// found by position.
pub async fn option_value_at(
    list_id: &str,
    options: &[ListOption],
    x: f64,
    y: f64,
) -> Option<&'static str> {
    let script = OPTION_AT.replace("__LIST__", list_id);
    let script = script.replace("__X__", &x.to_string());
    let script = script.replace("__Y__", &y.to_string());
    let answer = document::eval(&script).join::<Option<String>>().await;
    let value = answer.ok().flatten()?;
    let found = options.iter().find(|candidate| candidate.value == value);
    found.map(|candidate| candidate.value)
}

/// The list: each row says whether it is the value, and the highlighted
/// row carries `data-highlighted`.
#[component]
pub fn InlineListbox(
    #[props(into)] id: String,
    #[props(into)] label: String,
    options: &'static [ListOption],
    value: &'static str,
    highlighted: Option<&'static str>,
    on_highlight: Callback<Option<&'static str>>,
    on_pick: Callback<&'static str>,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[LISTBOX, &caller_classes]);
    let row_class = cn(&[MENU_ITEM, OPTION]);
    rsx! {
        div {
            id: "{id}",
            role: "listbox",
            "aria-label": label,
            class: classes,
            for option in options.iter().copied() {
                div {
                    key: "{option.value}",
                    id: option_id_of(&id, option.value),
                    role: "option",
                    "aria-selected": bool_text(option.value == value),
                    "data-option": option.value,
                    "data-highlighted": highlight_attribute_of(highlighted == Some(option.value)),
                    onpointermove: move |_| on_highlight.call(Some(option.value)),
                    onclick: move |_| on_pick.call(option.value),
                    class: row_class.clone(),
                    "{option.label}"
                    SelectedMark { class: cn(&[MARK, mark_state_of(option.value == value)]) }
                }
            }
        }
    }
}
