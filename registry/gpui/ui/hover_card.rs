#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::rc::Rc;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::{FocusEvents, use_focus_events, use_focus_handle};
use ndekoui_gpui::hover::{HoverIntent, TriggerProbe, pointer_watch, use_trigger_probe};
use ndekoui_gpui::layer::{
    BareButton, Spot, button_with_focus, float_beside, floating, is_kept_by, parts, use_anchor,
    use_stage,
};
use ndekoui_gpui::prelude::*;

pub use ndekoui_gpui::popup::OpenChangeReason;
pub use ndekoui_gpui::position::{Align, Side};

use crate::components::lib::recipes::popup_motion;
use crate::components::ui::tooltip::popup_arrow;

const OPEN_DELAY_MS: u32 = 600;

const CLOSE_DELAY_MS: u32 = 300;

const EXIT_MS: u64 = 100;

ndekoui_gpui::control! {
    HoverCard as "hover-card" {
        props { default_open: bool = false }
        options { open: bool }
        events { on_open_change((bool, OpenChangeReason)) }
    }
}

impl RenderOnce for HoverCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_open = self.default_open;
        let intent = use_hook(window, cx, || HoverIntent::new(default_open));
        intent.layer.follow(self.open, self.on_open_change);
        use_drop(window, cx, move || intent.stop_timer());
        provide(intent, parts(self.children))
    }
}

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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let intent = use_context::<HoverIntent>(window, cx);
        let layer = intent.layer;
        let anchor = use_anchor(window, cx, layer);
        let delay = self.delay.unwrap_or(OPEN_DELAY_MS);
        let close_delay = self.close_delay.unwrap_or(CLOSE_DELAY_MS);
        let probe = TriggerProbe {
            anchor,
            on_hover: Rc::new(move |is_over| {
                if !is_over {
                    intent.leave_trigger();
                    return;
                }
                if !layer.is_open() {
                    intent.open_after(delay, close_delay, anchor);
                }
            }),
            on_press: Rc::new(|| {}),
        };
        let probe = use_trigger_probe(window, cx, probe);
        let focus = use_focus_handle(window, cx);
        let is_keyboard = window.last_input_was_keyboard();
        let events = FocusEvents {
            on_focus: Some(Callback::new(move |()| {
                if is_keyboard {
                    intent.open_with_focus(anchor);
                }
            })),
            on_blur: Some(Callback::new(move |()| {
                intent.close(OpenChangeReason::TriggerFocus);
            })),
            on_mounted: None,
        };
        use_focus_events(window, cx, &focus, events);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Link);
        let link = BareButton {
            attributes,
            look: cn([Look::new().cursor_pointer(), self.look]),
            disabled: false,
            focusable_when_disabled: false,
        };
        let on_click = self.on_click;
        let href = self.href;
        let link = button_with_focus(window, cx, link, &focus, move |event, window, cx| {
            let is_kept = is_kept_by(on_click.as_ref(), event, window, cx);
            if !is_kept {
                control::follow(href.as_deref(), cx);
            }
        });
        link.data("popup-open", layer.is_open())
            .on_key_down(move |event, _, cx| layer.close_on_escape(event, cx))
            .children(self.children)
            .child(probe)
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
        let intent = use_context::<HoverIntent>(window, cx);
        let layer = intent.layer;
        let is_open = layer.is_open();
        let stage = use_stage(window, cx, is_open, EXIT_MS);
        if !stage.is_mounted {
            return floating(None);
        }
        let anchor = layer.anchor_bounds();
        let look = cn([
            hover_card_popup(),
            popup_motion(),
            layer.origin(),
            self.look,
        ]);
        let popup = self
            .attributes
            .draw(look)
            .children(self.children)
            .when(self.show_arrow, |popup| {
                popup.child(popup_arrow(layer, anchor, |_| theme().popover))
            })
            .child(pointer_watch(intent));
        let popup = stage.mark(popup, is_open);
        let spot = Spot {
            side: self.side,
            side_offset: self.side_offset,
            align: self.align,
            align_offset: self.align_offset,
            ..Spot::default()
        };
        float_beside(layer, anchor, spot, popup, window)
    }
}
