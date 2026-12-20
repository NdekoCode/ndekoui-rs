//! Moving through a list of options with the keyboard.

#![allow(dead_code, reason = "each item uses only some of the helpers")]

use leptos::web_sys::HtmlElement;

fn first_index_for(step: isize, count: usize) -> usize {
    if step > 0 {
        return 0;
    }
    count - 1
}

/// The row after a step through a list that wraps round, or the first one
/// when nothing is active.
pub fn wrapped_index_of(current: Option<usize>, step: isize, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let Some(current) = current else {
        let first = first_index_for(step, count);
        return Some(first);
    };
    let length = count as isize;
    let moved = current as isize + step;
    let wrapped = moved.rem_euclid(length);
    Some(wrapped as usize)
}

/// The highlighted row if it is still listed, otherwise the first one.
pub fn active_id_of(ids: &[String], highlighted: Option<&str>) -> Option<String> {
    let still_listed = ids.iter().any(|id| Some(id.as_str()) == highlighted);
    if still_listed {
        return highlighted.map(str::to_string);
    }
    ids.first().cloned()
}

/// Scrolls the list itself, never the page: `list` must be positioned so
/// `offsetTop` is measured from it.
pub fn keep_row_in_view(list: &HtmlElement, row: &HtmlElement) {
    let row_top = row.offset_top();
    let row_bottom = row_top + row.offset_height();
    let view_top = list.scroll_top();
    let view_bottom = view_top + list.client_height();
    if row_top < view_top {
        list.set_scroll_top(row_top);
        return;
    }
    if row_bottom > view_bottom {
        let top = row_bottom - list.client_height();
        list.set_scroll_top(top);
    }
}
