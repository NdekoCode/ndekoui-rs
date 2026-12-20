//! The context the calendar's events are dragged in. Moving an event by
//! dragging it is not drawn in this port: a click on an event opens it, and
//! a click on a free cell or slot plans one there.

use dioxus::prelude::*;

/// Holds the header, the views and the dialog of the calendar, as React's
/// drag and drop context does. With dragging not drawn, it renders its
/// children as they are.
#[component]
pub fn CalendarDndProvider(children: Element) -> Element {
    rsx! {
        {children}
    }
}
