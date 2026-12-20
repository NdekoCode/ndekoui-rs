#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::f64::consts::PI;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Spring, SpringOptions};
use ndekoui_dioxus::tabs::{TabsList as TabsListPrimitive, TabsTab as TabsTabPrimitive};
use ndekoui_dioxus::time::{Frames, now_ms};
use ndekoui_dioxus::{Orientation, cn, use_prefers_reduced_motion};

use crate::components::motion_magnified_doc::image_tabs::{ImageTabs, TabLink, use_tab_link};
pub use crate::components::motion_magnified_doc::image_tabs::{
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

/// Sends where a mouse or a pen is over the dock, from its left edge, with
/// the items' places at rest: neither `offsetLeft` nor `offsetWidth` sees
/// their transforms. It sends `null` when the pointer leaves, and stops
/// once it receives anything.
const FOLLOW_POINTER: &str = r#"
const mark = await dioxus.recv();
await new Promise(requestAnimationFrame);
const list = document.querySelector(`[data-ndekoui-magnified="${mark}"]`);
if (!list) return;
const listeners = new AbortController();
const options = { signal: listeners.signal };
list.addEventListener("pointermove", (event) => {
  if (event.pointerType === "touch") return;
  const items = [...list.querySelectorAll("[data-dock-item]")];
  const centers = items.map((item) => item.offsetLeft + item.offsetWidth / 2);
  const sizes = items.map((item) => item.offsetWidth);
  const pointerX = event.clientX - list.getBoundingClientRect().left;
  dioxus.send([pointerX, centers, sizes]);
}, options);
list.addEventListener("pointerleave", () => dioxus.send(null), options);
await dioxus.recv();
listeners.abort();
"#;

/// The number of the next dock of the app.
static NEXT_DOCK: AtomicU64 = AtomicU64::new(0);

fn next_dock_number() -> u64 {
    NEXT_DOCK.fetch_add(1, Ordering::Relaxed)
}

/// The pointer over the dock, then the centers and the sizes of the items.
type PointerReading = (f64, Vec<f64>, Vec<f64>);

/// What the dock shares with its items.
#[derive(Clone, Copy)]
struct DockContext {
    metrics: Signal<DockMetrics>,
    magnifier: CopyValue<Magnifier>,
    is_playing: CopyValue<bool>,
    script: CopyValue<Option<Eval>>,
    /// The items, in order, by the number each took when it came.
    items: Signal<Vec<usize>>,
    next_item: CopyValue<usize>,
}

impl DockContext {
    fn list_item(self) -> usize {
        let mut next_item = self.next_item;
        let mut items = self.items;
        let number = *next_item.peek();
        next_item.set(number + 1);
        items.write().push(number);
        number
    }

    /// Follows the pointer for as long as the dock is on the page.
    async fn listen(self, number: u64, reduces_motion: ReadSignal<bool>) {
        let mut script = document::eval(FOLLOW_POINTER);
        let _ = script.send(number.to_string());
        let mut kept_script = self.script;
        kept_script.set(Some(script));
        let mut magnifier = self.magnifier;
        while let Ok(reading) = script.recv::<Option<PointerReading>>().await {
            let Some((pointer_x, centers, sizes)) = reading else {
                magnifier.write().leave(now_ms());
                self.play_once();
                continue;
            };
            if *reduces_motion.peek() {
                continue;
            }
            let layout = DockLayout { centers, sizes };
            let is_new_layout = self.metrics.peek().layout != layout;
            if is_new_layout {
                let mut metrics = self.metrics;
                metrics.write().layout = layout;
            }
            magnifier.write().follow(pointer_x, now_ms());
            self.play_once();
        }
    }

    fn play_once(self) {
        let is_moving = self.magnifier.peek().is_moving();
        let is_playing = *self.is_playing.peek();
        let needs_frames = is_moving && !is_playing;
        if needs_frames {
            let mut playing = self.is_playing;
            playing.set(true);
            spawn(self.play());
        }
    }

    /// Draws at each frame until the springs rest. The task goes with the
    /// dock.
    async fn play(self) {
        let mut frames = Frames::start();
        let mut magnifier = self.magnifier;
        let mut metrics = self.metrics;
        while frames.next().await.is_some() {
            magnifier.write().tick(now_ms());
            let current = *magnifier.peek();
            metrics.with_mut(|metrics| {
                metrics.pointer_x = current.pointer.value;
                metrics.presence = current.presence.value;
            });
            if !current.is_moving() {
                break;
            }
        }
        let mut playing = self.is_playing;
        playing.set(false);
    }
}

/// Tabs drawn as a dock over the picture they change.
#[component]
pub fn MagnifiedDoc(
    /// Classes for the box that holds the stage and the dock.
    #[props(into)]
    class: Option<String>,
    /// The value chosen first.
    #[props(into)]
    default_value: String,
    /// The chosen value, when the caller holds it.
    #[props(into)]
    value: Option<String>,
    /// Runs with the new value each time the user chooses an item.
    on_value_change: Option<EventHandler<String>>,
    /// A `MagnifiedDocStage` and a `MagnifiedDocDock`.
    children: Element,
) -> Element {
    let caller_class = class.unwrap_or_default();
    let classes = cn(&["relative", &caller_class]);
    rsx! {
        ImageTabs {
            orientation: Orientation::Horizontal,
            class: classes,
            default_value,
            value,
            on_value_change,
            {children}
        }
    }
}

/// The dock. Its items grow under the pointer and push their neighbours
/// aside, on springs. They keep their size under reduced motion and touch.
#[component]
pub fn MagnifiedDocDock(
    /// Classes for the dock.
    #[props(into)]
    class: Option<String>,
    /// How many times its size the item under the pointer takes.
    #[props(default = DEFAULT_MAGNIFICATION)]
    magnification: f64,
    /// How far the pointer reaches, in pixels.
    #[props(default = DEFAULT_DISTANCE)]
    distance: f64,
    /// The name of the dock for screen readers.
    #[props(into)]
    aria_label: Option<String>,
    /// The `MagnifiedDocItem`s.
    children: Element,
) -> Element {
    let reduces_motion = use_prefers_reduced_motion();
    let number = use_hook(next_dock_number);
    let mut is_mounted = use_signal(|| false);
    let dock = use_context_provider(|| DockContext {
        metrics: Signal::new(DockMetrics {
            pointer_x: 0.0,
            presence: 0.0,
            layout: DockLayout::default(),
            magnification,
            distance,
        }),
        magnifier: CopyValue::new(Magnifier::new()),
        is_playing: CopyValue::new(false),
        script: CopyValue::new(None),
        items: Signal::new(Vec::new()),
        next_item: CopyValue::new(0),
    });
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        is_mounted.set(true);
        spawn(dock.listen(number, reduces_motion));
    });
    use_drop(move || {
        if let Some(script) = *dock.script.peek() {
            let _ = script.send(false);
        }
    });
    let sizing = (&magnification, &distance);
    use_effect(use_reactive(sizing, move |(magnification, distance)| {
        let mut metrics = dock.metrics;
        metrics.with_mut(|metrics| {
            metrics.magnification = magnification;
            metrics.distance = distance;
        });
    }));
    let mark = is_mounted().then(|| number.to_string());
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[DOCK, &caller_class]);
    rsx! {
        TabsListPrimitive {
            activate_on_focus: true,
            aria_label,
            "data-ndekoui-magnified": mark,
            class: classes,
            {children}
        }
    }
}

