use dioxus::prelude::*;

const COLLAPSE: &str = "grid grid-rows-[1fr] opacity-100 transition-[grid-template-rows,opacity] duration-200 ease-(--ease-out-strong) data-[shown=false]:grid-rows-[0fr] data-[shown=false]:opacity-0 motion-reduce:transition-none";

/// Dioxus writes `inert="false"` for `false`, which the browser reads as inert too, so a shown
/// row has no attribute at all.
fn inert_of(is_shown: bool) -> Option<bool> {
    if is_shown {
        return None;
    }
    Some(true)
}

/// Rows that come and go while a list is filtered stay in the page: a closed row has no height,
/// no opacity and takes no focus, so the others close ranks and nothing is mounted again.
#[component]
pub fn Collapse(is_shown: bool, children: Element) -> Element {
    let row_inert = inert_of(is_shown);
    rsx! {
        div { "data-shown": "{is_shown}", inert: row_inert, class: COLLAPSE,
            div { class: "min-h-0 overflow-hidden", {children} }
        }
    }
}
