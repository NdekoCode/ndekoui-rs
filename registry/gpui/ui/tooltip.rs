#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::any::Any;
use std::marker::PhantomData;
use std::rc::Rc;

use gpui::{Bounds, ClickEvent, PathBuilder, Pixels, Point, Role, canvas, point};
use gpui_base::Placement;
use ndekoui_gpui::control;
use ndekoui_gpui::control::{FocusEvents, use_focus_events, use_focus_handle};
use ndekoui_gpui::hover::{HoverIntent, TriggerProbe, use_trigger_probe};
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::labels::focus_handle_of;
use ndekoui_gpui::layer::{
    Anchor, BareButton, Layer, PositionerScope, button_with_focus, is_kept_by, parts, use_anchor,
};
use ndekoui_gpui::menu::{opens_menu, use_menu};
use ndekoui_gpui::popup::OpenChangeReason;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::in_dark;
use ndekoui_gpui::time::now_ms;
use ndekoui_gpui::tooltip::{TooltipPopup, TooltipPortal, TooltipPositioner, TooltipScope};

pub use ndekoui_gpui::position::{Align, Side};

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};

const TOOLTIP_DELAY_MS: u32 = 400;

/// The delay of a hint without a `TooltipProvider` around it.
const LONE_DELAY_MS: u32 = 600;

const PROVIDER_TIMEOUT: u32 = 400;

pub const TOOLTIP_GLIDE_CLOSE_DELAY: u32 = 120;

const GLIDE_MS: u64 = 200;

const ARROW_HEIGHT: f32 = 6.0;

const ARROW_HALF_WIDTH: f32 = 6.0;

const ARROW_TIP: f32 = 5.5;

/// The room kept between the arrow and a corner of the popup.
const ARROW_PADDING: Pixels = px(5.0);

type ArrowFill = Rc<dyn Fn(Placement) -> Hsla>;

/// The point of a popup, on the edge that faces its trigger. Goes in the popup.
pub(crate) struct PopupArrow {
    key: Key,
    layer: Layer,
    fill: ArrowFill,
}

component!(PopupArrow);

impl PopupArrow {
    #[track_caller]
    pub(crate) fn new(layer: Layer, fill: impl Fn(Placement) -> Hsla + 'static) -> Self {
        Self {
            key: Key::here(),
            layer,
            fill: Rc::new(fill),
        }
    }
}

impl RenderOnce for PopupArrow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let anchor = use_context::<PositionerScope>(window, cx).anchor;
        canvas(
            |_, _, _| {},
            move |popup, (), window, _| {
                let placement = self.layer.placement();
                let spot = ArrowSpot::new(anchor, popup, placement);
                spot.paint((self.fill)(placement), window);
            },
        )
        .absolute()
        .inset(px(0.0))
    }
}

struct ArrowSpot {
    base: Point<Pixels>,
    placement: Placement,
}

fn kept_from_corners(place: Pixels, start: Pixels, end: Pixels) -> Pixels {
    let room = ARROW_PADDING + px(ARROW_HALF_WIDTH);
    let least = start + room;
    let most = (end - room).max(least);
    place.clamp(least, most)
}

impl ArrowSpot {
    fn new(anchor: Bounds<Pixels>, popup: Bounds<Pixels>, placement: Placement) -> Self {
        let middle = anchor.center();
        let across = kept_from_corners(middle.x, popup.left(), popup.right());
        let down = kept_from_corners(middle.y, popup.top(), popup.bottom());
        let base = match placement {
            Placement::Bottom => point(across, popup.top()),
            Placement::Top => point(across, popup.bottom()),
            Placement::Right => point(popup.left(), down),
            Placement::Left => point(popup.right(), down),
        };
        Self { base, placement }
    }

    /// `along` follows the edge of the popup, `out` goes away from it.
    fn corner(&self, along: f32, out: f32) -> Point<Pixels> {
        let along = px(along);
        let out = px(out);
        let offset = match self.placement {
            Placement::Bottom => point(along, -out),
            Placement::Top => point(along, out),
            Placement::Right => point(-out, along),
            Placement::Left => point(out, along),
        };
        self.base + offset
    }

    fn paint(&self, fill: Hsla, window: &mut Window) {
        let start = self.corner(-ARROW_HALF_WIDTH, 0.0);
        let end = self.corner(ARROW_HALF_WIDTH, 0.0);
        let mut body = PathBuilder::fill();
        body.move_to(start);
        body.line_to(self.corner(0.0, ARROW_HEIGHT));
        body.line_to(end);
        body.close();
        if let Ok(body) = body.build() {
            window.paint_path(body, fill);
        }
        let mut edge = PathBuilder::stroke(px(1.0));
        edge.move_to(start);
        edge.line_to(self.corner(0.0, ARROW_TIP));
        edge.line_to(end);
        if let Ok(edge) = edge.build() {
            window.paint_path(edge, theme().border);
        }
    }
}

