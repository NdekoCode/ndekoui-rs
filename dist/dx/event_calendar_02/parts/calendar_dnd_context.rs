use dioxus::prelude::*;

#[component]
pub fn CalendarDndProvider(children: Element) -> Element {
    rsx! {
        {children}
    }
}
