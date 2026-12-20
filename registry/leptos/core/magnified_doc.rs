#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::f64::consts::PI;

use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::motion::{Spring, SpringOptions};
use ndekoui_leptos::tabs::{TabsList as TabsListPrimitive, TabsTab as TabsTabPrimitive};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{Orientation, cn, use_prefers_reduced_motion};

use crate::components::core::image_tabs::{ImageTabs, TabLink, use_tab_link};
pub use crate::components::core::image_tabs::{
    ImageTabsFrame as MagnifiedDocStage, ImageTabsImage as MagnifiedDocImage,
    ImageTabsPanel as MagnifiedDocPanel,
};

const DEFAULT_MAGNIFICATION: f64 = 1.6;

const DEFAULT_DISTANCE: f64 = 120.0;

/// Below this presence the magnifier starts under the pointer, where it
/// would otherwise slide from where it last was.
const RESTING_PRESENCE: f64 = 0.05;

const POINTER_SPRING: SpringOptions = following(520.0, 46.0);

const PRESENCE_SPRING: SpringOptions = following(320.0, 36.0);

const TOUCH: &str = "touch";

const DOCK: &str = "surface-raised absolute bottom-3 left-1/2 z-10 flex w-fit -translate-x-1/2 items-end gap-2 rounded-2xl px-2 pt-2 pb-1";

const ITEM: &str = "group/dock-item relative flex flex-col items-center gap-1";

const LABEL: &str = "surface-raised pointer-events-none absolute bottom-full left-1/2 mb-2 -translate-x-1/2 rounded-lg px-2 py-0.5 text-xs font-medium whitespace-nowrap opacity-0 transition-opacity duration-150 group-hover/dock-item:opacity-100 group-has-[:focus-visible]/dock-item:opacity-100";

const TAB: &str = "keycap-3d text-foreground focus-visible:ring-ring focus-visible:ring-offset-background grid size-10 cursor-pointer place-items-center overflow-hidden rounded-xl outline-none focus-visible:ring-2 focus-visible:ring-offset-2 [&_svg]:size-5";

const DOT: &str = "bg-foreground size-1 rounded-full opacity-0 transition-opacity duration-150 group-has-[[data-active]]/dock-item:opacity-100";

/// A spring with the rest thresholds motion's `useSpring` gives it.
const fn following(stiffness: f64, damping: f64) -> SpringOptions {
    let mut options = SpringOptions::physical(stiffness, damping, 1.0);
    options.rest_delta = Some(0.001);
    options.rest_speed = Some(0.01);
    options
}

/// A number that follows its target on a spring. A new target steers it
/// from where it is, at the speed it has. Times are in milliseconds.
///
/// Ported from `motion-dom` 14.9.1 (`value/utils/follow.mjs`), MIT License,
/// Copyright (c) 2024 Motion B.V.
#[derive(Clone, Copy)]
struct Follower {
    options: SpringOptions,
    value: f64,
    target: f64,
    run: Option<Run>,
}

/// The spring that runs, and when it started.
#[derive(Clone, Copy)]
struct Run {
    spring: Spring,
    started_at: f64,
}

impl Follower {
    fn new(options: SpringOptions) -> Self {
        Self {
            options,
            value: 0.0,
            target: 0.0,
            run: None,
        }
    }

    fn jump(&mut self, target: f64) {
        self.value = target;
        self.target = target;
        self.run = None;
    }

    fn aim(&mut self, target: f64, now: f64) {
        if self.target == target {
            return;
        }
        self.tick(now);
        let velocity = self.velocity_at(now);
        let spring = Spring::new(&self.options, self.value, target, velocity);
        self.target = target;
        self.run = Some(Run {
            spring,
            started_at: now,
        });
    }

    fn velocity_at(&self, now: f64) -> f64 {
        let Some(run) = self.run else {
            return 0.0;
        };
        let elapsed = now - run.started_at;
        run.spring.velocity(elapsed)
    }

    fn tick(&mut self, now: f64) {
        let Some(run) = self.run else {
            return;
        };
        let elapsed = now - run.started_at;
        let sample = run.spring.sample(elapsed);
        self.value = sample.value;
        if sample.is_done {
            self.run = None;
        }
    }
}

/// Where the magnifier is, and how much of it is there, from 0 to 1.
#[derive(Clone, Copy)]
struct Magnifier {
    pointer: Follower,
    presence: Follower,
}

impl Magnifier {
    fn new() -> Self {
        Self {
            pointer: Follower::new(POINTER_SPRING),
            presence: Follower::new(PRESENCE_SPRING),
        }
    }

    fn follow(&mut self, pointer_x: f64, now: f64) {
        let is_resting = self.presence.value < RESTING_PRESENCE;
        if is_resting {
            self.pointer.jump(pointer_x);
        } else {
            self.pointer.aim(pointer_x, now);
        }
        self.presence.aim(1.0, now);
    }

    fn leave(&mut self, now: f64) {
        self.presence.aim(0.0, now);
    }

    fn tick(&mut self, now: f64) {
        self.pointer.tick(now);
        self.presence.tick(now);
    }

