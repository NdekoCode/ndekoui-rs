#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{MouseDownEvent, Pixels, Role};
pub use ndekoui_gpui::Orientation;
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::motion::{
    BoxSides, Carry, DragDirection, DragElastic, DragLimits, DragOptions, MeasuredElement, PanInfo,
    use_drag, use_measured_size,
};
use ndekoui_gpui::prelude::*;

const STILL: DragLimits = DragLimits::Sides(BoxSides {
    left: Some(0.0),
    right: Some(0.0),
    top: Some(0.0),
    bottom: Some(0.0),
});

const KEY_STEP: f64 = 5.0;

const WHOLE: f64 = 100.0;

/// How far from its line, on each side, a handle can be taken.
const REACH: Pixels = px(6.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelRule {
    size: f64,
    min: f64,
    max: f64,
    collapsed: Option<f64>,
}

impl PanelRule {
    pub const fn new(size: f64) -> Self {
        Self {
            size,
            min: 10.0,
            max: WHOLE,
            collapsed: None,
        }
    }

    pub const fn min(self, min: f64) -> Self {
        Self { min, ..self }
    }

    pub const fn max(self, max: f64) -> Self {
        Self { max, ..self }
    }

    pub const fn collapses_to(self, collapsed: f64) -> Self {
        Self {
            collapsed: Some(collapsed),
            ..self
        }
    }

    fn fit(self, wanted: f64) -> f64 {
        if let Some(collapsed) = self.collapsed {
            let halfway = (self.min + collapsed) / 2.0;
            if wanted < halfway {
                return collapsed;
            }
        }
        wanted.clamp(self.min, self.max)
    }
}

fn first_sizes_of(rules: &[PanelRule]) -> Vec<f64> {
    rules.iter().map(|rule| rule.size).collect()
}

fn moved_sizes_of(rules: &[PanelRule], sizes: &[f64], handle: usize, delta: f64) -> Vec<f64> {
    let after = handle + 1;
    let mut next = sizes.to_vec();
    let is_known = after < sizes.len() && after < rules.len();
    if !is_known {
        return next;
    }
    let total = sizes[handle] + sizes[after];
    let wanted = rules[handle].fit(sizes[handle] + delta);
    let rest = rules[after].fit(total - wanted);
    next[after] = rest;
    next[handle] = total - rest;
    next
}

fn is_collapsed_at(rules: &[PanelRule], sizes: &[f64], index: usize) -> bool {
    let rule = rules.get(index);
    let collapsed = rule.and_then(|rule| rule.collapsed);
    collapsed.is_some() && sizes.get(index).copied() == collapsed
}

fn handle_of(index: usize, count: usize) -> usize {
    let is_last = index + 1 == count;
    if is_last {
        return index.saturating_sub(1);
    }
    index
}

fn signed_delta_of(index: usize, handle: usize, growth: f64) -> f64 {
    if index == handle {
        return growth;
    }
    -growth
}

fn key_delta_of(key: &str, orientation: Orientation) -> Option<f64> {
    match (orientation, key) {
        (Orientation::Horizontal, "left") => Some(-KEY_STEP),
        (Orientation::Horizontal, "right") => Some(KEY_STEP),
        (Orientation::Vertical, "up") => Some(-KEY_STEP),
        (Orientation::Vertical, "down") => Some(KEY_STEP),
        (_, "home") => Some(-WHOLE),
        (_, "end") => Some(WHOLE),
        _ => None,
    }
}

fn collapsible_near(rules: &[PanelRule], handle: usize) -> Option<usize> {
    let sides = [handle, handle + 1];
    sides.into_iter().find(|index| {
        let rule = rules.get(*index);
        rule.is_some_and(|rule| rule.collapsed.is_some())
    })
}

fn reopened_by(rules: &[PanelRule], sizes: &[f64], handle: usize, delta: f64) -> Option<usize> {
    let mut growing = handle;
    if delta < 0.0 {
        growing = handle + 1;
    }
    is_collapsed_at(rules, sizes, growing).then_some(growing)
}

fn direction_of(orientation: Orientation) -> DragDirection {
    match orientation {
        Orientation::Horizontal => DragDirection::X,
        Orientation::Vertical => DragDirection::Y,
    }
}

/// The line between two panels stands across the way they are laid out.
fn separator_of(orientation: Orientation) -> gpui::Orientation {
    match orientation {
        Orientation::Horizontal => gpui::Orientation::Vertical,
        Orientation::Vertical => gpui::Orientation::Horizontal,
    }
}

fn length_of(measured: MeasuredElement, orientation: Orientation) -> Option<f64> {
    let size = measured.size()?;
    match orientation {
        Orientation::Horizontal => Some(size.width),
        Orientation::Vertical => Some(size.height),
    }
}

fn travelled_of(info: &PanInfo, orientation: Orientation) -> f64 {
    match orientation {
        Orientation::Horizontal => info.offset.x,
        Orientation::Vertical => info.offset.y,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct PanelLayout {
    rules: &'static [PanelRule],
    sizes: Signal<Vec<f64>>,
    open_sizes: Signal<Vec<f64>>,
}

#[track_caller]
pub fn use_panels(window: &mut Window, cx: &mut App, rules: &'static [PanelRule]) -> PanelLayout {
    PanelLayout {
        rules,
        sizes: use_signal(window, cx, || first_sizes_of(rules)),
        open_sizes: use_signal(window, cx, || first_sizes_of(rules)),
    }
}

impl PanelLayout {
    pub fn size_of(self, index: usize) -> f64 {
        let sizes = self.sizes.read();
        sizes.get(index).copied().unwrap_or_default()
    }

    pub fn is_collapsed(self, index: usize) -> bool {
        is_collapsed_at(self.rules, &self.sizes.read(), index)
    }

    pub fn reset(self) {
        self.sizes.set(first_sizes_of(self.rules));
    }

    pub fn toggle(self, index: usize) {
        let current = self.current();
        let is_collapsed = is_collapsed_at(self.rules, &current, index);
        let handle = handle_of(index, current.len());
        let mut growth = -WHOLE;
        if is_collapsed {
            let wanted = self.open_sizes.peek()[index];
            growth = wanted - current[index];
        } else {
            self.open_sizes.set(current.clone());
        }
        let delta = signed_delta_of(index, handle, growth);
        self.sizes
            .set(moved_sizes_of(self.rules, &current, handle, delta));
    }

    pub fn fold(self, index: usize) {
        let is_collapsed = is_collapsed_at(self.rules, &self.current(), index);
        if !is_collapsed {
            self.toggle(index);
        }
    }

    fn move_handle(self, from: &[f64], handle: usize, delta: f64) {
        let next = moved_sizes_of(self.rules, from, handle, delta);
        let is_new = *self.sizes.peek() != next;
        if is_new {
            self.sizes.set(next);
        }
    }

    fn nudge(self, handle: usize, delta: f64) {
        let current = self.current();
        let reopened = reopened_by(self.rules, &current, handle, delta);
        if let Some(reopened) = reopened {
            self.toggle(reopened);
            return;
        }
        self.move_handle(&current, handle, delta);
    }

    fn current(self) -> Vec<f64> {
        self.sizes.peek().clone()
    }
}

#[derive(Clone, Copy)]
struct GroupContext {
    layout: PanelLayout,
    orientation: Orientation,
    measured: MeasuredElement,
}

fn group(orientation: Orientation) -> Look {
    let look = Look::new()
        .relative()
        .flex()
        .size_full()
        .min_h_0()
        .min_w_0()
        .overflow_hidden();
    match orientation {
        Orientation::Horizontal => look.flex_row(),
        Orientation::Vertical => look.flex_col(),
    }
}

ndekoui_gpui::control! {
    /// The layout comes from `use_panels`.
    ResizableGroup as "resizable-group" {
        props { orientation: Orientation = Orientation::Horizontal }
        options { layout: PanelLayout }
    }
}

impl RenderOnce for ResizableGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layout = self.layout.expect("a resizable group has a layout");
        let context = GroupContext {
            layout,
            orientation: self.orientation,
            measured: use_measured_size(window, cx),
        };
        let panels = self
            .attributes
            .draw(cn([group(self.orientation), self.look]))
            .children(self.children)
            .child(context.measured.probe());
        provide(context, panels)
    }
}

ndekoui_gpui::control! {
    ResizablePanel as "resizable-panel" {
        props { index: usize = 0 }
    }
}

fn panel(size: f64) -> Look {
    let share = size / WHOLE;
    let panel = Look::new()
        .min_h_0()
        .min_w_0()
        .flex_shrink_1()
        .flex_basis(relative(share as f32))
        .overflow_hidden();
    let is_gone = size == 0.0;
    if is_gone {
        return panel.invisible();
    }
    panel
}

impl RenderOnce for ResizablePanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let group = use_context::<GroupContext>(window, cx);
        let size = group.layout.size_of(self.index);
        self.attributes
            .draw(cn([panel(size), self.look]))
            .data("collapsed", group.layout.is_collapsed(self.index))
            .children(self.children)
    }
}