/// What a trigger tells the hint that several triggers share.
#[derive(Clone)]
pub struct TooltipPayload(Rc<dyn Any>);

impl TooltipPayload {
    pub fn new<T: Any>(value: T) -> Self {
        Self(Rc::new(value))
    }

    pub fn get<T: Any + Clone>(&self) -> Option<T> {
        let value = self.0.downcast_ref::<T>();
        value.cloned()
    }
}

impl From<&'static str> for TooltipPayload {
    fn from(value: &'static str) -> Self {
        Self::new(value)
    }
}

impl From<String> for TooltipPayload {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

#[derive(Clone)]
struct TipTrigger {
    id: Option<SharedString>,
    anchor: Anchor,
    payload: Option<TooltipPayload>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct TooltipStore {
    intent: HoverIntent,
    is_disabled: CopyValue<bool>,
    is_instant: CopyValue<bool>,
    payload: Signal<Option<TooltipPayload>>,
    triggers: CopyValue<Vec<TipTrigger>>,
}

impl TooltipStore {
    fn new(default_open: bool) -> Self {
        Self {
            intent: HoverIntent::new(default_open),
            is_disabled: CopyValue::new(false),
            is_instant: CopyValue::new(false),
            payload: Signal::new(None),
            triggers: CopyValue::new(Vec::new()),
        }
    }

    pub fn is_open(&self) -> bool {
        self.intent.layer.is_open()
    }

    fn enter(&self, trigger: &TipTrigger, delays: Delays, group: Option<TooltipGroup>) {
        if self.is_disabled.get() {
            return;
        }
        let layer = self.intent.layer;
        let is_shown_here = layer.is_open() && layer.hangs_from(trigger.anchor);
        if is_shown_here {
            return;
        }
        let is_moving = layer.is_open();
        let is_warm = group.is_some_and(TooltipGroup::is_warm);
        let mut delay = delays.open;
        if is_moving || is_warm {
            delay = 0;
        }
        self.is_instant.set(is_warm);
        self.payload.set(trigger.payload.clone());
        self.intent.open_after(delay, delays.close, trigger.anchor);
    }

    fn focus(&self, trigger: &TipTrigger) {
        if self.is_disabled.get() {
            return;
        }
        self.is_instant.set(false);
        self.payload.set(trigger.payload.clone());
        self.intent.open_with_focus(trigger.anchor);
    }

    fn join(&self, trigger: TipTrigger) {
        let mut triggers = self.triggers.write();
        let place = triggers
            .iter()
            .position(|known| known.anchor == trigger.anchor);
        match place {
            Some(place) => triggers[place] = trigger,
            None => triggers.push(trigger),
        }
    }

    fn leave(&self, anchor: Anchor) {
        let Ok(mut triggers) = self.triggers.try_write() else {
            return;
        };
        triggers.retain(|trigger| trigger.anchor != anchor);
        drop(triggers);
        let is_shown_here = self.is_open() && self.intent.layer.hangs_from(anchor);
        if is_shown_here {
            self.intent.close(OpenChangeReason::None);
        }
    }
}

/// A hint that several triggers share, and what the one it hangs from tells it.
pub struct TooltipHandle<P> {
    store: TooltipStore,
    payload_type: PhantomData<fn() -> P>,
}

impl<P> Clone for TooltipHandle<P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P> Copy for TooltipHandle<P> {}

impl<P> PartialEq for TooltipHandle<P> {
    fn eq(&self, other: &Self) -> bool {
        self.store == other.store
    }
}

impl<P: Any + Clone> TooltipHandle<P> {
    pub fn payload(&self) -> Option<P> {
        let payload = self.store.payload.read();
        let payload = payload.as_ref()?;
        payload.get::<P>()
    }

    pub fn is_open(&self) -> bool {
        self.store.is_open()
    }

    pub fn close(&self) {
        self.store.intent.close(OpenChangeReason::ImperativeAction);
    }

