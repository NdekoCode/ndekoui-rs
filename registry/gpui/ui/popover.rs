#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::ClickEvent;
use ndekoui_gpui::control;
use ndekoui_gpui::layer::{BareButton, ChooseFocus, bare_button, is_kept_by};
use ndekoui_gpui::popover::{
    PopoverDescription as PopoverDescriptionPrimitive, PopoverPopup, PopoverPortal,
    PopoverPositioner, PopoverTitle as PopoverTitlePrimitive, use_popover,
};
use ndekoui_gpui::prelude::*;

pub use ndekoui_gpui::focus_trap::InitialFocusTarget;
pub use ndekoui_gpui::popover::{PopoverRoot as Popover, PopoverTrigger};
pub use ndekoui_gpui::popup::{InteractionType, OpenChangeReason};
pub use ndekoui_gpui::position::{Align, Side};

use crate::components::lib::recipes::popup_motion;

const GLIDE_MS: u64 = 250;

/// Declares a part that is only a box with a look of its own under the look of the caller.
macro_rules! plain_part {
    ($name:ident as $id:literal, $look:expr) => {
        ndekoui_gpui::control! { $name as $id {} }

        impl RenderOnce for $name {
            fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
                let look = cn([$look, self.look]);
                self.attributes.draw(look).children(self.children)
            }
        }
    };
}

pub(crate) use plain_part;

fn popover_popup() -> Look {
    Look::new()
        .surface_raised()
        .w_72()
        .rounded(theme().radius_xl)
        .p_4()
        .text_size(px(13.0))
}

control! {
    PopoverContent as "popover-content" {
        props {
            side: Side = Side::Bottom,
            side_offset: f64 = 6.0,
            align: Align = Align::Center,
            align_offset: f64 = 0.0,
            glide: bool = false,
        }
        options { initial_focus: ChooseFocus }
    }
}

impl RenderOnce for PopoverContent {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let popup = PopoverPopup::new()
            .attributes(self.attributes)
            .look(cn([popover_popup(), popup_motion(), self.look]))
            .when_some(self.initial_focus, PopoverPopup::initial_focus)
            .children(self.children);
        let positioner = PopoverPositioner::new()
            .side(self.side)
            .side_offset(self.side_offset)
            .align(self.align)
            .align_offset(self.align_offset)
            .when(self.glide, |positioner| positioner.glide_ms(GLIDE_MS))
            .child(popup);
        PopoverPortal::new().child(positioner)
    }
}

fn popover_title() -> Look {
    Look::new()
        .text_size(rems(0.875))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
}

control! { PopoverTitle as "popover-title" {} }

impl RenderOnce for PopoverTitle {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        PopoverTitlePrimitive::new()
            .attributes(self.attributes)
            .look(cn([popover_title(), self.look]))
            .children(self.children)
    }
}

fn popover_description() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
}

control! { PopoverDescription as "popover-description" {} }

impl RenderOnce for PopoverDescription {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        PopoverDescriptionPrimitive::new()
            .attributes(self.attributes)
            .look(cn([popover_description(), self.look]))
            .children(self.children)
    }
}

control! {
    PopoverClose as "popover-close" {
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for PopoverClose {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_popover(window, cx);
        let on_click = self.on_click;
        let button = BareButton {
            attributes: self.attributes,
            look: self.look,
            disabled: false,
            focusable_when_disabled: false,
        };
        let button = bare_button(window, cx, button, move |event, window, cx| {
            let is_kept = is_kept_by(on_click.as_ref(), event, window, cx);
            if is_kept {
                return;
            }
            layer.change(false, OpenChangeReason::ClosePress);
        });
        button.children(self.children)
    }
}
