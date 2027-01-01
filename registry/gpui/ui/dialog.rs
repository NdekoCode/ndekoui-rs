#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{Bounds, ClickEvent, FocusHandle, Role};
use gpui_base::FocusTrapElement;
use ndekoui_gpui::control;
use ndekoui_gpui::control::{Attributes, use_focus_handle};
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::layer::{
    BareButton, ChooseFocus, Floating, Layer, LayerOptions, OpenChange, Stage, above_the_page,
    bare_button, floating, is_kept_by, mark_trigger, parts, use_layer, use_popup_focus, use_stage,
};
use ndekoui_gpui::look::Boxed;
use ndekoui_gpui::popup::OpenChangeReason;
use ndekoui_gpui::prelude::*;

pub use ndekoui_gpui::focus_trap::InitialFocusTarget;
pub use ndekoui_gpui::popup::{DescriptionElement, InteractionType};

use crate::components::lib::recipes::overlay_backdrop;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::plain_part;

const POPUP_EXIT_MS: u64 = 150;

/// How long the veil, the slower of the two, takes to leave.
pub(crate) const EXIT_MS: u64 = 200;

/// The veil is darker than on the web, where it also blurs the page.
const VEIL: f32 = 0.5;

#[derive(Clone, Copy)]
pub(crate) struct DialogContext {
    pub layer: Layer,
    pub is_nested: bool,
    is_alert: bool,
}

impl DialogContext {
    /// The box of the popup, with its role, its name and its description.
    pub(crate) fn popup(&self, attributes: Attributes, look: Look) -> Boxed {
        let mut role = Role::Dialog;
        if self.is_alert {
            role = Role::AlertDialog;
        }
        self.layer.described(attributes, role).draw(look)
    }
}

#[track_caller]
pub(crate) fn use_dialog(window: &mut Window, cx: &mut App) -> DialogContext {
    use_context(window, cx)
}

pub(crate) struct DialogRoot {
    pub open: Option<bool>,
    pub default_open: bool,
    pub on_open_change: Option<Callback<bool>>,
    pub is_alert: bool,
    pub children: Vec<AnyElement>,
}

pub(crate) fn without_reason(on_open_change: Option<Callback<bool>>) -> Option<OpenChange> {
    let on_open_change = on_open_change?;
    let handler = Callback::new(move |(is_open, _): (bool, OpenChangeReason)| {
        on_open_change.call(is_open);
    });
    Some(handler)
}

#[track_caller]
pub(crate) fn dialog_root(
    window: &mut Window,
    cx: &mut App,
    root: DialogRoot,
) -> impl IntoElement + use<> {
    let parent = try_use_context::<DialogContext>(window, cx);
    let layer = use_layer(
        window,
        cx,
        LayerOptions {
            open: root.open,
            default_open: root.default_open,
            on_open_change: without_reason(root.on_open_change),
        },
    );
    let context = DialogContext {
        layer,
        is_nested: parent.is_some(),
        is_alert: root.is_alert,
    };
    provide(layer, provide(context, parts(root.children)))
}

control! {
    Dialog as "dialog" {
        props { default_open: bool = false }
        options { open: bool }
        events { on_open_change(bool) }
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let root = DialogRoot {
            open: self.open,
            default_open: self.default_open,
            on_open_change: self.on_open_change,
            is_alert: false,
            children: self.children,
        };
        dialog_root(window, cx, root)
    }
}

control! {
    DialogTrigger as "dialog-trigger" {
        props { disabled: bool = false }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for DialogTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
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
            layer.set_opened_with(event.is_keyboard());
            layer.change(true, OpenChangeReason::TriggerPress);
        });
        mark_trigger(button, layer.is_open()).children(self.children)
    }
}

control! {
    DialogClose as "dialog-close" {
        props { disabled: bool = false }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for DialogClose {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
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
            layer.change(false, OpenChangeReason::ClosePress);
        });
        button.children(self.children)
    }
}

/// A popup that takes the whole window: a veil under it, the keyboard kept inside.
pub(crate) struct Modal {
    pub context: DialogContext,
    pub stage: Stage,
    pub inside: FocusHandle,
    pub veil: Look,
    pub popup: Boxed,
}

pub(crate) fn float_modal(modal: Modal, window: &Window) -> Floating {
    let layer = modal.context.layer;
    let is_open = layer.is_open();
    let whole_window = Bounds {
        size: window.viewport_size(),
        ..Bounds::default()
    };
    layer.set_popup_bounds(whole_window);
    let closes_on_press = is_open && !modal.context.is_alert;
    let mut veil_look = Look::new().absolute();
    let shows_veil = !modal.context.is_nested;
    if shows_veil {
        let color = Look::new().bg(black().opacity(VEIL));
        veil_look = cn([overlay_backdrop(), color, veil_look, modal.veil]);
    }
    let veil = div()
        .id("veil")
        .inset_0()
        .occlude()
        .look(veil_look)
        .when(closes_on_press, |veil| {
            veil.on_click(move |_, _, _| layer.change(false, OpenChangeReason::OutsidePress))
        });
    let host = div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .on_key_down(move |event, _, cx| layer.close_on_escape(event, cx))
        .focus_trap("dialog", &modal.inside)
        .child(modal.stage.mark(veil, is_open))
        .child(modal.stage.mark(modal.popup, is_open));
    floating(Some(above_the_page(host, window)))
}