    fn is_moving(&self) -> bool {
        let has_pointer_run = self.pointer.run.is_some();
        let has_presence_run = self.presence.run.is_some();
        has_pointer_run || has_presence_run
    }
}

/// Where the dock's items stand at rest, in order, from its left edge.
#[derive(Clone, Default, PartialEq)]
struct DockLayout {
    centers: Vec<f64>,
    sizes: Vec<f64>,
}

/// All an item needs to know its place under the magnifier.
#[derive(Clone, PartialEq)]
struct DockMetrics {
    pointer_x: f64,
    presence: f64,
    layout: DockLayout,
    magnification: f64,
    distance: f64,
}

/// How strongly the magnifier holds an item that stands `offset` pixels
/// from the pointer: 1 under it, 0 from `distance` on.
fn weight_of(offset: f64, distance: f64) -> f64 {
    let ratio = offset.abs() / distance;
    if ratio >= 1.0 {
        return 0.0;
    }
    let angle = ratio * PI;
    let wave = angle.cos();
    f64::midpoint(wave, 1.0)
}

/// How many pixels the item gains.
fn growth_of(index: usize, metrics: &DockMetrics) -> f64 {
    let center = metrics.layout.centers.get(index).copied().unwrap_or(0.0);
    let size = metrics.layout.sizes.get(index).copied().unwrap_or(0.0);
    let weight = weight_of(metrics.pointer_x - center, metrics.distance);
    let maximum_growth = (metrics.magnification - 1.0) * size;
    weight * metrics.presence * maximum_growth
}

fn scale_of(index: usize, metrics: &DockMetrics) -> f64 {
    let size = metrics.layout.sizes.get(index).copied().unwrap_or(0.0);
    if size == 0.0 {
        return 1.0;
    }
    let growth = growth_of(index, metrics);
    1.0 + growth / size
}

/// Moves each item as if its neighbours had grown in width, so the row
/// spreads like a dock without animating layout.
fn shift_of(index: usize, metrics: &DockMetrics) -> f64 {
    let count = metrics.layout.centers.len();
    let growths = (0..count).map(|other| growth_of(other, metrics));
    let total: f64 = growths.clone().sum();
    let before: f64 = growths.take(index).sum();
    let own = growth_of(index, metrics);
    before + own / 2.0 - total / 2.0
}

fn moved_style(function: &str, pixels: f64) -> String {
    if pixels == 0.0 {
        return "transform:none".to_string();
    }
    format!("transform:{function}({pixels}px)")
}

fn item_style(index: usize, metrics: &DockMetrics) -> String {
    let shift = shift_of(index, metrics);
    moved_style("translateX", shift)
}

fn label_style(index: usize, metrics: &DockMetrics) -> String {
    let growth = growth_of(index, metrics);
    moved_style("translateY", -growth)
}

/// The tab grows from its foot.
fn tab_style(index: usize, metrics: &DockMetrics) -> String {
    let scale = scale_of(index, metrics);
    if scale == 1.0 {
        return "transform:none;transform-origin:50% 100% 0".to_string();
    }
    format!("transform:scale({scale});transform-origin:50% 100% 0")
}

/// What the dock shares with its items.
#[derive(Clone, Copy)]
struct DockContext {
    metrics: RwSignal<DockMetrics>,
    magnifier: StoredValue<Magnifier>,
    has_frame: StoredValue<bool>,
    /// The items, in order, by the number each took when it came.
    items: RwSignal<Vec<usize>>,
    next_item: StoredValue<usize>,
}

impl DockContext {
    /// Lists an item for as long as its component lives.
    fn list_item(self) -> usize {
        let number = self.next_item.get_value();
        self.next_item.set_value(number + 1);
        self.items.update(|items| items.push(number));
        on_cleanup(move || {
            let _ = self
                .items
                .try_update(|items| items.retain(|item| *item != number));
        });
        number
    }

    fn ask_frame(self) {
        let is_moving = self.magnifier.with_value(Magnifier::is_moving);
        let has_frame = self.has_frame.get_value();
        let needs_frame = is_moving && !has_frame;
        if needs_frame {
            self.has_frame.set_value(true);
            request_animation_frame(move || self.draw());
        }
    }

    /// Draws one frame, and asks for the next while the springs move. It
    /// stops there once the dock has gone.
    fn draw(self) {
        let ticked = self.magnifier.try_update_value(|magnifier| {
            magnifier.tick(now_ms());
            *magnifier
        });
        let Some(magnifier) = ticked else {
            return;
        };
        self.metrics.update(|metrics| {
            metrics.pointer_x = magnifier.pointer.value;
            metrics.presence = magnifier.presence.value;
        });
        self.has_frame.set_value(false);
        self.ask_frame();
    }
}

/// The items' places at rest: neither `offsetLeft` nor `offsetWidth` sees
/// their transforms.
fn measure_layout(list: &HtmlElement) -> DockLayout {
    let mut layout = DockLayout::default();
    let Ok(items) = list.query_selector_all("[data-dock-item]") else {
        return layout;
    };
    for index in 0..items.length() {
        let node = items.item(index);
        let element = node.and_then(|node| node.dyn_into::<HtmlElement>().ok());
        let Some(item) = element else {
            continue;
        };
        let left = f64::from(item.offset_left());
        let width = f64::from(item.offset_width());
        layout.centers.push(left + width / 2.0);
        layout.sizes.push(width);
    }
    layout
}

