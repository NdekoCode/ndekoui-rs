//! The popup of a tooltip without a style. The tooltip and its trigger are the ones of the
//! registry.

use gpui::Role;
pub use ndekoui_core::hover_intent::TriggerId;
pub use ndekoui_core::instant_type::InstantType;
pub use ndekoui_core::popup::OpenChangeReason;
pub use ndekoui_core::position::{Align, Side};

use crate::control;
use crate::hover::{HoverIntent, pointer_watch};
use crate::layer::{
    EXIT_MS, Positioned, PositionerScope, Spot, Stage, floating, mark_side, parts, use_positioned,
    use_stage,
};
use crate::prelude::*;

/// Provided by the tooltip to its popup.
#[derive(Clone, Copy)]
pub struct TooltipScope {
    pub intent: HoverIntent,
    /// Whether the hint comes and goes at once, next to one that was just shown.
    pub is_instant: CopyValue<bool>,
}

control! { TooltipPortal as "tooltip-portal" {} }

impl RenderOnce for TooltipPortal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = use_context::<TooltipScope>(window, cx);
        let is_open = scope.intent.layer.is_open();
        let mut exit_ms = EXIT_MS;
        if scope.is_instant.get() {
            exit_ms = 0;
        }
        let stage = use_stage(window, cx, is_open, exit_ms);
        if !stage.is_mounted {
            return floating(None).into_any_element();
        }
        provide(stage, parts(self.children)).into_any_element()
    }
}

control! {
    TooltipPositioner as "tooltip-positioner" {
        props {
            side: Side = Side::Top,
            side_offset: f64 = 0.0,
            align: Align = Align::Center,
            align_offset: f64 = 0.0,
            glide_ms: u64 = 0,
        }
    }
}

impl RenderOnce for TooltipPositioner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let intent = use_context::<TooltipScope>(window, cx).intent;
        let positioned = Positioned {
            anchor: None,
            spot: Spot {
                side: self.side,
                side_offset: self.side_offset,
                align: self.align,
                align_offset: self.align_offset,
                takes_pointer: intent.keeps_on_popup.get(),
                ..Spot::default()
            },
            glide_ms: self.glide_ms,
            attributes: self.attributes,
            look: self.look,
            children: self.children,
        };
        use_positioned(window, cx, intent.layer, positioned)
    }
}

control! { TooltipPopup as "tooltip-popup" {} }

impl RenderOnce for TooltipPopup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = use_context::<TooltipScope>(window, cx);
        let stage = use_context::<Stage>(window, cx);
        let placed = use_context::<PositionerScope>(window, cx);
        let layer = scope.intent.layer;
        let is_instant = scope.is_instant.get();
        let mut look = cn([layer.origin(), self.look]);
        if is_instant {
            look = look.no_transition();
        }
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Tooltip);
        let popup = attributes
            .draw(look)
            .data("instant", is_instant)
            .children(self.children)
            .child(pointer_watch(scope.intent));
        let popup = mark_side(popup, layer, placed);
        stage.mark(popup, layer.is_open())
    }
}
