use gpui::{Role, deferred};
use gpui_base::POPUP_PRIORITY;
use ndekoui_gpui::control;
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::motion::{
    Carry, MorphOptions, MorphSwap, PresenceMotion, Target, Transition, use_morph, use_morph_group,
    use_presence, without_moves,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::dialog::without_reason;
use ndekoui_gpui::layer::{
    BareButton, Layer, LayerOptions, anchor_probe, bare_button, mark_trigger, parts, use_anchor,
    use_layer, use_popup_focus,
};
use ndekoui_gpui::popup::OpenChangeReason;

const DEFAULT_TRANSITION: Transition = Transition::spring(0.4, 0.1);

const FRAME: &str = "popover-trigger";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MorphingPopoverVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
}

impl Default for MorphingPopoverVariants {
    fn default() -> Self {
        Self {
            initial: Target::NONE,
            animate: Target::NONE,
            exit: Target::NONE,
        }
    }
}

#[derive(Clone, Copy)]
struct PopoverContext {
    layer: Layer,
    motion: PresenceMotion,
}

fn content_motion(
    variants: MorphingPopoverVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let motion = PresenceMotion {
        initial: variants.initial,
        animate: variants.animate,
        exit: variants.exit,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    };
    if should_reduce_motion {
        return without_moves(motion);
    }
    motion
}

control! {
    MorphingPopover as "morphing-popover" {
        props {
            transition: Transition = DEFAULT_TRANSITION,
            default_open: bool = false,
            variants: MorphingPopoverVariants = MorphingPopoverVariants::default(),
        }
        options { open: bool }
        events { on_open_change(bool) }
    }
}

impl RenderOnce for MorphingPopover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_layer(
            window,
            cx,
            LayerOptions {
                open: self.open,
                default_open: self.default_open,
                on_open_change: without_reason(self.on_open_change),
            },
        );
        let is_still = use_prefers_reduced_motion(cx);
        let context = PopoverContext {
            layer,
            motion: content_motion(self.variants, self.transition, is_still),
        };
        let is_open = layer.is_open();
        let group = use_morph_group(window, cx, is_open, self.transition, MorphSwap::Crossfade);
        let root = Look::new()
            .relative()
            .flex()
            .items_center()
            .justify_center();
        let root = self
            .attributes
            .draw(cn([root, self.look]))
            .children(self.children);
        provide(layer, provide(context, provide(group, root)))
    }
}

control! {
    MorphingPopoverTrigger as "morphing-popover-trigger" {
        props { as_child: bool = false }
    }
}

impl RenderOnce for MorphingPopoverTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_context::<PopoverContext>(window, cx).layer;
        let anchor = use_anchor(window, cx, layer);
        let frame = use_morph(window, cx, MorphOptions::source(FRAME));
        let mut look = cn([Look::new().relative(), self.look]);
        if self.as_child {
            look = cn([look, frame.look()]);
        }
        let button = BareButton {
            attributes: self.attributes,
            look,
            disabled: false,
            focusable_when_disabled: false,
        };
        let button = bare_button(window, cx, button, move |event, _, _| {
            layer.set_opened_with(event.is_keyboard());
            layer.change(true, OpenChangeReason::TriggerPress);
        });
        let button = mark_trigger(button, layer.is_open())
            .children(self.children)
            .child(anchor_probe(anchor));
        if self.as_child {
            return button.carried(frame);
        }
        div().look(frame.look()).child(button).carried(frame)
    }
}

control! { MorphingPopoverContent as "morphing-popover-content" {} }

impl RenderOnce for MorphingPopoverContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let PopoverContext { layer, motion } = use_context::<PopoverContext>(window, cx);
        let presence = use_presence(window, cx, layer.is_open(), motion);
        let frame = use_morph(window, cx, MorphOptions::layer(FRAME));
        let inside = use_focus_handle(window, cx);
        use_popup_focus(window, cx, layer, &inside, None);
        let content = presence.is_mounted().then(|| {
            let content = Look::new()
                .surface_raised()
                .absolute()
                .overflow_hidden()
                .rounded(theme().radius_xl)
                .p_2();
            let look = cn([content, self.look, frame.look(), presence.look()]);
            let popup = layer
                .described(self.attributes, Role::Dialog)
                .draw(look)
                .occlude()
                .track_focus(&inside)
                .on_key_down(move |event, _, cx| layer.close_on_escape(event, cx))
                .on_mouse_down_out(move |event, _, _| layer.press_outside(event))
                .children(self.children)
                .child(presence.probe())
                .carried(frame);
            deferred(popup).with_priority(POPUP_PRIORITY)
        });
        let content = content.map(IntoElement::into_any_element);
        parts(content.into_iter().collect())
    }
}