/// The part that takes the pointer. It is wider than its line and lies over the panels.
fn handle(orientation: Orientation) -> Look {
    let theme = theme();
    let thickness = theme.hairline + REACH * 2.0;
    let handle = Look::new()
        .group("handle")
        .relative()
        .z(10)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .select_none();
    match orientation {
        Orientation::Horizontal => handle.w(thickness).mx(-REACH).cursor_col_resize(),
        Orientation::Vertical => handle.h(thickness).my(-REACH).cursor_row_resize(),
    }
}

fn line(orientation: Orientation) -> Look {
    let theme = theme();
    let hovered = theme.foreground.opacity(0.25);
    let line = Look::new()
        .bg(theme.border)
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_hover("handle", move |look| look.bg(hovered))
        .group_focus_visible("handle", move |look| look.bg(theme.primary))
        .group_data("handle", "resizing", move |look| look.bg(theme.primary));
    match orientation {
        Orientation::Horizontal => line.h_full().w(theme.hairline),
        Orientation::Vertical => line.w_full().h(theme.hairline),
    }
}

fn grip(orientation: Orientation) -> Look {
    let theme = theme();
    let resting = theme.foreground.opacity(0.2);
    let hovered = theme.foreground.opacity(0.4);
    let grip = Look::new()
        .absolute()
        .rounded_full()
        .bg(theme.card)
        .ring(theme.hairline, resting)
        .transition(Moves::SHADOW, 150, Curve::Default)
        .group_hover("handle", move |look| look.ring_color(hovered))
        .group_focus_visible("handle", move |look| look.ring_color(theme.primary))
        .group_data("handle", "resizing", move |look| {
            look.ring_color(theme.primary)
        });
    match orientation {
        Orientation::Horizontal => grip.h_7().w_1p5(),
        Orientation::Vertical => grip.h_1p5().w_7(),
    }
}