    pub fn open(&self, trigger_id: &str) {
        let triggers = self.store.triggers.get();
        let found = triggers
            .iter()
            .find(|trigger| trigger.id.as_deref() == Some(trigger_id));
        if let Some(trigger) = found {
            self.store.focus(trigger);
        }
    }
}

impl<P> From<TooltipHandle<P>> for TooltipStore {
    fn from(handle: TooltipHandle<P>) -> Self {
        handle.store
    }
}

#[track_caller]
pub fn use_tooltip_handle<P: Any + Clone>(window: &mut Window, cx: &mut App) -> TooltipHandle<P> {
    use_hook(window, cx, || TooltipHandle {
        store: TooltipStore::new(false),
        payload_type: PhantomData,
    })
}

#[derive(Clone, Copy)]
struct Delays {
    open: u32,
    close: u32,
}

/// The hints of a `TooltipProvider`: once one has been shown, the next ones come at once.
#[derive(Clone, Copy)]
struct TooltipGroup {
    delay: u32,
    close_delay: Option<u32>,
    timeout: u32,
    shown: CopyValue<Option<TooltipStore>>,
    hidden_at: CopyValue<f64>,
}

impl TooltipGroup {
    fn is_warm(self) -> bool {
        let has_one_shown = self.shown.get().is_some();
        let elapsed = now_ms() - self.hidden_at.get();
        has_one_shown || elapsed < f64::from(self.timeout)
    }

    fn follow(self, store: TooltipStore, is_open: bool) {
        let Ok(shown) = self.shown.try_peek().map(|shown| *shown) else {
            return;
        };
        let is_the_shown_one = shown == Some(store);
        if !is_open {
            if is_the_shown_one {
                self.shown.set(None);
                self.hidden_at.set(now_ms());
            }
            return;
        }
        let other = shown.filter(|_| !is_the_shown_one);
        if let Some(other) = other {
            other.is_instant.set(true);
            other.intent.close(OpenChangeReason::None);
        }
        self.shown.set(Some(store));
    }
}

ndekoui_gpui::control! {
    TooltipProvider as "tooltip-provider" {
        props {
            delay: u32 = TOOLTIP_DELAY_MS,
            timeout: u32 = PROVIDER_TIMEOUT,
        }
        options { close_delay: u32 }
    }
}

impl RenderOnce for TooltipProvider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let group = TooltipGroup {
            delay: self.delay,
            close_delay: self.close_delay,
            timeout: self.timeout,
            shown: use_hook(window, cx, || CopyValue::new(None)),
            hidden_at: use_hook(window, cx, || CopyValue::new(f64::NEG_INFINITY)),
        };
        provide(group, parts(self.children))
    }
}

ndekoui_gpui::control! {
    Tooltip as "tooltip" {
        props {
            default_open: bool = false,
            disabled: bool = false,
            disable_hoverable_popup: bool = false,
        }
        options {
            open: bool,
            handle: TooltipStore,
        }
        events { on_open_change((bool, OpenChangeReason)) }
    }
}

impl RenderOnce for Tooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_open = self.default_open;
        let own = use_hook(window, cx, || TooltipStore::new(default_open));
        let store = self.handle.unwrap_or(own);
        let layer = store.intent.layer;
        layer.follow(self.open, self.on_open_change);
        store.is_disabled.set(self.disabled);
        let keeps_on_popup = !self.disable_hoverable_popup;
        store.intent.keeps_on_popup.set(keeps_on_popup);
        let group = try_use_context::<TooltipGroup>(window, cx);
        let is_open = layer.is_open();
        let is_disabled = self.disabled;
        use_reactive_effect(window, cx, (is_open, is_disabled), move |state| {
            let (is_open, is_disabled) = state;
            if let Some(group) = group {
                group.follow(store, is_open);
            }
            if is_open && is_disabled {
                store.intent.close(OpenChangeReason::Disabled);
            }
        });
        use_drop(window, cx, move || {
            store.intent.stop_timer();
            if let Some(group) = group {
                group.follow(store, false);
            }
        });
        let scope = TooltipScope {
            intent: store.intent,
            is_instant: store.is_instant,
        };
        provide(store, provide(scope, parts(self.children)))
    }
}

/// What a trigger drawn by its caller must draw: its children, with the one that follows the
/// pointer among them.
pub struct TriggerRender {
    pub id: Option<SharedString>,
    pub is_open: bool,
    pub children: Vec<AnyElement>,
}

ndekoui_gpui::control! {
    TooltipTrigger as "tooltip-trigger" {
        props {
            button_disabled: bool = false,
            focusable_when_disabled: bool = false,
            plain: bool = false,
            close_on_click: bool = true,
        }
        options {
            handle: TooltipStore,
            payload: TooltipPayload,
            disabled: bool,
            delay: u32,
            close_delay: u32,
            render: Callback<TriggerRender, AnyElement>,
        }
        texts { href }
        events {
            on_click(ClickEvent),
            on_pointer_down(PointerEvent),
        }
    }
}

