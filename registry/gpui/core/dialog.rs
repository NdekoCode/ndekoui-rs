#![allow(dead_code, reason = "a project uses only some of the parts")]

use ndekoui_gpui::control;
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, Target, Transition, use_presence, without_moves,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::dialog::{
    DialogClose as BaseClose, DialogDescription as BaseDescription, DialogRoot,
    DialogTitle as BaseTitle, DialogTrigger as BaseTrigger, Modal, dialog_root, float_modal,
    use_dialog,
};
use crate::components::ui::popover::plain_part;
use ndekoui_gpui::layer::{Stage, floating, use_popup_focus};

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const DEFAULT_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialogVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Option<Target>,
}

impl Default for DialogVariants {
    fn default() -> Self {
        Self {
            initial: Target {
                opacity: Some(0.0),
                scale: Some(0.9),
                ..Target::NONE
            },
            animate: Target {
                opacity: Some(1.0),
                scale: Some(1.0),
                ..Target::NONE
            },
            exit: None,
        }
    }
}

fn exit_transition_of(variants: &DialogVariants, transition: Transition) -> Transition {
    if variants.exit.is_none() {
        return Transition::Instant;
    }
    transition
}

fn dialog_motion(
    variants: DialogVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let motion = PresenceMotion {
        initial: variants.initial,
        animate: variants.animate,
        exit: variants.exit.unwrap_or(Target::NONE),
        transition,
        delay: 0.0,
        exit_transition: exit_transition_of(&variants, transition),
        exit_delay: 0.0,
    };
    if should_reduce_motion {
        return without_moves(motion);
    }
    motion
}

control! {
    Dialog as "dialog" {
        props {
            variants: DialogVariants = DialogVariants::default(),
            transition: Transition = DEFAULT_TRANSITION,
            default_open: bool = false,
        }
        options { open: bool }
        events { on_open_change(bool) }
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = prefers_reduced_motion(cx);
        let motion = dialog_motion(self.variants, self.transition, is_still);
        let root = DialogRoot {
            open: self.open,
            default_open: self.default_open,
            on_open_change: self.on_open_change,
            is_alert: false,
            children: self.children,
        };
        provide(motion, dialog_root(window, cx, root))
    }
}

fn trigger_look() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius_md)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(move |look| {
            look.ring(px(2.0), theme.ring)
                .ring_offset(px(2.0), theme.background)
        })
        .disabled(|look| look.opacity(0.5))
}

control! { DialogTrigger as "dialog-trigger" {} }

impl RenderOnce for DialogTrigger {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        BaseTrigger::new()
            .look(cn([trigger_look(), self.look]))
            .children(self.children)
    }
}

fn content_look() -> Look {
    let theme = theme();
    let shade = black().opacity(0.08);
    let far = BoxShadow::new(px(0.0), px(20.0), shade)
        .blur_radius(px(25.0))
        .spread_radius(px(-5.0));
    let near = BoxShadow::new(px(0.0), px(8.0), shade)
        .blur_radius(px(10.0))
        .spread_radius(px(-6.0));
    Look::new()
        .relative()
        .flex()
        .flex_col()
        .max_w(vw(100.0) - px(32.0))
        .max_h(vh(100.0) - px(32.0))
        .rounded(theme.radius_2xl)
        .bg(theme.card)
        .text_color(theme.card_foreground)
        .hairline_ring()
        .ring_color(theme.border)
        .shadow_css(&[far, near])
}

control! {
    DialogContent as "dialog-content" {
        props { look_veil: Look = Look::new() }
    }
}

impl RenderOnce for DialogContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_dialog(window, cx);
        let layer = context.layer;
        let motion = use_context::<PresenceMotion>(window, cx);
        let is_open = layer.is_open();
        // A dialog that is open from the start plays its entrance too.
        let is_shown = use_signal(window, cx, || false);
        use_reactive_effect(window, cx, is_open, move |is_open| is_shown.set(is_open));
        let presence = use_presence(window, cx, is_shown.get(), motion);
        let inside = use_focus_handle(window, cx);
        use_popup_focus(window, cx, layer, &inside, None);
        if !presence.is_mounted() {
            return floating(None);
        }
        let stage = Stage {
            is_mounted: true,
            is_first: false,
            is_starting: false,
            is_ending: false,
        };
        let look = cn([content_look(), self.look, presence.look()]);
        let popup = context
            .popup(self.attributes, look)
            .occlude()
            .children(self.children)
            .child(presence.probe());
        let modal = Modal {
            context,
            stage,
            inside,
            veil: cn([Look::new().no_transition(), self.look_veil]),
            popup,
        };
        float_modal(modal, window)
    }
}

plain_part!(DialogHeader as "dialog-header", Look::new().flex().flex_col().gap_1p5());

control! { DialogTitle as "dialog-title" {} }

impl RenderOnce for DialogTitle {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = Look::new()
            .text_color(theme().foreground)
            .line_height(rems(1.75));
        BaseTitle::new()
            .look(cn([look, self.look]))
            .children(self.children)
    }
}

control! { DialogDescription as "dialog-description" {} }

impl RenderOnce for DialogDescription {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        BaseDescription::new()
            .look(self.look)
            .children(self.children)
    }
}

fn close_look() -> Look {
    let theme = theme();
    Look::new()
        .absolute()
        .top_4()
        .right_4()
        .rounded(theme.radius_md)
        .p_1()
        .text_color(theme.muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| {
            look.bg(theme.foreground.opacity(0.05))
                .text_color(theme.foreground)
        })
        .focus_visible(move |look| {
            look.ring(px(2.0), theme.ring)
                .ring_offset(px(2.0), theme.background)
        })
}

control! {
    DialogClose as "dialog-close" {
        props { disabled: bool = false }
    }
}

impl RenderOnce for DialogClose {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let has_own_content = !self.children.is_empty();
        BaseClose::new()
            .look(cn([close_look(), self.look]))
            .aria_label("Close dialog")
            .disabled(self.disabled)
            .children(self.children)
            .when(!has_own_content, |close| {
                close.child(XIcon::new().look(Look::new().size_4()))
            })
    }
}
