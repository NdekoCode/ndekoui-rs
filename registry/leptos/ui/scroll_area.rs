use leptos::prelude::*;
use ndekoui_leptos::Orientation;
use ndekoui_leptos::cn;
pub use ndekoui_leptos::scroll_area::EdgeThresholds;
use ndekoui_leptos::scroll_area::{
    DisableScrollbarStyle, ScrollAreaCorner, ScrollAreaRoot, ScrollAreaScrollbar, ScrollAreaThumb,
    ScrollAreaViewport,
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
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] style: MaybeProp<String>,
    /// How far content must hide past an edge to count as overflowing it.
    #[prop(into, optional)]
    overflow_edge_threshold: MaybeProp<EdgeThresholds>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SCROLL_AREA_CLASS, &caller_classes])
    });

    view! {
        <DisableScrollbarStyle />
        <ScrollAreaRoot
            class=classes
            style=style
            overflow_edge_threshold=overflow_edge_threshold
            attr:data-slot="scroll-area"
        >
            <ScrollAreaViewport class=VIEWPORT_CLASS attr:data-slot="scroll-area-viewport">
                {children()}
            </ScrollAreaViewport>
            <ScrollBar orientation=Orientation::Vertical />
            <ScrollBar orientation=Orientation::Horizontal />
            <ScrollAreaCorner />
        </ScrollAreaRoot>
    }
}

/// A scrollbar of the `ScrollArea` around it, with its thumb.
#[component]
pub fn ScrollBar(
    #[prop(default = Orientation::Vertical)] orientation: Orientation,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            SCROLLBAR_CLASS,
            SCROLLBAR_ORIENTATION_CLASS,
            &caller_classes,
        ])
    });

    view! {
        <ScrollAreaScrollbar
            orientation=orientation
            class=classes
            attr:data-slot="scroll-area-scrollbar"
        >
            <ScrollAreaThumb class=THUMB_CLASS />
        </ScrollAreaScrollbar>
    }
}
