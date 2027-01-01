#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::rc::Rc;

use gpui::{Bounds, ClickEvent, FocusHandle, KeyDownEvent, MouseDownEvent, Pixels, Role, canvas};
use gpui_base::motion::transition;
use ndekoui_gpui::control::{self, Arrows, Attributes, Roving, use_focus_handle, use_roving};
use ndekoui_gpui::focus_trap::InitialFocusTarget;
use ndekoui_gpui::hover::{HoverIntent, TriggerProbe, pointer_watch, use_trigger_probe};
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::layer::{
    Anchor, BareButton, EXIT_MS, Spot, Stage, button_with_focus, float_beside, floating, glide,
    is_kept_by, mark_trigger, parts, use_anchor, use_focus_out, use_popup_focus, use_stage,
};
use ndekoui_gpui::look::Boxed;
use ndekoui_gpui::motion::use_measured_size;
use ndekoui_gpui::popup::InteractionType;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

pub use ndekoui_gpui::Orientation;
pub use ndekoui_gpui::popup::OpenChangeReason;

const DELAY_MS: u32 = 50;

const CLOSE_DELAY_MS: u32 = 50;

/// A click that follows the hover which opened the menu does not close it.
const PATIENT_CLICK_MS: f64 = 500.0;

const MORPH_MS: u64 = 250;

const SIDE_OFFSET: f64 = 8.0;

const NARROW: Pixels = px(640.0);

type ValueChange = Callback<(Option<String>, OpenChangeReason)>;

/// The content of an item, on its way to the popup that all the items share.
struct Panel {
    element: AnyElement,
    is_current: bool,
}

#[derive(Clone, Copy)]
struct NavigationMenuState {
    intent: HoverIntent,
    value: Signal<Option<String>>,
    on_value_change: CopyValue<Option<ValueChange>>,
    orientation: Orientation,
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
            self.hovered_at.set(now_ms() + f64::from(DELAY_MS));
            self.intent.open_after(DELAY_MS, CLOSE_DELAY_MS, anchor);
            return;
        }
        let is_active = self.is_active(item);
        if !is_active {
            self.hovered_at.set(now_ms());
        }
        self.turn_to(anchor);
        self.set_value(Some(item.to_string()), OpenChangeReason::TriggerHover);
        self.intent.open_after(0, CLOSE_DELAY_MS, anchor);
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
        let is_just_hovered = since_hover < PATIENT_CLICK_MS;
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
struct NavigationRow(Roving);

#[derive(Clone)]
struct NavigationItem(SharedString);

ndekoui_gpui::control! {
    NavigationMenu as "navigation-menu" {
        props { orientation: Orientation = Orientation::Horizontal }
        options { value: Signal<Option<String>> }
        texts { default_value }
        events { on_value_change((Option<String>, OpenChangeReason)) }
    }
}

impl RenderOnce for NavigationMenu {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_value = self.default_value.map(String::from);
        let own_value = use_signal(window, cx, || default_value);
        let state = NavigationMenuState {
            intent: use_hook(window, cx, || HoverIntent::new(false)),
            value: self.value.unwrap_or(own_value),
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
        let layer = state.intent.layer;
        let change = Callback::new(move |(is_open, reason)| {
            let next = state.wanted.get().filter(|_| is_open);
            state.set_value(next, reason);
        });
        let is_open = state.value.get().is_some();
        layer.follow(Some(is_open), Some(change));
        let intent = state.intent;
        use_drop(window, cx, move || intent.stop_timer());
        let stage = use_stage(window, cx, is_open, EXIT_MS);
        let was_popup_drawn = state.is_popup_drawn.get();
        state.is_popup_drawn.set(stage.is_mounted);
        state.follow_value(was_popup_drawn);
        self.attributes.set_default_role(Role::Navigation);
        let whole = Look::new().relative().flex_shrink_0();
        let bar = self
            .attributes
            .draw(cn([whole, self.look]))
            .children(self.children);
        // Drawn after the bar, whose items have handed it their panels by then.
        let popup = NavigationMenuPopup {
            key: Key::here(),
            state,
            stage,
        };
        let whole = parts(vec![bar.into_any_element(), popup.into_any_element()]);
        provide(layer, provide(state, whole))
    }
}

fn popup() -> Look {
    Look::new()
        .surface_raised()
        .relative()
        .flex()
        .items_start()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .transition(
            Moves::OPACITY | Moves::MOVE | Moves::SIZE,
            MORPH_MS,
            Curve::OutStrong,
        )
        .starting(|look| look.scale(0.95).opacity(0.0))
        .ending(|look| look.scale(0.95).opacity(0.0).transition_duration(EXIT_MS))
}

struct NavigationMenuPopup {
    key: Key,
    state: NavigationMenuState,
    stage: Stage,
}

component!(NavigationMenuPopup);

