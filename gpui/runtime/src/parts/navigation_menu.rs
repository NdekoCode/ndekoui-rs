//! A navigation menu without a style: a bar whose items share one popup, which goes from one
//! content to the next.

use std::rc::Rc;

use gpui::{
    Bounds, ClickEvent, FocusHandle, KeyDownEvent, Length, MouseDownEvent, Pixels, Role, canvas,
};
pub use ndekoui_core::Orientation;
pub use ndekoui_core::hover_intent::TriggerId;
pub use ndekoui_core::navigation_menu::*;
pub use ndekoui_core::popup::OpenChangeReason;
pub use ndekoui_core::position::{Align, Side};

use crate::control;
use crate::control::{Arrows, Roving, use_focus_handle, use_roving};
use crate::focus_trap::{InitialFocusTarget, InteractionType};
use crate::hover::{HoverIntent, TriggerProbe, pointer_watch, use_trigger_probe};
use crate::layer::{
    Anchor, BareButton, EXIT_MS, Positioned, PositionerScope, Spot, Stage, button_with_focus,
    floating, is_kept_by, mark_side, mark_trigger, parts, use_anchor, use_focus_out,
    use_popup_focus, use_positioned, use_stage,
};
use crate::motion::{MeasuredElement, use_measured_size};
use crate::position::Anchor as PageAnchor;
use crate::prelude::*;
use crate::time::now_ms;

/// How long a content takes to go from one side of the popup to the other.
const MORPH_MS: u64 = 250;

pub type ValueCheck = Callback<(Option<String>, OpenChangeReason), bool>;

type ValueChange = Callback<(Option<String>, OpenChangeReason)>;

/// The content of an item, on its way to the popup that all the items share.
struct Panel {
    element: AnyElement,
    is_current: bool,
}

/// Provided by the root to its parts.
#[derive(Clone, Copy)]
pub struct NavigationMenuState {
    pub intent: HoverIntent,
    value: Signal<Option<String>>,
    on_value_change: CopyValue<Option<ValueChange>>,
    accepts_change: CopyValue<Option<ValueCheck>>,
    pub orientation: Orientation,
    delay: u32,
    close_delay: u32,
    stage: Stage,
    measured: MeasuredElement,
    /// The item that the layer opens for.
    wanted: CopyValue<Option<String>>,
    /// The item in the popup, which stays there while the popup leaves.
    shown: CopyValue<Option<String>>,
    /// The item that the popup showed before, when it went from one to the other.
    previous: CopyValue<Option<String>>,
    goes_right: CopyValue<bool>,
    hovered_at: CopyValue<f64>,
    is_popup_drawn: CopyValue<bool>,
    list: CopyValue<Bounds<Pixels>>,
    panels: CopyValue<Vec<Panel>>,
}

impl NavigationMenuState {
    fn is_active(&self, item: &str) -> bool {
        let value = self.value.get();
        value.as_deref() == Some(item)
    }

    fn set_value(&self, next: Option<String>, reason: OpenChangeReason) {
        let is_same = *self.value.peek() == next;
        if is_same {
            return;
        }
        let accepts_change = self.accepts_change.get();
        if let Some(accepts_change) = accepts_change {
            let is_accepted = accepts_change.call((next.clone(), reason));
            if !is_accepted {
                return;
            }
        }
        let on_value_change = self.on_value_change.get();
        self.value.set(next.clone());
        if let Some(on_value_change) = on_value_change {
            on_value_change.call((next, reason));
        }
    }

    /// Remembers which way the popup goes, and hangs it from this trigger.
    fn turn_to(&self, anchor: Anchor) {
        let layer = self.intent.layer;
        if layer.hangs_from(anchor) {
            return;
        }
        let before = layer.anchor_bounds();
        let after = *anchor.peek();
        self.goes_right.set(after.left() > before.left());
        layer.hang_from(anchor);
    }