struct TipWiring {
    store: TooltipStore,
    trigger: TipTrigger,
    is_open: bool,
    probe: AnyElement,
    events: FocusEvents,
}

struct TipSettings {
    store: TooltipStore,
    id: Option<SharedString>,
    payload: Option<TooltipPayload>,
    is_disabled: bool,
    delay: Option<u32>,
    close_delay: Option<u32>,
    closes_on_press: bool,
}

/// Ties a trigger to its hint: what it draws inside itself, and what it does with the focus.
#[track_caller]
fn use_tip_wiring(window: &mut Window, cx: &mut App, settings: TipSettings) -> TipWiring {
    let store = settings.store;
    let intent = store.intent;
    let group = try_use_context::<TooltipGroup>(window, cx);
    let anchor = use_anchor(window, cx, intent.layer);
    use_drop(window, cx, move || store.leave(anchor));
    let trigger = TipTrigger {
        id: settings.id,
        anchor,
        payload: settings.payload,
    };
    store.join(trigger.clone());
    let group_delay = group.map_or(LONE_DELAY_MS, |group| group.delay);
    let group_close_delay = group.and_then(|group| group.close_delay);
    let close_delay = settings.close_delay.or(group_close_delay);
    let delays = Delays {
        open: settings.delay.unwrap_or(group_delay),
        close: close_delay.unwrap_or(0),
    };
    let is_enabled = !settings.is_disabled;
    let closes_on_press = settings.closes_on_press;
    let hovered = trigger.clone();
    let probe = TriggerProbe {
        anchor,
        on_hover: Rc::new(move |is_over| {
            if !is_over {
                intent.leave_trigger();
                return;
            }
            if is_enabled {
                store.enter(&hovered, delays, group);
            }
        }),
        on_press: Rc::new(move || {
            if closes_on_press {
                intent.close(OpenChangeReason::TriggerPress);
            }
        }),
    };
    let probe = use_trigger_probe(window, cx, probe).into_any_element();
    let is_keyboard = window.last_input_was_keyboard();
    let focused = trigger.clone();
    let events = FocusEvents {
        on_focus: Some(Callback::new(move |()| {
            if is_enabled && is_keyboard {
                store.focus(&focused);
            }
        })),
        on_blur: Some(Callback::new(move |()| {
            if intent.layer.hangs_from(anchor) {
                intent.close(OpenChangeReason::TriggerFocus);
            }
        })),
        on_mounted: None,
    };
    TipWiring {
        store,
        trigger,
        is_open: store.is_open() && intent.layer.hangs_from(anchor),
        probe,
        events,
    }
}

impl RenderOnce for TooltipTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let around = try_use_context::<TooltipStore>(window, cx);
        let store = self.handle.or(around);
        let store = store.expect("a tooltip trigger is drawn inside Tooltip or has a handle");
        let settings = TipSettings {
            store,
            id: self.attributes.name(),
            payload: self.payload,
            is_disabled: self.disabled.unwrap_or(false),
            delay: self.delay,
            close_delay: self.close_delay,
            closes_on_press: self.close_on_click,
        };
        let wiring = use_tip_wiring(window, cx, settings);
        let mut children = self.children;
        children.push(wiring.probe);
        let own_id = use_id(window, cx);
        if let Some(render) = self.render {
            let id = wiring.trigger.id.unwrap_or_else(|| own_id.into());
            if let Some(focus) = focus_handle_of(&id) {
                use_focus_events(window, cx, &focus, wiring.events);
            }
            return render.call(TriggerRender {
                id: Some(id),
                is_open: wiring.is_open,
                children,
            });
        }
        let focus = use_focus_handle(window, cx);
        use_focus_events(window, cx, &focus, wiring.events);
        let intent = store.intent;
        let closes_on_press = self.close_on_click;
        let on_click = self.on_click;
        let href = self.href;
        let mut attributes = self.attributes;
        if href.is_some() {
            attributes.set_default_role(Role::Link);
        }
        let button = BareButton {
            attributes,
            look: self.look,
            disabled: self.button_disabled,
            focusable_when_disabled: self.focusable_when_disabled,
        };
        let button = button_with_focus(window, cx, button, &focus, move |event, window, cx| {
            let is_kept = is_kept_by(on_click.as_ref(), event, window, cx);
            if !is_kept {
                control::follow(href.as_deref(), cx);
            }
            if closes_on_press {
                intent.close(OpenChangeReason::TriggerPress);
            }
        });
        button
            .data("popup-open", wiring.is_open)
            .on_key_down(move |event, _, cx| intent.layer.close_on_escape(event, cx))
            .when_some(self.on_pointer_down, |button, on_pointer_down| {
                button.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    control::handle(window, cx, || {
                        on_pointer_down.call(PointerEvent::pressed(event))
                    });
                })
            })
            .children(children)
            .into_any_element()
    }
}

