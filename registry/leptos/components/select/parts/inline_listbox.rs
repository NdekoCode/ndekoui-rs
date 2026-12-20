//! A list of options drawn inline next to its trigger, which keeps the
//! focus and names the highlighted row.

use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::{HtmlDivElement, Node};
use ndekoui_leptos::cn;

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

fn mark_state_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "scale-100 opacity-100";
    }
    "scale-75 opacity-0 duration-100"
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
pub fn option_value_at(
    listbox: Option<HtmlDivElement>,
    options: &[ListOption],
    x: f64,
    y: f64,
) -> Option<&'static str> {
    let listbox = listbox?;
    let hit = document().element_from_point(x as f32, y as f32)?;
    let closest = hit.closest("[data-option]").ok();
    let option = closest.flatten()?;
    let option_node: &Node = &option;
    let is_inside = listbox.contains(Some(option_node));
    if !is_inside {
        return None;
    }
    let value = option.get_attribute("data-option")?;
    let found = options.iter().find(|candidate| candidate.value == value);
    found.map(|candidate| candidate.value)
}

/// The list: each row says whether it is the value, and the highlighted
/// row carries `data-highlighted`.
#[component]
pub fn InlineListbox(
    #[prop(into)] id: String,
    #[prop(into)] label: String,
    options: &'static [ListOption],
    #[prop(into)] value: Signal<&'static str>,
    #[prop(into)] highlighted: Signal<Option<&'static str>>,
    on_highlight: Callback<Option<&'static str>>,
    on_pick: Callback<&'static str>,
    #[prop(optional)] listbox_ref: Option<NodeRef<Div>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let listbox_ref = listbox_ref.unwrap_or_default();
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[LISTBOX, &caller_classes])
    };
    let row_class = cn(&[MENU_ITEM, OPTION]);
    let rows = options
        .iter()
        .map(|option| {
            let option = *option;
            let option_id = option_id_of(&id, option.value);
            let is_selected = move || value.get() == option.value;
            let is_highlighted = move || highlighted.get() == Some(option.value);
            let selected_text = move || is_selected().to_string();
            let highlight = move || highlight_attribute_of(is_highlighted());
            let mark_class = Signal::derive(move || {
                let state = mark_state_of(is_selected());
                cn(&[MARK, state])
            });
            let highlight_row = move |_| on_highlight.run(Some(option.value));
            let pick_row = move |_| on_pick.run(option.value);
            view! {
                <div
                    id=option_id
                    role="option"
                    aria-selected=selected_text
                    data-option=option.value
                    data-highlighted=highlight
                    on:pointermove=highlight_row
                    on:click=pick_row
                    class=row_class.clone()
                >
                    {option.label}
                    <SelectedMark class=mark_class />
                </div>
            }
        })
        .collect_view();
    view! {
        <div node_ref=listbox_ref id=id role="listbox" aria-label=label class=classes>
            {rows}
        </div>
    }
}