    fn hover(&self, item: &str, anchor: Anchor) {
        let is_open = self.value.peek().is_some();
        self.wanted.set(Some(item.to_string()));
        if !is_open {
            self.hovered_at.set(now_ms() + f64::from(self.delay));
            self.intent.open_after(self.delay, self.close_delay, anchor);
            return;
        }
        let is_active = self.is_active(item);
        if !is_active {
            self.hovered_at.set(now_ms());
        }
        self.turn_to(anchor);
        self.set_value(Some(item.to_string()), OpenChangeReason::TriggerHover);
        self.intent.open_after(0, self.close_delay, anchor);
    }

    /// Opens the item until it is closed, wherever the pointer goes.
    fn open(&self, item: &str, anchor: Anchor, reason: OpenChangeReason) {
        self.wanted.set(Some(item.to_string()));
        self.turn_to(anchor);
        self.set_value(Some(item.to_string()), reason);
        self.intent.open_with_focus(anchor);
    }

    fn press(&self, item: &str, anchor: Anchor) {
        let since_hover = now_ms() - self.hovered_at.get();
        // A click that follows the hover which opened the menu does not close it.
        let is_just_hovered = since_hover < f64::from(PATIENT_CLICK_THRESHOLD);
        let closes = self.is_active(item) && !is_just_hovered;
        self.hovered_at.set(0.0);
        if closes {
            self.intent.close(OpenChangeReason::TriggerPress);
            return;
        }
        self.intent.layer.forget_opened_with();
        self.open(item, anchor, OpenChangeReason::TriggerPress);
    }

    fn opens_on(&self, event: &KeyDownEvent) -> bool {
        let key = event.keystroke.key.as_str();
        match self.orientation {
            Orientation::Horizontal => key == "down",
            Orientation::Vertical => key == "right",
        }
    }

    /// Follows the value of this draw, whoever changed it.
    fn follow_value(&self, was_popup_drawn: bool) {
        let Some(value) = self.value.get() else {
            return;
        };
        let shown = self.shown.get();
        if !was_popup_drawn {
            self.previous.set(None);
            self.shown.set(Some(value));
            return;
        }
        let is_same = shown.as_ref() == Some(&value);
        if is_same {
            return;
        }
        self.previous.set(shown);
        self.shown.set(Some(value));
    }

    fn press_outside(&self, event: &MouseDownEvent) {
        let is_on_list = self.list.get().contains(&event.position);
        if !is_on_list {
            self.intent.layer.press_outside(event);
        }
    }
}

/// The triggers and links that the arrows go through: those of the bar, or those of a panel.
#[derive(Clone, Copy)]
pub struct NavigationRow(pub Roving);

/// Provided by an item to its trigger and its content.
#[derive(Clone)]
pub struct NavigationItem(pub SharedString);

control! {
    NavigationMenuRoot as "navigation-menu" {
        props {
            delay: u32 = DEFAULT_DELAY,
            close_delay: u32 = DEFAULT_CLOSE_DELAY,
            orientation: Orientation = Orientation::Horizontal,
        }
        options {
            value: Signal<Option<String>>,
            accepts_change: ValueCheck,
        }
        texts { default_value }
        events { on_value_change((Option<String>, OpenChangeReason)) }
    }
}