ndekoui_gpui::control! {
    ResizableHandle as "resizable-handle" {
        props {
            index: usize = 0,
            with_grip: bool = false,
        }
        texts { label }
    }
}

impl RenderOnce for ResizableHandle {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let group = use_context::<GroupContext>(window, cx);
        let layout = group.layout;
        let orientation = group.orientation;
        let index = self.index;
        let start = use_hook(window, cx, || CopyValue::new(Vec::<f64>::new()));
        let on_start = Callback::new(move |_: PanInfo| start.set(layout.current()));
        let on_drag = Callback::new(move |info: PanInfo| {
            let Some(length) = length_of(group.measured, orientation) else {
                return;
            };
            let share = travelled_of(&info, orientation) / length;
            layout.move_handle(&start.get(), index, share * WHOLE);
        });
        let options = DragOptions {
            limits: STILL,
            elastic: DragElastic::Off,
            has_momentum: false,
            listens: false,
            on_start: Some(on_start),
            on_drag: Some(on_drag),
            ..DragOptions::new(Some(direction_of(orientation)))
        };
        let drag = use_drag(window, cx, options);
        let own_focus = use_focus_handle(window, cx);
        let focus = self.attributes.focus_of(window, cx, &own_focus, true);
        self.attributes.set_default_role(Role::Splitter);
        self.attributes.set_default_label(self.label);
        let rule = layout.rules[index];
        let lowest = rule.collapsed.unwrap_or(rule.min);
        let grip = self.with_grip.then(|| div().look(grip(orientation)));
        self.attributes
            .draw(handle(orientation))
            .data("resizing", drag.is_dragging())
            .aria_orientation(separator_of(orientation))
            .aria_numeric_value(layout.size_of(index).round())
            .aria_min_numeric_value(lowest)
            .aria_max_numeric_value(rule.max)
            .track_focus(&focus)
            .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, _| {
                let is_double = event.click_count == 2;
                if is_double {
                    layout.reset();
                    return;
                }
                drag.start(event);
            })
            .on_key_down(move |event, _, cx| {
                let key = event.keystroke.key.as_str();
                if key == "enter" {
                    let near = collapsible_near(layout.rules, index);
                    if let Some(near) = near {
                        cx.stop_propagation();
                        layout.toggle(near);
                    }
                    return;
                }
                let Some(delta) = key_delta_of(key, orientation) else {
                    return;
                };
                cx.stop_propagation();
                layout.nudge(index, delta);
            })
            .child(div().look(cn([line(orientation), self.look])))
            .children(grip)
            .carried(drag)
    }
}
