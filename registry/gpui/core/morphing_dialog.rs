#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::sync::Arc;

use gpui::{Image, ImageSource, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::{
    Carry, MORPH_TRANSITION, MorphOptions, MorphSide, MorphSwap, Presence, PresenceMotion, Target,
    Transition, use_morph, use_morph_group, use_presence, without_moves,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::dialog::{
    DialogClose, DialogRoot, Modal, dialog_root, float_modal, use_dialog,
};
use ndekoui_gpui::layer::{
    BareButton, Stage, bare_button, floating, mark_trigger, use_popup_focus,
};
use ndekoui_gpui::popup::OpenChangeReason;

const FRAME: &str = "dialog";

const TITLE: &str = "dialog-title-container";

const SUBTITLE: &str = "dialog-subtitle-container";

const DESCRIPTION: &str = "dialog-description-content";

const IMAGE: &str = "dialog-img";

/// Denser than on the web, where the veil also blurs the page.
const VEIL: f32 = 0.7;

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MorphingDialogVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
    pub transition: Option<Transition>,
    pub delay: f64,
    pub exit_transition: Option<Transition>,
}

impl Default for MorphingDialogVariants {
    fn default() -> Self {
        Self {
            initial: Target::NONE,
            animate: Target::NONE,
            exit: Target::NONE,
            transition: None,
            delay: 0.0,
            exit_transition: None,
        }
    }
}

/// How the pieces of the dialog move together.
#[derive(Clone, Copy)]
struct DialogMove(Transition);

fn part_motion(
    variants: MorphingDialogVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let motion = PresenceMotion {
        initial: variants.initial,
        animate: variants.animate,
        exit: variants.exit,
        transition: variants.transition.unwrap_or(transition),
        delay: variants.delay,
        exit_transition: variants.exit_transition.unwrap_or(transition),
        exit_delay: 0.0,
    };
    if should_reduce_motion {
        return without_moves(motion);
    }
    motion
}

#[track_caller]
fn use_part_presence(
    window: &mut Window,
    cx: &mut App,
    variants: MorphingDialogVariants,
) -> Presence {
    let is_open = use_dialog(window, cx).layer.is_open();
    let DialogMove(transition) = use_context::<DialogMove>(window, cx);
    let is_shown = use_signal(window, cx, || false);
    use_reactive_effect(window, cx, is_open, move |is_open| is_shown.set(is_open));
    let is_still = prefers_reduced_motion(cx);
    let motion = part_motion(variants, transition, is_still);
    use_presence(window, cx, is_shown.get(), motion)
}

#[track_caller]
fn use_side(window: &mut Window, cx: &mut App) -> MorphSide {
    let side = try_use_context::<MorphSide>(window, cx);
    side.unwrap_or(MorphSide::Layer)
}

fn part_options(name: &str, side: MorphSide) -> MorphOptions {
    MorphOptions {
        side,
        ..MorphOptions::source(name)
    }
}

control! {
    MorphingDialog as "morphing-dialog" {
        props { transition: Transition = MORPH_TRANSITION }
    }
}

impl RenderOnce for MorphingDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let transition = self.transition;
        let is_shown = is_open.get();
        let group = use_morph_group(window, cx, is_shown, transition, MorphSwap::Crossfade);
        let root = DialogRoot {
            open: Some(is_shown),
            default_open: false,
            on_open_change: Some(Callback::new(move |open| is_open.set(open))),
            is_alert: false,
            children: self.children,
        };
        let root = dialog_root(window, cx, root);
        provide(group, provide(DialogMove(transition), root))
    }
}

control! {
    MorphingDialogTrigger as "morphing-dialog-trigger" {
        props { style: Look = Look::new() }
    }
}

impl RenderOnce for MorphingDialogTrigger {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
        let frame = use_morph(window, cx, MorphOptions::source(FRAME));
        self.attributes
            .set_default_label(Some("Open dialog".into()));
        let base = Look::new().relative().cursor_pointer();
        let button = BareButton {
            attributes: self.attributes,
            look: cn([base, self.look, self.style, frame.look()]),
            disabled: false,
            focusable_when_disabled: false,
        };
        let button = bare_button(window, cx, button, move |event, _, _| {
            let next = !layer.is_open();
            layer.set_opened_with(event.is_keyboard());
            layer.change(next, OpenChangeReason::TriggerPress);
        });
        let button = mark_trigger(button, layer.is_open())
            .children(self.children)
            .carried(frame);
        provide(MorphSide::Source, button)
    }
}

control! { MorphingDialogContainer as "morphing-dialog-container" {} }