impl RenderOnce for NavigationMenuRoot {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_value = self.default_value.map(String::from);
        let own_value = use_signal(window, cx, || default_value);
        let value = self.value.unwrap_or(own_value);
        let is_open = value.get().is_some();
        let state = NavigationMenuState {
            intent: use_hook(window, cx, || HoverIntent::new(false)),
            value,
            accepts_change: use_hook(window, cx, || CopyValue::new(None)),
            delay: self.delay,
            close_delay: self.close_delay,
            stage: use_stage(window, cx, is_open, EXIT_MS),
            measured: use_measured_size(window, cx),
            on_value_change: use_hook(window, cx, || CopyValue::new(None)),
            orientation: self.orientation,
            wanted: use_hook(window, cx, || CopyValue::new(None)),
            shown: use_hook(window, cx, || CopyValue::new(None)),
            previous: use_hook(window, cx, || CopyValue::new(None)),
            goes_right: use_hook(window, cx, || CopyValue::new(true)),
            hovered_at: use_hook(window, cx, || CopyValue::new(0.0)),
            is_popup_drawn: use_hook(window, cx, || CopyValue::new(false)),
            list: use_hook(window, cx, || CopyValue::new(Bounds::default())),
            panels: use_hook(window, cx, || CopyValue::new(Vec::new())),
        };
        state.on_value_change.set(self.on_value_change);
        state.accepts_change.set(self.accepts_change);
        let layer = state.intent.layer;
        let change = Callback::new(move |(is_open, reason)| {
            let next = state.wanted.get().filter(|_| is_open);
            state.set_value(next, reason);
        });
        layer.follow(Some(is_open), Some(change));
        let intent = state.intent;
        use_drop(window, cx, move || intent.stop_timer());
        let was_popup_drawn = state.is_popup_drawn.get();
        state.is_popup_drawn.set(state.stage.is_mounted);
        state.follow_value(was_popup_drawn);
        self.attributes.set_default_role(Role::Navigation);
        let bar = self
            .attributes
            .draw(self.look)
            .data("open", is_open)
            .children(self.children);
        provide(layer, provide(state, bar))
    }
}

/// Provided by the portal to the popup: the portal stays while the popup comes and goes.
#[derive(Clone)]
struct PortalFocus(FocusHandle);

control! {
    /// Written after the list, whose items have handed it their contents by then.
    NavigationMenuPortal as "navigation-menu-portal" {}
}

impl RenderOnce for NavigationMenuPortal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<NavigationMenuState>(window, cx);
        let layer = state.intent.layer;
        let inside = use_focus_handle(window, cx);
        let choose = Callback::new(|opened_with: Option<InteractionType>| {
            let is_from_key = opened_with == Some(InteractionType::Keyboard);
            if is_from_key {
                return InitialFocusTarget::FirstTabbable;
            }
            InitialFocusTarget::Unchanged
        });
        use_popup_focus(window, cx, layer, &inside, Some(choose));
        use_focus_out(window, cx, layer, &inside, move || {
            state.intent.close(OpenChangeReason::FocusOut);
        });
        if !state.stage.is_mounted {
            state.panels.set(Vec::new());
            return floating(None).into_any_element();
        }
        provide(PortalFocus(inside), parts(self.children)).into_any_element()
    }
}

/// The popup takes the size of its content, then goes from one size to the next.
fn size_measures(state: NavigationMenuState) -> Look {
    let size = state.measured.size().filter(|_| !state.stage.is_first);
    let mut width = Length::Auto;
    let mut height = Length::Auto;
    if let Some(size) = size {
        width = px(size.width as f32).into();
        height = px(size.height as f32).into();
    }
    Look::new()
        .var("positioner-width", width)
        .var("positioner-height", height)
        .var("popup-width", width)
        .var("popup-height", height)
}

control! {
    NavigationMenuPositioner as "navigation-menu-positioner" {
        props {
            side: Side = Side::Bottom,
            side_offset: f64 = 0.0,
            align: Align = Align::Center,
            align_offset: f64 = 0.0,
            edge_gap: f64 = 5.0,
            glide_ms: u64 = 0,
        }
        options { anchor: PageAnchor }
    }
}

impl RenderOnce for NavigationMenuPositioner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<NavigationMenuState>(window, cx);
        let positioned = Positioned {
            anchor: self.anchor.map(|anchor| anchor.bounds()),
            spot: Spot {
                side: self.side,
                side_offset: self.side_offset,
                align: self.align,
                align_offset: self.align_offset,
                edge_gap: px(self.edge_gap as f32),
                ..Spot::default()
            },
            glide_ms: self.glide_ms,
            attributes: self.attributes,
            look: cn([size_measures(state), self.look]),
            children: self.children,
        };
        use_positioned(window, cx, state.intent.layer, positioned)
    }
}

control! { NavigationMenuPopup as "navigation-menu-popup" {} }

