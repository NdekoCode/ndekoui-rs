#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::default_slot::DefaultSlot;
pub use ndekoui_leptos::preview_card::{Align, OpenChangeReason, Side};
use ndekoui_leptos::preview_card::{
    PreviewCardArrow, PreviewCardPopup, PreviewCardPortal, PreviewCardPositioner, PreviewCardRoot,
    PreviewCardTrigger,
};

use crate::components::lib::recipes::POPUP_TRANSITION;

const ARROW: &str = "fill-popover stroke-border flex data-[side=bottom]:-top-[6px] data-[side=left]:-right-[9px] data-[side=left]:rotate-90 data-[side=right]:-left-[9px] data-[side=right]:-rotate-90 data-[side=top]:-bottom-[6px] data-[side=top]:rotate-180";

/// A card that previews what a link points to.
#[component]
pub fn HoverCard(
    #[prop(optional, into)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(optional, into)] on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    children: Children,
) -> impl IntoView {
    view! {
        <PreviewCardRoot open=open default_open=default_open nostrip:on_open_change=on_open_change>
            {children()}
        </PreviewCardRoot>
    }
}

/// The link that opens the card. Attributes added with `attr:`, such as
/// its `href`, land on it.
#[component]
pub fn HoverCardTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional, into)] delay: Option<u32>,
    #[prop(optional, into)] close_delay: Option<u32>,
    children: Children,
) -> impl IntoView {
    let slot = DefaultSlot::new("hover-card-trigger");
    slot.wrap(view! {
        <PreviewCardTrigger
            class=class
            nostrip:delay=delay
            nostrip:close_delay=close_delay
            attr:data-slot=slot.value()
        >
            {children()}
        </PreviewCardTrigger>
    })
}

/// The card, placed against its link, with an optional arrow.
#[component]
pub fn HoverCardContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Signal::stored(Side::Bottom))] side: Signal<Side>,
    #[prop(into, default = Signal::stored(6.0))] side_offset: Signal<f64>,
    #[prop(into, default = Signal::stored(Align::Center))] align: Signal<Align>,
    #[prop(into, optional)] align_offset: Signal<f64>,
    #[prop(optional)] show_arrow: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let popup_classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            "surface-raised w-64 rounded-xl p-4 text-[13px] outline-none",
            POPUP_TRANSITION,
            &caller_classes,
        ])
    });
    view! {
        <PreviewCardPortal>
            {
                let children = children.clone();
                view! {
                    <PreviewCardPositioner
                        side=side
                        side_offset=side_offset
                        align=align
                        align_offset=align_offset
                        class="z-50"
                    >
                        <PreviewCardPopup class=popup_classes attr:data-slot="hover-card-content">
                            {children()}
                            {show_arrow.then(card_arrow)}
                        </PreviewCardPopup>
                    </PreviewCardPositioner>
                }
            }
        </PreviewCardPortal>
    }
}

fn card_arrow() -> impl IntoView {
    view! {
        <PreviewCardArrow class=ARROW>
            <svg width="12" height="6" viewBox="0 0 12 6" aria-hidden="true">
                <path d="M0 6 6 0l6 6Z" stroke="none" />
                <polyline points="0,6 6,0.5 12,6" fill="none" stroke-width="1" />
            </svg>
        </PreviewCardArrow>
    }
}
