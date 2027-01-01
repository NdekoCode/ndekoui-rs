#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::ClickEvent;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::preview_card::{
    PreviewCardPopup, PreviewCardPortal, PreviewCardPositioner, PreviewCardStore,
    PreviewCardTrigger,
};

pub use ndekoui_gpui::popup::OpenChangeReason;
pub use ndekoui_gpui::position::{Align, Side};
pub use ndekoui_gpui::preview_card::PreviewCardRoot as HoverCard;

use crate::components::lib::recipes::popup_motion;
use crate::components::ui::tooltip::PopupArrow;

ndekoui_gpui::control! {
    HoverCardTrigger as "hover-card-trigger" {
        options {
            delay: u32,
            close_delay: u32,
        }
        texts { href }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for HoverCardTrigger {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        PreviewCardTrigger::new()
            .attributes(self.attributes)
            .look(self.look)
            .when_some(self.delay, PreviewCardTrigger::delay)
            .when_some(self.close_delay, PreviewCardTrigger::close_delay)
            .when_some(self.href, PreviewCardTrigger::href)
            .when_some(self.on_click, |trigger, on_click| {
                trigger.on_click(move |event| on_click.call(event))
            })
            .children(self.children)
    }
}

fn hover_card_popup() -> Look {
    Look::new()
        .surface_raised()
        .relative()
        .w_64()
        .rounded(theme().radius_xl)
        .p_4()
        .text_size(px(13.0))
}

ndekoui_gpui::control! {
    HoverCardContent as "hover-card-content" {
        props {
            side: Side = Side::Bottom,
            side_offset: f64 = 6.0,
            align: Align = Align::Center,
            align_offset: f64 = 0.0,
            show_arrow: bool = false,
        }
    }
}

impl RenderOnce for HoverCardContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_context::<PreviewCardStore>(window, cx).intent.layer;
        let popup = PreviewCardPopup::new()
            .attributes(self.attributes)
            .look(cn([hover_card_popup(), popup_motion(), self.look]))
            .children(self.children)
            .when(self.show_arrow, |popup| {
                popup.child(PopupArrow::new(layer, |_| theme().popover))
            });
        let positioner = PreviewCardPositioner::new()
            .side(self.side)
            .side_offset(self.side_offset)
            .align(self.align)
            .align_offset(self.align_offset)
            .child(popup);
        PreviewCardPortal::new().child(positioner)
    }
}