impl RenderOnce for NavigationMenuPopup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<NavigationMenuState>(window, cx);
        let PortalFocus(inside) = use_context(window, cx);
        let placed = use_context::<PositionerScope>(window, cx);
        let layer = state.intent.layer;
        let is_open = layer.is_open();
        let popup = layer
            .described(self.attributes, Role::Navigation)
            .draw(cn([layer.origin(), self.look]))
            .track_focus(&inside.tab_stop(false))
            .on_key_down(move |event, _, cx| layer.close_on_escape(event, cx))
            .when(is_open, |popup| {
                popup.on_mouse_down_out(move |event, _, _| state.press_outside(event))
            })
            .children(self.children)
            .child(pointer_watch(state.intent));
        let popup = mark_side(popup, layer, placed);
        state.stage.mark(popup, is_open)
    }
}

control! {
    /// Draws the content of the open item, and the one before while it leaves.
    NavigationMenuViewport as "navigation-menu-viewport" {}
}

impl RenderOnce for NavigationMenuViewport {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<NavigationMenuState>(window, cx);
        let panels = state.panels.with_mut(std::mem::take);
        let row = Look::new().relative().flex().items_start();
        let mut viewport = self.attributes.draw(cn([row, self.look]));
        for panel in panels {
            let mut place = Look::new().absolute().top_0().left_0();
            if panel.is_current {
                place = Look::new().relative().flex_shrink_0();
            }
            let holder = div()
                .look(place)
                .child(panel.element)
                .when(panel.is_current, |holder| {
                    holder.child(state.measured.probe())
                });
            viewport = viewport.child(holder);
        }
        viewport
    }
}

/// Follows the box of the bar: a press on another trigger does not close the menu first.
fn list_probe(state: NavigationMenuState) -> impl IntoElement {
    canvas(move |bounds, _, _| state.list.set(bounds), |_, (), _, _| {})
        .absolute()
        .inset(px(0.0))
}

fn arrows_of(orientation: Orientation) -> Arrows {
    match orientation {
        Orientation::Horizontal => Arrows::Horizontal,
        Orientation::Vertical => Arrows::Vertical,
    }
}

control! { NavigationMenuList as "navigation-menu-list" {} }

impl RenderOnce for NavigationMenuList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<NavigationMenuState>(window, cx);
        let roving = use_roving(window, cx, arrows_of(state.orientation), true);
        // The box of the list is read from inside it.
        let whole = Look::new().relative();
        let list = self
            .attributes
            .draw(cn([whole, self.look]))
            .children(self.children)
            .child(list_probe(state));
        provide(NavigationRow(roving), list)
    }
}

control! {
    NavigationMenuItem as "navigation-menu-item" {
        texts { value }
    }
}

impl RenderOnce for NavigationMenuItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own_value = SharedString::from(use_id(window, cx));
        let value = self.value.unwrap_or(own_value);
        let item = self.attributes.draw(self.look).children(self.children);
        provide(NavigationItem(value), item)
    }
}

/// Lets the arrows reach this element and leave it.
fn in_row(
    element: Boxed,
    row: Option<NavigationRow>,
    name: SharedString,
    focus: &FocusHandle,
    is_disabled: bool,
    window: &Window,
) -> Boxed {
    let Some(NavigationRow(roving)) = row else {
        return element;
    };
    roving.join(window, &name, focus, is_disabled, None);
    element.on_key_down(move |event, window, cx| {
        roving.press(event, &name, window, cx);
    })
}