impl RenderOnce for MorphingDialogContainer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_dialog(window, cx);
        let layer = context.layer;
        let DialogMove(transition) = use_context::<DialogMove>(window, cx);
        let motion = PresenceMotion {
            initial: FADED,
            animate: OPAQUE,
            exit: FADED,
            transition,
            delay: 0.0,
            exit_transition: transition,
            exit_delay: 0.0,
        };
        let backdrop = use_presence(window, cx, layer.is_open(), motion);
        let inside = use_focus_handle(window, cx);
        use_popup_focus(window, cx, layer, &inside, None);
        if !backdrop.is_mounted() {
            return floating(None);
        }
        let stage = Stage {
            is_mounted: true,
            is_first: false,
            is_starting: false,
            is_ending: false,
        };
        let veil = Look::new().bg(theme().background.opacity(VEIL));
        let veil = cn([veil.no_transition(), backdrop.look()]);
        let popup = context
            .popup(self.attributes, self.look)
            .children(self.children);
        let modal = Modal {
            context,
            stage,
            inside,
            veil,
            popup,
        };
        float_modal(modal, window)
    }
}

control! {
    MorphingDialogContent as "morphing-dialog-content" {
        props { style: Look = Look::new() }
    }
}

impl RenderOnce for MorphingDialogContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = use_morph(window, cx, MorphOptions::layer(FRAME));
        let base = Look::new().relative().overflow_hidden();
        let look = cn([base, self.look, self.style, frame.look()]);
        let content = self
            .attributes
            .draw(look)
            .occlude()
            .children(self.children)
            .carried(frame);
        provide(MorphSide::Layer, content)
    }
}

control! {
    MorphingDialogTitle as "morphing-dialog-title" {
        props { style: Look = Look::new() }
    }
}

impl RenderOnce for MorphingDialogTitle {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
        let side = use_side(window, cx);
        let title = use_morph(window, cx, part_options(TITLE, side));
        if side == MorphSide::Layer {
            layer.name_from(&mut self.children);
        }
        self.attributes
            .draw(cn([self.look, self.style, title.look()]))
            .children(self.children)
            .carried(title)
    }
}

control! {
    MorphingDialogSubtitle as "morphing-dialog-subtitle" {
        props { style: Look = Look::new() }
    }
}

impl RenderOnce for MorphingDialogSubtitle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let side = use_side(window, cx);
        let subtitle = use_morph(window, cx, part_options(SUBTITLE, side));
        self.attributes
            .draw(cn([self.look, self.style, subtitle.look()]))
            .children(self.children)
            .carried(subtitle)
    }
}

control! {
    MorphingDialogDescription as "morphing-dialog-description" {
        props {
            disable_layout_animation: bool = false,
            variants: MorphingDialogVariants = MorphingDialogVariants::default(),
        }
    }
}

impl RenderOnce for MorphingDialogDescription {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
        let presence = use_part_presence(window, cx, self.variants);
        let mut options = MorphOptions::layer(DESCRIPTION);
        if self.disable_layout_animation {
            options.name = None;
        }
        let part = use_morph(window, cx, options);
        layer.describe_from(&mut self.children);
        div().when(presence.is_mounted(), |place| {
            let description = self
                .attributes
                .draw(cn([self.look, part.look(), presence.look()]))
                .children(self.children)
                .child(presence.probe())
                .carried(part);
            place.child(description)
        })
    }
}

control! {
    MorphingDialogImage as "morphing-dialog-image" {
        props { style: Look = Look::new() }
        options { drawn: Arc<Image> }
        texts { src, alt }
    }
}

impl RenderOnce for MorphingDialogImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let side = use_side(window, cx);
        let image = use_morph(window, cx, part_options(IMAGE, side));
        let look = cn([self.look, self.style, image.look()]);
        let alt = self.alt.filter(|alt| !alt.is_empty());
        // A picture the app makes itself comes before `src`.
        let source = match self.drawn {
            Some(image) => ImageSource::Image(image),
            None => ImageSource::from(self.src.unwrap_or_default()),
        };
        img(source)
            .look(look)
            .id("picture")
            .when_some(alt, |picture, alt| {
                picture.role(Role::Image).aria_label(alt)
            })
            .carried(image)
    }
}

control! {
    MorphingDialogClose as "morphing-dialog-close" {
        props { variants: MorphingDialogVariants = MorphingDialogVariants::default() }
    }
}

impl RenderOnce for MorphingDialogClose {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_part_presence(window, cx, self.variants);
        let has_own_content = !self.children.is_empty();
        let corner = Look::new().absolute().top_6().right_6();
        let place = Look::new().when(!presence.is_mounted(), |look| look.hidden());
        let close = DialogClose::new()
            .look(cn([corner, self.look, presence.look(), place]))
            .aria_label("Close dialog")
            .children(self.children)
            .when(!has_own_content, |close| {
                close.child(XIcon::new().look(Look::new().size_6()))
            });
        close.child(presence.probe())
    }
}
