//! A popover without a style.

use gpui::{Bounds, ClickEvent, FocusHandle, Pixels, Role};
use gpui_base::Placement;
pub use ndekoui_core::instant_type::InstantType;
pub use ndekoui_core::popup::{InteractionType, OpenChangeReason};
pub use ndekoui_core::position::{Align, Side};

use crate::control;
use crate::control::use_focus_handle;
use crate::focus_trap::InitialFocusTarget;
use crate::layer::{
    BareButton, ChooseFocus, EXIT_MS, Layer, LayerOptions, Positioned, PositionerScope, Spot,
    Stage, anchor_probe, bare_button, floating, is_kept_by, mark_side, mark_trigger, parts,
    use_anchor, use_change_complete, use_focus_out, use_layer, use_popup_focus, use_positioned,
    use_stage,
};
use crate::position::Anchor;
use crate::prelude::*;

/// Provided by the root to its parts.
#[derive(Clone, Copy)]
pub struct PopoverContext(pub Layer);

#[track_caller]
pub fn use_popover(window: &mut Window, cx: &mut App) -> Layer {
    let context = use_context::<PopoverContext>(window, cx);
    context.0
}

control! {
    PopoverRoot as "popover" {
        props { default_open: bool = false }
        options { open: bool }
        events {
            on_open_change((bool, OpenChangeReason)),
            on_open_change_complete(bool),
        }
    }
}

impl RenderOnce for PopoverRoot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = LayerOptions {
            open: self.open,
            default_open: self.default_open,
            on_open_change: self.on_open_change,
        };
        let layer = use_layer(window, cx, options);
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

/// Provided by the portal to the popup: the portal stays while the popup comes and goes, so it
/// is the one that moves the focus.
#[derive(Clone)]
struct PortalScope {
    stage: Stage,
    inside: FocusHandle,
    choose_focus: CopyValue<Option<ChooseFocus>>,
}

control! {
    PopoverPortal as "popover-portal" {
        texts { container }
    }
}

impl RenderOnce for PopoverPortal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_popover(window, cx);
        let stage = use_stage(window, cx, layer.is_open(), EXIT_MS);
        let inside = use_focus_handle(window, cx);
        let choose_focus = use_hook(window, cx, || CopyValue::new(None::<ChooseFocus>));
        let choose = Callback::new(move |opened_with| match choose_focus.get() {
            Some(choose) => choose.call(opened_with),
            None => InitialFocusTarget::FirstTabbable,
        });
        use_popup_focus(window, cx, layer, &inside, Some(choose));
        use_focus_out(window, cx, layer, &inside, move || {
            layer.change(false, OpenChangeReason::FocusOut);
        });
        if !stage.is_mounted {
            return floating(None).into_any_element();
        }
        let scope = PortalScope {
            stage,
            inside,
            choose_focus,
        };
        provide(scope, parts(self.children)).into_any_element()
    }
}

control! {
    PopoverPositioner as "popover-positioner" {
        props {
            side: Side = Side::Bottom,
            side_offset: f64 = 0.0,
            align: Align = Align::Center,
            align_offset: f64 = 0.0,
            glide_ms: u64 = 0,
        }
        options { anchor: Anchor }
    }
}

impl RenderOnce for PopoverPositioner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_popover(window, cx);
        let positioned = Positioned {
            anchor: self.anchor.map(|anchor| anchor.bounds()),
            spot: Spot {
                side: self.side,
                side_offset: self.side_offset,
                align: self.align,
                align_offset: self.align_offset,
                turns_sideways: true,
                ..Spot::default()
            },
            glide_ms: self.glide_ms,
            attributes: self.attributes,
            look: self.look,
            children: self.children,
        };
        use_positioned(window, cx, layer, positioned)
    }
}

control! {
    PopoverPopup as "popover-popup" {
        props { final_focus: bool = true }
        options { initial_focus: ChooseFocus }
    }
}

impl RenderOnce for PopoverPopup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_popover(window, cx);
        let portal = use_context::<PortalScope>(window, cx);
        let placed = use_context::<PositionerScope>(window, cx);
        portal.choose_focus.set(self.initial_focus);
        layer.give_focus_back(self.final_focus);
        let is_open = layer.is_open();
        let look = cn([layer.origin(), self.look]);
        let popup = layer
            .described(self.attributes, Role::Dialog)
            .draw(look)
            .track_focus(&portal.inside.tab_stop(false))
            .on_key_down(move |event, _, cx| layer.close_on_escape(event, cx))
            .when(is_open, |popup| {
                popup.on_mouse_down_out(move |event, _, _| layer.press_outside(event))
            })
            .children(self.children);
        let popup = mark_side(popup, layer, placed);
        portal.stage.mark(popup, is_open)
    }
}

/// Puts an arrow in front of the middle of the trigger, on the edge of the popup.
pub fn arrow_place(anchor: Bounds<Pixels>, popup: Bounds<Pixels>, placement: Placement) -> Look {
    let middle = anchor.center();
    let place = Look::new().absolute();
    if placement.is_horizontal() {
        let down = middle.y - popup.top();
        return place.top(down).translate_y(relative(-0.5));
    }
    let across = middle.x - popup.left();
    place.left(across).translate_x(relative(-0.5))
}

control! { PopoverArrow as "popover-arrow" {} }

impl RenderOnce for PopoverArrow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_popover(window, cx);
        let placed = use_context::<PositionerScope>(window, cx);
        let is_open = layer.is_open();
        let anchor = placed.anchor;
        let place = arrow_place(anchor, layer.popup_bounds(), layer.placement());
        let arrow = self
            .attributes
            .draw(cn([place, self.look]))
            .data("open", is_open)
            .data("closed", !is_open);
        mark_side(arrow, layer, placed).children(self.children)
    }
}

control! { PopoverTitle as "popover-title" {} }

impl RenderOnce for PopoverTitle {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_popover(window, cx);
        layer.name_from(&mut self.children);
        self.attributes.set_default_role(Role::Heading);
        self.attributes.draw(self.look).children(self.children)
    }
}

control! { PopoverDescription as "popover-description" {} }

impl RenderOnce for PopoverDescription {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_popover(window, cx);
        layer.describe_from(&mut self.children);
        self.attributes.draw(self.look).children(self.children)
    }
}