control! {
    NavigationMenuTrigger as "navigation-menu-trigger" {
        props { disabled: bool = false }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for NavigationMenuTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<NavigationMenuState>(window, cx);
        let NavigationItem(item) = use_context(window, cx);
        let row = try_use_context::<NavigationRow>(window, cx);
        let layer = state.intent.layer;
        let anchor = use_anchor(window, cx, layer);
        let is_active = state.is_active(&item);
        if is_active {
            state.turn_to(anchor);
        }
        let is_disabled = self.disabled;
        let focus = use_focus_handle(window, cx);
        let hovered = item.clone();
        let probe = TriggerProbe {
            anchor,
            on_hover: Rc::new(move |is_over| {
                if is_disabled {
                    return;
                }
                if is_over {
                    state.hover(&hovered, anchor);
                    return;
                }
                state.intent.leave_trigger();
            }),
            on_press: Rc::new(|| {}),
        };
        let probe = use_trigger_probe(window, cx, probe);
        let on_click = self.on_click;
        let button = BareButton {
            attributes: self.attributes,
            look: cn([Look::new().relative(), self.look]),
            disabled: is_disabled,
            focusable_when_disabled: false,
        };
        let pressed = item.clone();
        let button = button_with_focus(window, cx, button, &focus, move |event, window, cx| {
            let is_kept = is_kept_by(on_click.as_ref(), event, window, cx);
            if !is_kept {
                state.press(&pressed, anchor);
            }
        });
        let opened = item.clone();
        let button = mark_trigger(button, is_active).on_key_down(move |event, _, cx| {
            layer.close_on_escape(event, cx);
            let opens = !is_disabled && state.opens_on(event);
            if !opens {
                return;
            }
            cx.stop_propagation();
            layer.set_opened_with(true);
            state.open(&opened, anchor, OpenChangeReason::ListNavigation);
        });
        in_row(button, row, item, &focus, is_disabled, window)
            .children(self.children)
            .child(probe)
    }
}

control! { NavigationMenuContent as "navigation-menu-content" {} }

impl RenderOnce for NavigationMenuContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<NavigationMenuState>(window, cx);
        let NavigationItem(item) = use_context(window, cx);
        let is_current = state.shown.get().as_deref() == Some(item.as_ref());
        let was_previous = state.previous.get().as_deref() == Some(item.as_ref());
        let stage = use_stage(window, cx, is_current, MORPH_MS);
        let roving = use_roving(window, cx, Arrows::Both, true);
        let is_leaving = stage.is_mounted && was_previous;
        let is_drawn = state.is_popup_drawn.get() && (is_current || is_leaving);
        if !is_drawn {
            return control::nothing();
        }
        let is_replacing = state.previous.get().is_some();
        let goes_right = state.goes_right.get();
        let slides_right = is_replacing && goes_right;
        let slides_left = is_replacing && !goes_right;
        let content = self
            .attributes
            .draw(self.look)
            .data("activation-direction=right", slides_right)
            .data("activation-direction=left", slides_left);
        let content = stage.mark(content, is_current).children(self.children);
        let panel = Panel {
            element: div()
                .id(item)
                .child(provide(NavigationRow(roving), content))
                .into_any_element(),
            is_current,
        };
        state.panels.with_mut(|panels| panels.push(panel));
        control::nothing()
    }
}

control! {
    NavigationMenuLink as "navigation-menu-link" {
        props {
            active: bool = false,
            close_on_click: bool = false,
        }
        texts { href }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for NavigationMenuLink {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<NavigationMenuState>(window, cx);
        let row = try_use_context::<NavigationRow>(window, cx);
        let name = SharedString::from(use_id(window, cx));
        let focus = use_focus_handle(window, cx);
        let on_click = self.on_click;
        let href = self.href;
        let closes = self.close_on_click;
        self.attributes.set_default_role(Role::Link);
        let button = BareButton {
            attributes: self.attributes,
            look: self.look,
            disabled: false,
            focusable_when_disabled: false,
        };
        let button = button_with_focus(window, cx, button, &focus, move |event, window, cx| {
            let is_kept = is_kept_by(on_click.as_ref(), event, window, cx);
            if !is_kept {
                control::follow(href.as_deref(), cx);
            }
            if closes {
                state.intent.close(OpenChangeReason::LinkPress);
            }
        });
        in_row(button, row, name, &focus, false, window)
            .data("active", self.active)
            .data("aria-current=page", self.active)
            .children(self.children)
    }
}
