use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;
use ndekoui_dioxus::cn;
pub use ndekoui_dioxus::scroll_area::EdgeThresholds;
use ndekoui_dioxus::scroll_area::{
    ScrollAreaCorner, ScrollAreaRoot, ScrollAreaScrollbar, ScrollAreaThumb, ScrollAreaViewport,
};

const SCROLL_AREA_CLASS: &str = "relative min-h-0 overflow-hidden";

const VIEWPORT_CLASS: &str = "focus-visible:ring-ring/25 size-full overscroll-contain rounded-[inherit] outline-none focus-visible:ring-[3px]";

const SCROLLBAR_CLASS: &str = "flex touch-none p-0.5 opacity-0 transition-opacity duration-150 select-none data-hovering:opacity-100 data-scrolling:opacity-100";

const SCROLLBAR_ORIENTATION_CLASS: &str = "data-[orientation=horizontal]:h-2.5 data-[orientation=horizontal]:flex-col data-[orientation=vertical]:w-2.5";

const THUMB_CLASS: &str =
    "bg-foreground/20 hover:bg-foreground/30 relative flex-1 rounded-full transition-colors";

/// An area that scrolls its content with thin scrollbars of its own, which
/// show while the pointer is over it or it scrolls.
#[component]
pub fn ScrollArea(
    #[props(into)] class: Option<String>,
    #[props(into)] style: Option<String>,
    /// How far content must hide past an edge to count as overflowing it.
    overflow_edge_threshold: Option<EdgeThresholds>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SCROLL_AREA_CLASS, &caller_classes]);

    rsx! {
        ScrollAreaRoot {
            class: classes,
            style,
            overflow_edge_threshold,
            attributes,
            "data-slot": "scroll-area",
            ScrollAreaViewport { class: VIEWPORT_CLASS, "data-slot": "scroll-area-viewport", {children} }
            ScrollBar { orientation: Orientation::Vertical }
            ScrollBar { orientation: Orientation::Horizontal }
            ScrollAreaCorner {}
        }
    }
}

/// A scrollbar of the `ScrollArea` around it, with its thumb.
#[component]
pub fn ScrollBar(
    #[props(default = Orientation::Vertical)] orientation: Orientation,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        SCROLLBAR_CLASS,
        SCROLLBAR_ORIENTATION_CLASS,
        &caller_classes,
    ]);

    rsx! {
        ScrollAreaScrollbar {
            orientation,
            class: classes,
            attributes,
            "data-slot": "scroll-area-scrollbar",
            ScrollAreaThumb { class: THUMB_CLASS }
        }
    }
}