/// An item of the dock, which shows the picture of the same `value`.
#[component]
pub fn MagnifiedDocItem(
    /// The value the item chooses.
    #[props(into)]
    value: String,
    /// The name of the item, shown above it under the pointer or the focus.
    #[props(into)]
    label: String,
    /// Classes for the item's button.
    #[props(into)]
    class: Option<String>,
    /// The icon or the picture of the item.
    children: Element,
) -> Element {
    let dock = use_context::<DockContext>();
    let number = use_hook(|| dock.list_item());
    use_drop(move || {
        let mut items = dock.items;
        items.write().retain(|item| *item != number);
    });
    let TabLink { id, controls } = use_tab_link(&value);
    // Read, not followed: the pointer's next move draws the items again.
    let items = dock.items.peek();
    let position = items.iter().position(|item| *item == number);
    drop(items);
    let index = position.unwrap_or(0);
    let metrics = dock.metrics.read();
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[TAB, &caller_class]);
    rsx! {
        div {
            "data-dock-item": "",
            style: item_style(index, &metrics),
            class: ITEM,
            span {
                "aria-hidden": "true",
                style: label_style(index, &metrics),
                class: LABEL,
                {label.clone()}
            }
            TabsTabPrimitive {
                value,
                id,
                aria_label: label,
                aria_controls: controls,
                style: tab_style(index, &metrics),
                class: classes,
                {children}
            }
            span { "aria-hidden": "true", class: DOT }
        }
    }
}

/// A file of this component alone.
pub mod image_tabs;