pub(crate) fn dialog_shadow() -> [BoxShadow; 2] {
    let shade = black().opacity(0.08);
    let far = BoxShadow::new(px(0.0), px(20.0), shade)
        .blur_radius(px(25.0))
        .spread_radius(px(-5.0));
    let near = BoxShadow::new(px(0.0), px(8.0), shade)
        .blur_radius(px(10.0))
        .spread_radius(px(-6.0));
    [far, near]
}

pub(crate) fn dialog_card() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .w_calc(1.0, px(-32.0))
        .rounded(theme.radius_2xl)
        .bg(theme.card)
        .p_6()
        .text_color(theme.card_foreground)
        .ring(theme.hairline, theme.border)
        .shadow_css(&dialog_shadow())
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.scale(0.95).opacity(0.0))
        .ending(|look| {
            look.transition_duration(POPUP_EXIT_MS)
                .scale(0.95)
                .opacity(0.0)
        })
}

fn dialog_popup() -> Look {
    Look::new()
        .max_h(vh(100.0) - px(32.0))
        .max_w(rems(32.0))
        .overflow_x_hidden()
        .overflow_y_scroll()
}

fn dialog_body() -> Look {
    Look::new().flex().flex_col().gap_4()
}

fn close_button() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_3()
        .right_3()
}

fn body(animate_size: bool, look: Look, children: Vec<AnyElement>) -> AnyElement {
    let look = cn([dialog_body(), look]);
    if animate_size {
        return AnimatedSize::new()
            .content_look(look)
            .children(children)
            .into_any_element();
    }
    div().look(look).children(children).into_any_element()
}

control! {
    DialogContent as "dialog-content" {
        props {
            content_look: Look = Look::new(),
            show_close_button: bool = true,
            animate_size: bool = true,
            instant: bool = false,
        }
        options { initial_focus: ChooseFocus }
        texts { close_label }
    }
}

impl RenderOnce for DialogContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_dialog(window, cx);
        let layer = context.layer;
        let mut exit_ms = EXIT_MS;
        let mut motion = Look::new();
        if self.instant {
            exit_ms = 0;
            motion = motion.no_transition();
        }
        let stage = use_stage(window, cx, layer.is_open(), exit_ms);
        let inside = use_focus_handle(window, cx);
        use_popup_focus(window, cx, layer, &inside, self.initial_focus);
        if !stage.is_mounted {
            return floating(None);
        }
        let close_look = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
            close_button(),
        ]);
        let close_label = self.close_label.unwrap_or_else(|| "Close".into());
        let close = DialogClose::new()
            .look(close_look)
            .aria_label(close_label)
            .child(XIcon::new());
        let look = cn([dialog_card(), dialog_popup(), motion.clone(), self.look]);
        let popup = context
            .popup(self.attributes, look)
            .occlude()
            .child(body(self.animate_size, self.content_look, self.children))
            .when(self.show_close_button, |popup| popup.child(close));
        let modal = Modal {
            context,
            stage,
            inside,
            veil: motion,
            popup,
        };
        float_modal(modal, window)
    }
}

fn header() -> Look {
    Look::new().flex().flex_col().gap_1p5().pr_8().text_left()
}

plain_part!(DialogHeader as "dialog-header", header());

pub(crate) fn dialog_footer() -> Look {
    Look::new()
        .flex()
        .flex_col_reverse()
        .gap_2()
        .sm(|look| look.flex_row().justify_end())
}

plain_part!(DialogFooter as "dialog-footer", dialog_footer());

pub(crate) fn dialog_title() -> Look {
    Look::new()
        .text_size(rems(1.125))
        .line_height(relative(1.25))
        .font_weight(FontWeight::SEMIBOLD)
        .balance()
}

control! { DialogTitle as "dialog-title" {} }

impl RenderOnce for DialogTitle {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
        layer.name_from(&mut self.children);
        let look = cn([dialog_title(), self.look]);
        self.attributes.set_default_role(Role::Heading);
        self.attributes.draw(look).children(self.children)
    }
}

pub(crate) fn dialog_description() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
}

control! {
    DialogDescription as "dialog-description" {
        props { element: DescriptionElement = DescriptionElement::default() }
    }
}

impl RenderOnce for DialogDescription {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
        layer.describe_from(&mut self.children);
        let look = cn([dialog_description(), self.look]);
        self.attributes.draw(look).children(self.children)
    }
}
