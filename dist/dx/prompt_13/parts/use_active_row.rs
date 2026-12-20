//! Keeps the active row of a list in view as it changes.

use dioxus::prelude::*;

/// Scrolls the list itself, never the page: the list must be positioned
/// so `offsetTop` is measured from it.
const KEEP_ROW_IN_VIEW: &str = r#"
const [listId, rowId] = await dioxus.recv();
const list = document.getElementById(listId);
const row = document.getElementById(rowId);
if (!list || !row) {
  return;
}
const rowTop = row.offsetTop;
const rowBottom = rowTop + row.offsetHeight;
const viewTop = list.scrollTop;
const viewBottom = viewTop + list.clientHeight;
if (rowTop < viewTop) {
  list.scrollTop = rowTop;
  return;
}
if (rowBottom > viewBottom) {
  list.scrollTop = rowBottom - list.clientHeight;
}
"#;

/// Keeps the row `row_id` names in view inside the list `list_id` names,
/// scrolling the list and never the page.
pub fn use_active_row_in_view(list_id: &str, row_id: Option<String>) {
    let list = list_id.to_string();
    let follow = use_reactive((&list, &row_id), move |(list, row_id)| {
        let Some(row_id) = row_id else {
            return;
        };
        let script = document::eval(KEEP_ROW_IN_VIEW);
        let _ = script.send((list, row_id));
    });
    use_effect(follow);
}
