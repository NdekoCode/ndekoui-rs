#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{ClickEvent, Role};
use gpui_base::motion::transition;
use ndekoui_gpui::control;
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::layer::{
    BareButton, ChooseFocus, EXIT_MS, Layer, LayerOptions, Spot, anchor_probe, bare_button,
    float_beside, floating, glide, is_kept_by, mark_trigger, parts, use_anchor,
    use_change_complete, use_focus_out, use_layer, use_popup_focus, use_stage,
};
use ndekoui_gpui::prelude::*;

pub use ndekoui_gpui::focus_trap::InitialFocusTarget;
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

#[derive(Clone, Copy)]
pub(crate) struct PopoverContext(Layer);

#[track_caller]
fn use_popover(window: &mut Window, cx: &mut App) -> Layer {
    let context = use_context::<PopoverContext>(window, cx);
    context.0
}

control! {
    Popover as "popover" {
        props { default_open: bool = false }
        options { open: bool }
        events {
            on_open_change((bool, OpenChangeReason)),
            on_open_change_complete(bool),
        }
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_layer(
            window,
            cx,
            LayerOptions {
                open: self.open,
                default_open: self.default_open,
                on_open_change: self.on_open_change,
            },
        );
        use_change_complete(window, cx, layer, self.on_open_change_complete);
        let content = parts(self.children);
        provide(layer, provide(PopoverContext(layer), content))
    }
}

control! {
    PopoverTrigger as "popover-trigger" {
        props { disabled: bool = false }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for PopoverTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_popover(window, cx);
        let anchor = use_anchor(window, cx, layer);
        let is_open = layer.is_open() && layer.hangs_from(anchor);
        let on_click = self.on_click;
        let button = BareButton {
            attributes: self.attributes,
            look: self.look,
            disabled: self.disabled,
            focusable_when_disabled: false,
        };
        let button = bare_button(window, cx, button, move |event, window, cx| {
            let is_kept = is_kept_by(on_click.as_ref(), event, window, cx);
            if is_kept {
                return;
            }
            layer.press_trigger(anchor, event);
        });
        mark_trigger(button, is_open)
            .on_key_down(move |event, _, cx| layer.close_on_escape(event, cx))
            .children(self.children)
            .child(anchor_probe(anchor))
    }
}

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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_popover(window, cx);
        let is_open = layer.is_open();
        let stage = use_stage(window, cx, is_open, EXIT_MS);
        let inside = use_focus_handle(window, cx);
        use_popup_focus(window, cx, layer, &inside, self.initial_focus);
        use_focus_out(window, cx, layer, &inside, move || {
            layer.change(false, OpenChangeReason::FocusOut);
        });
        if !stage.is_mounted {
            return floating(None);
        }
        let mut anchor = layer.anchor_bounds();
        let glides = self.glide && is_open;
        if glides {
            anchor = transition("glide", anchor, glide(GLIDE_MS), window, cx);
        }
        let look = cn([popover_popup(), popup_motion(), layer.origin(), self.look]);
        let popup = layer
            .described(self.attributes, Role::Dialog)
            .draw(look)
            .track_focus(&inside.tab_stop(false))
            .on_key_down(move |event, _, cx| layer.close_on_escape(event, cx))
            .when(is_open, |popup| {
                popup.on_mouse_down_out(move |event, _, _| layer.press_outside(event))
            })
            .children(self.children);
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

fn popover_title() -> Look {
    Look::new()
        .text_size(rems(0.875))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
}

control! { PopoverTitle as "popover-title" {} }

impl RenderOnce for PopoverTitle {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_popover(window, cx);
        layer.name_from(&mut self.children);
        let look = cn([popover_title(), self.look]);
        self.attributes.set_default_role(Role::Heading);
        self.attributes.draw(look).children(self.children)
    }
}

fn popover_description() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
}

control! { PopoverDescription as "popover-description" {} }

impl RenderOnce for PopoverDescription {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_popover(window, cx);
        layer.describe_from(&mut self.children);
        let look = cn([popover_description(), self.look]);
        self.attributes.draw(look).children(self.children)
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
