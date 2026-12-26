#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
pub use ndekoui_leptos::Orientation;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, MeasuredElement, PanInfo,
    use_drag, use_measured_size,
};

const GROUP: &str = "flex size-full min-h-0 min-w-0 overflow-hidden";

const PANEL: &str = "min-h-0 min-w-0 overflow-hidden";

const HANDLE: &str = "group/handle bg-border hover:bg-foreground/25 focus-visible:bg-primary data-resizing:bg-primary relative z-10 flex shrink-0 touch-none items-center justify-center transition-colors duration-150 outline-none select-none before:absolute";

const HANDLE_ACROSS: &str = "w-(--hairline) cursor-col-resize before:inset-y-0 before:-inset-x-1.5";

const HANDLE_DOWN: &str = "h-(--hairline) cursor-row-resize before:inset-x-0 before:-inset-y-1.5";

const GRIP: &str = "bg-card hairline-ring ring-foreground/20 group-hover/handle:ring-foreground/40 group-focus-visible/handle:ring-primary group-data-resizing/handle:ring-primary pointer-events-none absolute rounded-full transition-[box-shadow] duration-150";

const STILL: DragLimits = DragLimits::Sides(BoxSides {
    left: Some(0.0),
    right: Some(0.0),
    top: Some(0.0),
    bottom: Some(0.0),
});

const KEY_STEP: f64 = 5.0;

const WHOLE: f64 = 100.0;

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
        (Orientation::Horizontal, "ArrowLeft") => Some(-KEY_STEP),
        (Orientation::Horizontal, "ArrowRight") => Some(KEY_STEP),
        (Orientation::Vertical, "ArrowUp") => Some(-KEY_STEP),
        (Orientation::Vertical, "ArrowDown") => Some(KEY_STEP),
        (_, "Home") => Some(-WHOLE),
        (_, "End") => Some(WHOLE),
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

fn separator_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => "vertical",
        Orientation::Vertical => "horizontal",
    }
}

fn group_flow_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => "flex-row",
        Orientation::Vertical => "flex-col",
    }
}

fn handle_shape_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => HANDLE_ACROSS,
        Orientation::Vertical => HANDLE_DOWN,
    }
}

fn grip_shape_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => "h-7 w-1.5",
        Orientation::Vertical => "h-1.5 w-7",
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

fn panel_style_of(size: f64) -> String {
    format!("flex:{size} 1 0px")
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

#[derive(Clone, Copy)]
pub struct PanelLayout {
    rules: &'static [PanelRule],
    sizes: RwSignal<Vec<f64>>,
    open_sizes: RwSignal<Vec<f64>>,
}

pub fn use_panels(rules: &'static [PanelRule]) -> PanelLayout {
    let sizes = RwSignal::new(first_sizes_of(rules));
    let open_sizes = RwSignal::new(first_sizes_of(rules));
    PanelLayout {
        rules,
        sizes,
        open_sizes,
    }
}

impl PanelLayout {
    pub fn size_of(self, index: usize) -> f64 {
        let size = self.sizes.with(|sizes| sizes.get(index).copied());
        size.unwrap_or_default()
    }

    pub fn is_collapsed(self, index: usize) -> bool {
        self.sizes
            .with(|sizes| is_collapsed_at(self.rules, sizes, index))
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
            let wanted = self.open_sizes.with_untracked(|sizes| sizes[index]);
            growth = wanted - current[index];
        } else {
            self.open_sizes.set(current.clone());
        }
        let delta = signed_delta_of(index, handle, growth);
        self.sizes
            .set(moved_sizes_of(self.rules, &current, handle, delta));
    }

    pub fn fold(self, index: usize) {
        let current = self.current();
        let is_collapsed = is_collapsed_at(self.rules, &current, index);
        if !is_collapsed {
            self.toggle(index);
        }
    }

    fn move_handle(self, from: &[f64], handle: usize, delta: f64) {
        let next = moved_sizes_of(self.rules, from, handle, delta);
        let is_new = self.sizes.with_untracked(|sizes| *sizes != next);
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
        self.sizes.get_untracked()
    }
}

#[derive(Clone, Copy)]
struct GroupContext {
    layout: PanelLayout,
    orientation: Orientation,
    measured: MeasuredElement,
}

#[component]
pub fn ResizableGroup(
    layout: PanelLayout,
    #[prop(optional)] orientation: Orientation,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let measured = use_measured_size();
    let group = GroupContext {
        layout,
        orientation,
        measured,
    };
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[GROUP, group_flow_of(orientation), &caller_classes])
    };
    view! {
        <div data-slot="resizable-group" class=classes node_ref=measured.node()>
            <Provider value=group>{children()}</Provider>
        </div>
    }
}

#[component]
pub fn ResizablePanel(
    index: usize,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let group = expect_context::<GroupContext>();
    let size = move || group.layout.size_of(index);
    let is_gone = move || size() == 0.0;
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[PANEL, &caller_classes])
    };
    view! {
        <div
            data-slot="resizable-panel"
            data-collapsed=move || present_if(group.layout.is_collapsed(index))
            inert=is_gone
            style=move || panel_style_of(size())
            class=classes
        >
            {children()}
        </div>
    }
}

#[component]
pub fn ResizableHandle(
    index: usize,
    #[prop(into)] label: String,
    #[prop(optional)] with_grip: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let group = expect_context::<GroupContext>();
    let layout = group.layout;
    let orientation = group.orientation;
    let start = StoredValue::new(Vec::<f64>::new());
    let on_start = move |_: PanInfo| start.set_value(layout.current());
    let on_drag = move |info: PanInfo| {
        let length = untrack(|| length_of(group.measured, orientation));
        let Some(length) = length else {
            return;
        };
        let share = travelled_of(&info, orientation) / length;
        layout.move_handle(&start.get_value(), index, share * WHOLE);
    };
    let drag = use_drag(DragOptions {
        limits: STILL,
        elastic: DragElastic::Off,
        has_momentum: false,
        on_start: Some(Callback::new(on_start)),
        on_drag: Some(Callback::new(on_drag)),
        ..DragOptions::new(Some(direction_of(orientation)))
    });
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Enter" {
            let near = collapsible_near(layout.rules, index);
            if let Some(near) = near {
                event.prevent_default();
                layout.toggle(near);
            }
            return;
        }
        let Some(delta) = key_delta_of(&key, orientation) else {
            return;
        };
        event.prevent_default();
        layout.nudge(index, delta);
    };
    let size = move || layout.size_of(index).round().to_string();
    let rule = layout.rules[index];
    let lowest = rule.collapsed.unwrap_or(rule.min);
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[HANDLE, handle_shape_of(orientation), &caller_classes])
    };
    let grip = with_grip.then(|| {
        view! { <span aria-hidden="true" class=cn(&[GRIP, grip_shape_of(orientation)])></span> }
    });
    view! {
        <div
            data-slot="resizable-handle"
            role="separator"
            tabindex="0"
            aria-label=label
            aria-orientation=separator_of(orientation)
            aria-valuenow=size
            aria-valuemin=lowest.to_string()
            aria-valuemax=rule.max.to_string()
            data-resizing=move || present_if(drag.is_dragging())
            node_ref=drag.node()
            on:keydown=press_key
            on:dblclick=move |_| layout.reset()
            class=classes
        >
            {grip}
        </div>
    }
}