impl RenderOnce for NavigationMenuPopup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state;
        let stage = self.stage;
        let layer = state.intent.layer;
        let is_open = layer.is_open();
        let measured = use_measured_size(window, cx);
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
        let panels = state.panels.with_mut(std::mem::take);
        if !stage.is_mounted {
            return floating(None);
        }
        let mut look = cn([popup(), layer.origin()]);
        // The popup takes the size of its panel, then goes from one size to the next.
        let size = measured.size().filter(|_| !stage.is_first);
        if let Some(size) = size {
            let width = px(size.width as f32);
            let height = px(size.height as f32);
            look = look.w(width).h(height);
        }
        let mut popup = layer
            .described(Attributes::new("popup"), Role::Group)
            .draw(look)
            .track_focus(&inside.tab_stop(false))
            .on_key_down(move |event, _, cx| layer.close_on_escape(event, cx))
            .when(is_open, |popup| {
                popup.on_mouse_down_out(move |event, _, _| state.press_outside(event))
            });
        for panel in panels {
            let mut place = Look::new().absolute().top_0().left_0();
            if panel.is_current {
                place = Look::new().relative().flex_shrink_0();
            }
            let holder = div()
                .look(place)
                .child(panel.element)
                .when(panel.is_current, |holder| holder.child(measured.probe()));
            popup = popup.child(holder);
        }
        let popup = stage
            .mark(popup, is_open)
            .child(pointer_watch(state.intent));
        let mut anchor = layer.anchor_bounds();
        if is_open {
            anchor = transition("glide", anchor, glide(MORPH_MS), window, cx);
        }
        let spot = Spot {
            side_offset: SIDE_OFFSET,
            ..Spot::default()
        };
        float_beside(layer, anchor, spot, popup, window)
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

ndekoui_gpui::control! { NavigationMenuList as "navigation-menu-list" {} }

impl RenderOnce for NavigationMenuList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<NavigationMenuState>(window, cx);
        let roving = use_roving(window, cx, arrows_of(state.orientation), true);
        let row = Look::new().relative().flex().items_center().gap_1();
        let list = self
            .attributes
            .draw(cn([row, self.look]))
            .children(self.children)
            .child(list_probe(state));
        provide(NavigationRow(roving), list)
    }
}

ndekoui_gpui::control! {
    NavigationMenuItem as "navigation-menu-item" {
        texts { value }
    }
}

impl RenderOnce for NavigationMenuItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own_value = SharedString::from(use_id(window, cx));
        let value = self.value.unwrap_or(own_value);
        let look = cn([Look::new().relative(), self.look]);
        let item = self.attributes.draw(look).children(self.children);
        provide(NavigationItem(value), item)
    }
}

pub fn navigation_menu_trigger_style() -> Look {
    let theme = theme();
    let lit = theme.foreground.opacity(0.05);
    let ring = theme.ring.opacity(0.25);
    Look::new()
        .flex()
        .h_8()
        .items_center()
        .justify_center()
        .gap_1()
        .rounded(theme.radius_md)
        .px_3()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(lit).text_color(theme.foreground))
        .focus_visible(move |look| look.ring(px(3.0), ring))
        .when_data("popup-open", move |look| {
            look.bg(lit).text_color(theme.foreground)
        })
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

fn chevron(is_open: bool) -> impl IntoElement {
    let mut look = Look::new()
        .size_3p5()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .rotate(0.0);
    if is_open {
        look = look.rotate(180.0);
    }
    ChevronDownIcon::new().look(look)
}

ndekoui_gpui::control! {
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
            look: cn([navigation_menu_trigger_style(), self.look]),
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
            .child(chevron(is_active))
            .child(probe)
    }
}

/// The panel slides in from the side of its trigger, and out on the other side.
fn content_motion(enters_from: f32, is_replacing: bool) -> Look {
    let look = Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, MORPH_MS, Curve::OutStrong)
        .ending(move |look| look.opacity(0.0).translate_x(relative(-enters_from)));
    if !is_replacing {
        return look;
    }
    look.starting(move |look| look.opacity(0.0).translate_x(relative(enters_from)))
}

fn content_width(window: &Window) -> Look {
    let page = window.viewport_size().width;
    if page < NARROW {
        return Look::new().w(page - px(40.0));
    }
    Look::new().min_w_80()
}

ndekoui_gpui::control! { NavigationMenuContent as "navigation-menu-content" {} }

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
        let mut enters_from = -0.5;
        if state.goes_right.get() {
            enters_from = 0.5;
        }
        let is_replacing = state.previous.get().is_some();
        let look = cn([
            Look::new().p_2(),
            content_width(window),
            content_motion(enters_from, is_replacing),
            self.look,
        ]);
        let content = self
            .attributes
            .draw(look)
            .data("open", is_current)
            .data("ending-style", !is_current)
            .children(self.children);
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

pub fn link() -> Look {
    let theme = theme();
    let lit = theme.foreground.opacity(0.04);
    let current = theme.primary.opacity(0.06);
    let ring = theme.ring.opacity(0.25);
    Look::new()
        .flex()
        .flex_col()
        .gap_1()
        .rounded(theme.radius_lg)
        .p_2p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(lit))
        .when_data("active", move |look| look.bg(current))
        .focus_visible(move |look| look.ring(px(3.0), ring))
}

ndekoui_gpui::control! {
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
            look: cn([link(), self.look]),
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