/// Tabs drawn as a dock over the picture they change.
#[component]
pub fn MagnifiedDoc(
    /// Classes for the box that holds the stage and the dock.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The value chosen first.
    #[prop(into)]
    default_value: String,
    /// The chosen value, when the caller holds it.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Runs with the new value each time the user chooses an item.
    #[prop(into, optional)]
    on_value_change: Option<Callback<String>>,
    /// A `MagnifiedDocStage` and a `MagnifiedDocDock`.
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get().unwrap_or_default();
        Some(cn(&["relative", &caller_class]))
    });
    let choose = move |next: String| {
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next);
        }
    };
    view! {
        <ImageTabs
            orientation=Orientation::Horizontal
            class=classes
            default_value=default_value
            value=value
            on_value_change=choose
        >
            {children()}
        </ImageTabs>
    }
}

/// The dock. Its items grow under the pointer and push their neighbours
/// aside, on springs. They keep their size under reduced motion and touch.
#[component]
pub fn MagnifiedDocDock(
    /// Classes for the dock.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// How many times its size the item under the pointer takes.
    #[prop(default = DEFAULT_MAGNIFICATION)]
    magnification: f64,
    /// How far the pointer reaches, in pixels.
    #[prop(default = DEFAULT_DISTANCE)]
    distance: f64,
    /// The name of the dock for screen readers.
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
    /// The `MagnifiedDocItem`s.
    children: Children,
) -> impl IntoView {
    let reduces_motion = use_prefers_reduced_motion();
    let dock = DockContext {
        metrics: RwSignal::new(DockMetrics {
            pointer_x: 0.0,
            presence: 0.0,
            layout: DockLayout::default(),
            magnification,
            distance,
        }),
        magnifier: StoredValue::new(Magnifier::new()),
        has_frame: StoredValue::new(false),
        items: RwSignal::new(Vec::new()),
        next_item: StoredValue::new(0),
    };
    let follow = move |event: ev::PointerEvent| {
        let is_touch = event.pointer_type() == TOUCH;
        let is_ignored = reduces_motion.get_untracked() || is_touch;
        if is_ignored {
            return;
        }
        let target = event.current_target();
        let element = target.and_then(|target| target.dyn_into::<HtmlElement>().ok());
        let Some(list) = element else {
            return;
        };
        let layout = measure_layout(&list);
        dock.metrics.update(|metrics| metrics.layout = layout);
        let list_left = list.get_bounding_client_rect().left();
        let pointer_x = f64::from(event.client_x()) - list_left;
        dock.magnifier
            .update_value(|magnifier| magnifier.follow(pointer_x, now_ms()));
        dock.ask_frame();
    };
    let leave = move |_: ev::PointerEvent| {
        dock.magnifier
            .update_value(|magnifier| magnifier.leave(now_ms()));
        dock.ask_frame();
    };
    let classes = Signal::derive(move || {
        let caller_class = class.get().unwrap_or_default();
        Some(cn(&[DOCK, &caller_class]))
    });
    view! {
        <TabsListPrimitive
            activate_on_focus=true
            attr:aria-label=move || aria_label.get()
            on:pointermove=follow
            on:pointerleave=leave
            class=classes
        >
            <Provider value=dock>{children()}</Provider>
        </TabsListPrimitive>
    }
}

/// An item of the dock, which shows the picture of the same `value`.
#[component]
pub fn MagnifiedDocItem(
    /// The value the item chooses.
    #[prop(into)]
    value: String,
    /// The name of the item, shown above it under the pointer or the focus.
    #[prop(into)]
    label: String,
    /// Classes for the item's button.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The icon or the picture of the item.
    children: Children,
) -> impl IntoView {
    let dock = expect_context::<DockContext>();
    let number = dock.list_item();
    let TabLink { id, controls } = use_tab_link(&value);
    let index = Memo::new(move |_| {
        let position = dock
            .items
            .with(|items| items.iter().position(|item| *item == number));
        position.unwrap_or(0)
    });
    let styled = move |style_of: fn(usize, &DockMetrics) -> String| {
        move || dock.metrics.with(|metrics| style_of(index.get(), metrics))
    };
    let classes = Signal::derive(move || {
        let caller_class = class.get().unwrap_or_default();
        Some(cn(&[TAB, &caller_class]))
    });
    view! {
        <div data-dock-item="" style=styled(item_style) class=ITEM>
            <span aria-hidden="true" style=styled(label_style) class=LABEL>
                {label.clone()}
            </span>
            <TabsTabPrimitive
                value=value
                id=id
                attr:aria-label=label
                attr:aria-controls=move || controls.get()
                attr:style=styled(tab_style)
                class=classes
            >
                {children()}
            </TabsTabPrimitive>
            <span aria-hidden="true" class=DOT></span>
        </div>
    }
}
