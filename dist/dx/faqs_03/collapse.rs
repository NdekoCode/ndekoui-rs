use dioxus::prelude::*;

const COLLAPSE: &str = "grid grid-rows-[1fr] opacity-100 transition-[grid-template-rows,opacity] duration-200 ease-(--ease-out-strong) data-[shown=false]:grid-rows-[0fr] data-[shown=false]:opacity-0 motion-reduce:transition-none";

fn inert_of(is_shown: bool) -> Option<bool> {
    if is_shown {
        return None;
    }
    Some(true)
}

#[component]
pub fn Collapse(is_shown: bool, children: Element) -> Element {
    let row_inert = inert_of(is_shown);
    rsx! {
        div { "data-shown": "{is_shown}", inert: row_inert, class: COLLAPSE,
            div { class: "min-h-0 overflow-hidden", {children} }
        }
    }
}