ndekoui_gpui::control! { TooltipMenuTrigger as "tooltip-trigger" {} }

impl RenderOnce for TooltipMenuTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let store = use_context::<TooltipStore>(window, cx);
        let menu = use_menu(window, cx);
        let settings = TipSettings {
            store,
            id: self.attributes.name(),
            payload: None,
            is_disabled: menu.layer.is_open(),
            delay: None,
            close_delay: None,
            closes_on_press: true,
        };
        let wiring = use_tip_wiring(window, cx, settings);
        menu.layer.hang_from(wiring.trigger.anchor);
        let focus = use_focus_handle(window, cx);
        use_focus_events(window, cx, &focus, wiring.events);
        let button = BareButton {
            attributes: self.attributes,
            look: self.look,
            disabled: menu.is_disabled,
            focusable_when_disabled: false,
        };
        let button = button_with_focus(window, cx, button, &focus, |_, _, _| {});
        opens_menu(button, menu, menu.is_disabled)
            .children(self.children)
            .child(wiring.probe)
    }
}

fn bubble_top() -> Hsla {
    theme().popover
}

fn bubble_bottom() -> Hsla {
    let theme = theme();
    mix(theme.popover, theme.primary, 0.91)
}

fn bubble() -> Look {
    let theme = theme();
    let shade = black().opacity(0.06);
    let far = BoxShadow::new(px(0.0), px(4.0), shade)
        .blur_radius(px(6.0))
        .spread_radius(px(-1.0));
    let near = BoxShadow::new(px(0.0), px(2.0), shade)
        .blur_radius(px(4.0))
        .spread_radius(px(-2.0));
    Look::new()
        .relative()
        .max_w_64()
        .rounded(theme.radius_lg)
        .px_2()
        .py_1()
        .text_size(rems(0.75))
        .line_height(relative(1.375))
        .font_weight(FontWeight::MEDIUM)
        .balance()
        .text_color(theme.popover_foreground)
        .gradient(180.0, &[(bubble_top(), 0.0), (bubble_bottom(), 1.0)])
        .shadow_css(&[far, near])
        .ring(theme.hairline, theme.border)
        .transition(Moves::OPACITY | Moves::MOVE, 125, Curve::OutStrong)
        .starting(|look| look.scale(0.97).opacity(0.0))
        .ending(|look| look.scale(0.97).opacity(0.0).transition_duration(100))
}

fn arrow_fill(placement: Placement) -> Hsla {
    let is_on_top_edge = placement == Placement::Bottom;
    if is_on_top_edge {
        return bubble_top();
    }
    bubble_bottom()
}

ndekoui_gpui::control! {
    TooltipContent as "tooltip-content" {
        props {
            side: Side = Side::Top,
            side_offset: f64 = 8.0,
            align: Align = Align::Center,
            glide: bool = false,
            is_dark: bool = false,
        }
    }
}

fn tooltip_body(glides: bool, children: Vec<AnyElement>) -> AnyElement {
    if !glides {
        return div().children(children).into_any_element();
    }
    AnimatedSize::new()
        .axis(SizeAxis::Both)
        .content_look(Look::new().max_w(rems(15.5)))
        .children(children)
        .into_any_element()
}

ndekoui_gpui::control! {
    TooltipBubble as "tooltip-bubble" {
        props { glide: bool = false }
    }
}

impl RenderOnce for TooltipBubble {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_context::<TooltipScope>(window, cx).intent.layer;
        TooltipPopup::new()
            .attributes(self.attributes)
            .look(cn([bubble(), self.look]))
            .child(tooltip_body(self.glide, self.children))
            .child(PopupArrow::new(layer, arrow_fill))
    }
}

impl RenderOnce for TooltipContent {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let bubble = TooltipBubble::new()
            .attributes(self.attributes)
            .look(self.look)
            .glide(self.glide)
            .children(self.children);
        let popup = if self.is_dark {
            in_dark(bubble).into_any_element()
        } else {
            bubble.into_any_element()
        };
        let positioner = TooltipPositioner::new()
            .side(self.side)
            .side_offset(self.side_offset)
            .align(self.align)
            .when(self.glide, |positioner| positioner.glide_ms(GLIDE_MS))
            .child(popup);
        TooltipPortal::new().child(positioner)
    }
}
