use leptos::context::Provider;
use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{
    Element, EventTarget, HtmlElement, IntersectionObserver, IntersectionObserverEntry,
    IntersectionObserverInit, Node, ScrollBehavior, ScrollToOptions,
};
use ndekoui_leptos::icons::{
    ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon, ChevronUpIcon, PauseIcon, PlayIcon,
};
use ndekoui_leptos::motion::{
    BothNodes, BoxSides, CubicBezier, DragDirection, DragLimits, DragOptions, PanInfo,
    PresenceMotion, PresenceRow, SpringOptions, Target, Transition, TravelGroup, use_drag,
    use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::visibility::use_document_visible;
use ndekoui_leptos::{Orientation, cn, use_prefers_reduced_motion};

/// How long each slide stays when `autoplay_delay` is not given, in
/// milliseconds.
const DEFAULT_AUTOPLAY_DELAY: f64 = 5000.0;

const ROOT_CLASS: &str = "group/hover relative";

const EDITABLE_FIELDS: &str = "input, textarea, select";

const FOCUS_VISIBLE: &str = ":focus-visible";

const TRAVEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

/// The parts of the carousel's travel group: the dot and the ring of the
/// thumbnails travel apart.
const INDICATOR_PART: &str = "indicator";

const THUMBNAIL_PART: &str = "thumbnail";

/// The state of a carousel, for its parts and for parts of your own.
#[derive(Clone, Copy)]
pub struct CarouselContext {
    index: RwSignal<usize>,
    items_count: RwSignal<usize>,
    last_index: Memo<usize>,
    on_index_change: Option<Callback<usize>>,
    disable_drag: Signal<bool>,
    orientation: Signal<Orientation>,
    is_loop: Signal<bool>,
    slides_per_view: Signal<Option<f64>>,
    autoplay: Memo<bool>,
    is_autoplay_paused: RwSignal<bool>,
    autoplay_progress: RwSignal<f64>,
    /// Counts the runs of the autoplay clock, so a run that was stopped
    /// asks for no more frames.
    clock_run: StoredValue<u64>,
    is_hovered: RwSignal<bool>,
    is_keyboard_focused: RwSignal<bool>,
    is_dragging: RwSignal<bool>,
    travel: TravelGroup,
}

impl CarouselContext {
    /// The position the carousel shows.
    pub fn index(&self) -> usize {
        self.index.get()
    }

    /// Goes to another position.
    pub fn set_index(&self, index: usize) {
        self.index.set(index);
        if let Some(on_index_change) = self.on_index_change {
            on_index_change.run(index);
        }
    }

    /// How many slides the carousel has: 0 until the page has them.
    pub fn items_count(&self) -> usize {
        self.items_count.get()
    }

    /// The last position the carousel reaches, lower than the count of its
    /// slides with `slides_per_view`.
    pub fn last_index(&self) -> usize {
        self.last_index.get()
    }

    /// Whether `next` moves.
    pub fn can_go_next(&self) -> bool {
        let has_next = self.index.get() < self.last_index.get();
        self.is_loop.get() || has_next
    }

    /// Whether `previous` moves.
    pub fn can_go_previous(&self) -> bool {
        let has_previous = self.index.get() > 0;
        self.is_loop.get() || has_previous
    }

    /// Goes to the next slide, wrapping with `loop`.
    pub fn next(&self) {
        let index = self.index.get_untracked();
        let has_next = index < self.last_index.get_untracked();
        if has_next {
            self.set_index(index + 1);
            return;
        }
        if self.is_loop.get_untracked() {
            self.set_index(0);
        }
    }

    /// Goes to the previous slide, wrapping with `loop`.
    pub fn previous(&self) {
        let index = self.index.get_untracked();
        let has_previous = index > 0;
        if has_previous {
            self.set_index(index - 1);
            return;
        }
        if self.is_loop.get_untracked() {
            let last_index = self.last_index.get_untracked();
            self.set_index(last_index);
        }
    }

    /// The time spent on the current slide, from 0 to 1.
    pub fn autoplay_progress(&self) -> f64 {
        self.autoplay_progress.get()
    }

    /// What autoplay does once a slide's time is up: the first slide
    /// follows the last, with or without `loop`.
    fn advance(&self) {
        let index = self.index.get_untracked();
        let has_next = index < self.last_index.get_untracked();
        if has_next {
            self.set_index(index + 1);
            return;
        }
        self.set_index(0);
    }

    fn is_vertical(&self) -> bool {
        self.orientation.get() == Orientation::Vertical
    }
}

/// The state of the carousel around a part: where it is, `next`,
/// `previous` and `set_index`.
pub fn use_carousel() -> CarouselContext {
    expect_context::<CarouselContext>()
}

fn last_index_of(items_count: usize, slides_per_view: Option<f64>) -> usize {
    let Some(slides_per_view) = slides_per_view else {
        return items_count.saturating_sub(1);
    };
    let hidden_items = items_count as f64 - slides_per_view;
    let steps = hidden_items.ceil();
    let reached = steps.max(0.0);
    reached as usize
}

/// The clock of one slide under autoplay: it fills the progress from where
/// it was held, then moves on.
#[derive(Clone, Copy)]
struct SlideClock {
    carousel: CarouselContext,
    run: u64,
    started_at: f64,
    /// The progress it starts from.
    held_at: f64,
    delay: f64,
}

impl SlideClock {
    fn start(carousel: CarouselContext, delay: f64) {
        let run = carousel.clock_run.get_value();
        let held_at = carousel.autoplay_progress.get_untracked();
        let clock = Self {
            carousel,
            run,
            started_at: now_ms(),
            held_at,
            delay: delay.max(1.0),
        };
        request_animation_frame(move || clock.frame());
    }

    fn frame(self) {
        let current_run = self.carousel.clock_run.try_get_value();
        let is_current = current_run == Some(self.run);
        if !is_current {
            return;
        }
        let elapsed = now_ms() - self.started_at;
        let share = elapsed / self.delay;
        let reached = self.held_at + share;
        let progress = reached.min(1.0);
        self.carousel.autoplay_progress.set(progress);
        let is_over = progress >= 1.0;
        if is_over {
            self.carousel.advance();
            return;
        }
        request_animation_frame(move || self.frame());
    }
}

/// Moves to the next slide each time `delay` milliseconds have passed while
/// `should_advance`, keeping the time already spent when it is held.
fn use_slide_clock(carousel: CarouselContext, should_advance: Memo<bool>, delay: Signal<f64>) {
    Effect::new(move |previous: Option<usize>| {
        let index = carousel.index.get();
        // A slide more or fewer starts the clock again.
        carousel.last_index.track();
        let delay = delay.get();
        let has_moved = previous != Some(index);
        if has_moved {
            carousel.autoplay_progress.set(0.0);
        }
        if !should_advance.get() {
            return index;
        }
        SlideClock::start(carousel, delay);
        on_cleanup(move || {
            let _ = carousel.clock_run.try_update_value(|run| *run += 1);
        });
        index
    });
}

fn is_editable_target(target: Option<EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let Some(element) = target.dyn_ref::<HtmlElement>() else {
        return false;
    };
    let matched = element.matches(EDITABLE_FIELDS);
    let is_field = matched.unwrap_or(false);
    is_field || element.is_content_editable()
}

/// How an arrow key moves the carousel.
#[derive(Clone, Copy)]
enum KeyStep {
    Next,
    Previous,
}

fn step_of_key(key: &str, orientation: Orientation) -> Option<KeyStep> {
    match (orientation, key) {
        (Orientation::Vertical, "ArrowUp") => Some(KeyStep::Previous),
        (Orientation::Vertical, "ArrowDown") => Some(KeyStep::Next),
        (Orientation::Horizontal, "ArrowLeft") => Some(KeyStep::Previous),
        (Orientation::Horizontal, "ArrowRight") => Some(KeyStep::Next),
        _ => None,
    }
}

fn is_mouse(event: &ev::PointerEvent) -> bool {
    event.pointer_type() == "mouse"
}

fn is_keyboard_focus(event: &ev::FocusEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Some(element) = target.dyn_ref::<Element>() else {
        return false;
    };
    let matched = element.matches(FOCUS_VISIBLE);
    matched.unwrap_or(false)
}

fn does_focus_stay_inside(event: &ev::FocusEvent, root: NodeRef<Div>) -> bool {
    let Some(next) = event.related_target() else {
        return false;
    };
    let Some(root) = root.get_untracked() else {
        return false;
    };
    let next = next.dyn_ref::<Node>();
    root.contains(next)
}

/// A row of slides that moves one position at a time: with the pointer,
/// the arrow keys, its navigation, its indicators or on its own. Autoplay
/// holds under the pointer, while a keyboard user is inside, while a slide
/// is dragged and in a hidden tab. Under reduced motion the slides change
/// at once and autoplay is off.
#[component]
pub fn Carousel(
    /// The content elements of the carousel.
    children: Children,
    /// Classes of the carousel's container.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The position the carousel starts at.
    #[prop(optional)]
    initial_index: usize,
    /// The position the carousel shows, when the caller holds it.
    #[prop(into, optional)]
    index: MaybeProp<usize>,
    /// Called with each new position.
    #[prop(into, optional)]
    on_index_change: Option<Callback<usize>>,
    /// Whether dragging is disabled.
    #[prop(into, optional)]
    disable_drag: Signal<bool>,
    /// The axis of the slides, the arrows, the arrow keys and the drag.
    #[prop(into, optional)]
    orientation: Signal<Orientation>,
    /// Whether the last slide leads back to the first, and the first to the
    /// last.
    #[prop(into, optional)]
    r#loop: Signal<bool>,
    /// How many slides fit in the view: it sets their width and stops at
    /// the last full view.
    #[prop(into, optional)]
    slides_per_view: MaybeProp<f64>,
    /// Whether the slides advance on their own. Off under reduced motion.
    #[prop(into, optional)]
    autoplay: Signal<bool>,
    /// The time on each slide, in milliseconds.
    #[prop(into, default = Signal::stored(DEFAULT_AUTOPLAY_DELAY))]
    autoplay_delay: Signal<f64>,
    /// The name of the carousel region.
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
) -> impl IntoView {
    let root = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_page_visible = use_document_visible();
    let held_index = index.get_untracked();
    let first_index = held_index.unwrap_or(initial_index);
    let slides_per_view = Signal::derive(move || slides_per_view.get());
    let items_count = RwSignal::new(0_usize);
    let last_index = Memo::new(move |_| {
        let count = items_count.get();
        last_index_of(count, slides_per_view.get())
    });
    let is_autoplay_available = Memo::new(move |_| {
        let is_motion_allowed = !should_reduce_motion.get();
        autoplay.get() && is_motion_allowed
    });
    let carousel = CarouselContext {
        index: RwSignal::new(first_index),
        items_count,
        last_index,
        on_index_change,
        disable_drag,
        orientation,
        is_loop: r#loop,
        slides_per_view,
        autoplay: is_autoplay_available,
        is_autoplay_paused: RwSignal::new(false),
        autoplay_progress: RwSignal::new(0.0),
        clock_run: StoredValue::new(0),
        is_hovered: RwSignal::new(false),
        is_keyboard_focused: RwSignal::new(false),
        is_dragging: RwSignal::new(false),
        travel: use_travel_group(),
    };
    // Follows the position the caller holds, each time it changes.
    Effect::new(move |previous: Option<Option<usize>>| {
        let held = index.get();
        let is_first_run = previous.is_none();
        let has_changed = previous != Some(held);
        if is_first_run || !has_changed {
            return held;
        }
        if let Some(held) = held {
            carousel.index.set(held);
        }
        held
    });
    let should_advance = Memo::new(move |_| {
        let has_several_positions = last_index.get() > 0;
        let is_on = is_autoplay_available.get() && has_several_positions;
        let is_user_playing = !carousel.is_autoplay_paused.get();
        let is_attended = carousel.is_hovered.get() || carousel.is_keyboard_focused.get();
        let is_disturbed = is_attended || carousel.is_dragging.get();
        let is_running = is_on && is_user_playing && !is_disturbed;
        is_running && is_page_visible.get()
    });
    use_slide_clock(carousel, should_advance, autoplay_delay);

    let handle_pointer_enter = move |event: ev::PointerEvent| {
        if is_mouse(&event) {
            carousel.is_hovered.set(true);
        }
    };
    let handle_focus = move |event: ev::FocusEvent| {
        if is_keyboard_focus(&event) {
            carousel.is_keyboard_focused.set(true);
        }
    };
    let handle_blur = move |event: ev::FocusEvent| {
        let stays_inside = does_focus_stay_inside(&event, root);
        if !stays_inside {
            carousel.is_keyboard_focused.set(false);
        }
    };
    let handle_key_down = move |event: ev::KeyboardEvent| {
        if is_editable_target(event.target()) {
            return;
        }
        let key = event.key();
        let step = step_of_key(&key, orientation.get_untracked());
        let Some(step) = step else {
            return;
        };
        event.prevent_default();
        match step {
            KeyStep::Next => carousel.next(),
            KeyStep::Previous => carousel.previous(),
        }
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };

    view! {
        <Provider value=carousel>
            <div
                node_ref=root
                role="region"
                aria-roledescription="carousel"
                aria-label=move || aria_label.get()
                on:pointerenter=handle_pointer_enter
                on:pointerleave=move |_| carousel.is_hovered.set(false)
                on:focusin=handle_focus
                on:focusout=handle_blur
                on:keydown=handle_key_down
                class=root_class
            >
                <div class="overflow-hidden">{children()}</div>
            </div>
        </Provider>
    }
}

const NAVIGATION_BUTTON: &str = "bg-card hairline-ring ring-border pointer-events-auto h-fit w-fit rounded-full p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[opacity,scale] duration-150 ease-(--ease-out-strong) active:scale-[0.97]";

const NAVIGATION_ICON: &str = "stroke-foreground";

const NAVIGATION_ICON_SIZE: f64 = 16.0;

fn navigation_layout_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => {
            "pointer-events-none absolute top-1/2 left-[-12.5%] flex w-[125%] -translate-y-1/2 justify-between px-2"
        }
        Orientation::Vertical => {
            "pointer-events-none absolute inset-y-2 left-1/2 flex -translate-x-1/2 flex-col items-center justify-between"
        }
    }
}

fn navigation_visibility_of(always_show: bool) -> &'static str {
    if always_show {
        return "opacity-100 disabled:opacity-40";
    }
    "opacity-0 group-hover/hover:opacity-100 group-hover/hover:disabled:opacity-40"
}

fn indicator_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground";
    }
    "bg-foreground/20"
}

fn previous_icon_of(is_vertical: bool) -> AnyView {
    if is_vertical {
        return view! { <ChevronUpIcon class=NAVIGATION_ICON size=NAVIGATION_ICON_SIZE /> }
            .into_any();
    }
    view! { <ChevronLeftIcon class=NAVIGATION_ICON size=NAVIGATION_ICON_SIZE /> }.into_any()
}

fn next_icon_of(is_vertical: bool) -> AnyView {
    if is_vertical {
        return view! { <ChevronDownIcon class=NAVIGATION_ICON size=NAVIGATION_ICON_SIZE /> }
            .into_any();
    }
    view! { <ChevronRightIcon class=NAVIGATION_ICON size=NAVIGATION_ICON_SIZE /> }.into_any()
}

/// The previous and next buttons, shown while the pointer is over the
/// carousel.
#[component]
pub fn CarouselNavigation(
    /// Classes of the navigation container.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Classes of the navigation buttons.
    #[prop(into, optional)]
    class_button: MaybeProp<String>,
    /// Whether the navigation buttons are always visible.
    #[prop(into, optional)]
    always_show: Signal<bool>,
) -> impl IntoView {
    let carousel = use_carousel();
    let container_class = move || {
        let layout = navigation_layout_of(carousel.orientation.get());
        let caller_class = class.get().unwrap_or_default();
        cn(&[layout, &caller_class])
    };
    let button_class = move || {
        let visibility = navigation_visibility_of(always_show.get());
        let caller_class = class_button.get().unwrap_or_default();
        cn(&[NAVIGATION_BUTTON, visibility, &caller_class])
    };

    view! {
        <div class=container_class>
            <button
                type="button"
                aria-label="Previous slide"
                class=button_class
                disabled=move || !carousel.can_go_previous()
                on:click=move |_| carousel.previous()
            >
                {move || previous_icon_of(carousel.is_vertical())}
            </button>
            <button
                type="button"
                class=button_class
                aria-label="Next slide"
                disabled=move || !carousel.can_go_next()
                on:click=move |_| carousel.next()
            >
                {move || next_icon_of(carousel.is_vertical())}
            </button>
        </div>
    }
}

/// How the dots show the active position.
#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselIndicatorVariant {
    /// The active dot takes the strong tone.
    #[default]
    Dots,
    /// One dot slides to the active position.
    Travel,
}

const INDICATOR_BUTTON: &str = "relative h-2 w-2 rounded-full transition-opacity duration-300";

fn positions_of(items_count: usize, last_index: usize) -> usize {
    if items_count == 0 {
        return 0;
    }
    last_index + 1
}

fn indicator_layout_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => "absolute bottom-0 z-10 flex w-full items-center justify-center",
        Orientation::Vertical => "absolute inset-y-0 right-0 z-10 flex items-center justify-center",
    }
}

fn indicator_row_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => "flex space-x-2",
        Orientation::Vertical => "flex flex-col space-y-2",
    }
}

/// One dot per position, each a button that goes there.
#[component]
pub fn CarouselIndicator(
    /// Classes of the indicator container.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Classes of the indicator buttons.
    #[prop(into, optional)]
    class_button: MaybeProp<String>,
    /// With `Travel`, one dot slides to the active position.
    #[prop(into, optional)]
    variant: Signal<CarouselIndicatorVariant>,
) -> impl IntoView {
    let carousel = use_carousel();
    let positions = Memo::new(move |_| {
        let count = carousel.items_count();
        positions_of(count, carousel.last_index())
    });
    let container_class = move || {
        let layout = indicator_layout_of(carousel.orientation.get());
        let caller_class = class.get().unwrap_or_default();
        cn(&[layout, &caller_class])
    };

    view! {
        <div class=container_class>
            <div class=move || indicator_row_of(carousel.orientation.get())>
                <For each=move || 0..positions.get() key=|position| *position let:position>
                    <IndicatorButton position=position class=class_button variant=variant />
                </For>
            </div>
        </div>
    }
}

#[component]
fn IndicatorButton(
    position: usize,
    class: MaybeProp<String>,
    variant: Signal<CarouselIndicatorVariant>,
) -> impl IntoView {
    let carousel = use_carousel();
    let is_active = Memo::new(move |_| carousel.index() == position);
    let is_travel = move || variant.get() == CarouselIndicatorVariant::Travel;
    let shows_travelling_dot = Memo::new(move |_| is_travel() && is_active.get());
    let button_class = move || {
        // The travelling dot carries the strong tone on its own.
        let is_strong = is_active.get() && !is_travel();
        let tone = indicator_tone_of(is_strong);
        let caller_class = class.get().unwrap_or_default();
        cn(&[INDICATOR_BUTTON, tone, &caller_class])
    };
    let number = position + 1;

    view! {
        <button
            type="button"
            aria-label=format!("Go to slide {number}")
            aria-current=move || is_active.get().to_string()
            on:click=move |_| carousel.set_index(position)
            class=button_class
        >
            {move || shows_travelling_dot.get().then(|| view! { <TravellingDot /> })}
        </button>
    }
}

#[component]
fn TravellingDot() -> impl IntoView {
    let carousel = use_carousel();
    let group = carousel.travel.part(INDICATOR_PART);
    let dot = use_travel(group, TRAVEL_TRANSITION);

    view! { <span node_ref=dot.node() class="bg-foreground absolute inset-0 rounded-full"></span> }
}

/// What the bar of a carousel shows.
#[allow(dead_code, reason = "an app uses only some of the types")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselProgressType {
    /// The position among the slides.
    #[default]
    Position,
    /// The time spent on this slide.
    Autoplay,
}

const PROGRESS_TRACK: &str = "bg-foreground/10 relative h-1 w-full overflow-hidden rounded-full";

const PROGRESS_BAR: &str = "bg-foreground absolute inset-0 rounded-full";

const PROGRESS_BAR_MOTION: &str = "transition-transform duration-300 ease-(--ease-out-strong)";

fn position_shift_of(index: usize, last_index: usize) -> f64 {
    let positions = last_index + 1;
    let shown = index + 1;
    let reached = shown as f64 / positions as f64;
    let missing = reached - 1.0;
    missing * 100.0
}

/// The bar's transform for the time spent, as motion writes it: `none` once
/// it is full.
fn progress_transform_of(progress: f64) -> String {
    let is_full = progress == 1.0;
    if is_full {
        return "none".to_string();
    }
    let missing = progress - 1.0;
    let shift = missing * 100.0;
    format!("translateX({shift}%)")
}

/// A bar of the position among the slides, or of the time spent on this
/// one. The `Autoplay` bar shows only with `autoplay`.
#[component]
pub fn CarouselProgress(
    /// Classes of the track.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Classes of the bar.
    #[prop(into, optional)]
    class_bar: MaybeProp<String>,
    /// The position among the slides, or the time left on this slide.
    #[prop(optional)]
    r#type: CarouselProgressType,
) -> impl IntoView {
    let carousel = use_carousel();
    let is_autoplay_type = r#type == CarouselProgressType::Autoplay;
    if is_autoplay_type {
        let bar = move || {
            let is_available = carousel.autoplay.get();
            is_available.then(|| view! { <AutoplayProgress class=class class_bar=class_bar /> })
        };
        return bar.into_any();
    }
    view! { <PositionProgress class=class class_bar=class_bar /> }.into_any()
}

#[component]
fn AutoplayProgress(class: MaybeProp<String>, class_bar: MaybeProp<String>) -> impl IntoView {
    let carousel = use_carousel();
    let track_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[PROGRESS_TRACK, &caller_class])
    };
    let bar_class = move || {
        let caller_class = class_bar.get().unwrap_or_default();
        cn(&[PROGRESS_BAR, &caller_class])
    };

    view! {
        <div aria-hidden="true" class=track_class>
            <div
                style:transform=move || progress_transform_of(carousel.autoplay_progress())
                class=bar_class
            ></div>
        </div>
    }
}

#[component]
fn PositionProgress(class: MaybeProp<String>, class_bar: MaybeProp<String>) -> impl IntoView {
    let carousel = use_carousel();
    let track_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[PROGRESS_TRACK, &caller_class])
    };
    let bar_class = move || {
        let caller_class = class_bar.get().unwrap_or_default();
        cn(&[PROGRESS_BAR, PROGRESS_BAR_MOTION, &caller_class])
    };
    let bar_transform = move || {
        let shift = position_shift_of(carousel.index(), carousel.last_index());
        format!("translateX({shift}%)")
    };

    view! {
        <div
            role="progressbar"
            aria-label="Slide position"
            aria-valuemin="1"
            aria-valuemax=move || carousel.last_index() + 1
            aria-valuenow=move || carousel.index() + 1
            class=track_class
        >
            <div style:transform=bar_transform class=bar_class></div>
        </div>
    }
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const SWAP_MOTION: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const AUTOPLAY_TOGGLE: &str = "bg-card hairline-ring ring-border text-foreground focus-visible:ring-ring focus-visible:ring-offset-background grid size-8 place-items-center rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-transform duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-2 focus-visible:ring-offset-2 active:scale-[0.97]";

fn autoplay_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Play slideshow";
    }
    "Pause slideshow"
}

fn autoplay_icon_of(is_paused: bool) -> AnyView {
    if is_paused {
        return view! { <PlayIcon class="size-4" /> }.into_any();
    }
    view! { <PauseIcon class="size-4" /> }.into_any()
}

/// A button that pauses the slideshow for good, or plays it again. It shows
/// only with `autoplay`.
#[component]
pub fn CarouselAutoplayToggle(
    /// Classes of the button.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let carousel = use_carousel();
    move || {
        let is_available = carousel.autoplay.get();
        is_available.then(|| view! { <AutoplayButton class=class /> })
    }
}

#[component]
fn AutoplayButton(class: MaybeProp<String>) -> impl IntoView {
    let carousel = use_carousel();
    let is_paused = carousel.is_autoplay_paused;
    let swap = use_swap(is_paused, |is_paused: &bool| *is_paused);
    let button_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[AUTOPLAY_TOGGLE, &caller_class])
    };

    view! {
        <button
            type="button"
            aria-label=move || autoplay_label_of(is_paused.get())
            on:click=move |_| is_paused.update(|is_paused| *is_paused = !*is_paused)
            class=button_class
        >
            <For each=move || swap.rows() key=|row| row.key let:row>
                <AutoplayIcon is_paused=row.item presence=row.presence />
            </For>
        </button>
    }
}

/// One icon of the toggle, entering and leaving its place.
#[component]
fn AutoplayIcon(is_paused: bool, presence: PresenceRow) -> impl IntoView {
    let presence = use_row_presence(presence, SWAP_MOTION);

    view! {
        <span
            class="grid place-items-center"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {autoplay_icon_of(is_paused)}
        </span>
    }
}

const THUMBNAILS_CLASS: &str = "relative flex [scrollbar-width:none] gap-2 p-1";

fn thumbnails_layout_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => "flex-row overflow-x-auto",
        Orientation::Vertical => "flex-col overflow-y-auto",
    }
}

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

/// Where the list scrolls so that it shows a thumbnail whole, or nothing
/// when it already does.
fn scroll_target_of(start: i32, size: i32, view_start: i32, view_size: i32) -> Option<i32> {
    let end = start + size;
    let view_end = view_start + view_size;
    if start < view_start {
        return Some(start);
    }
    if end > view_end {
        return Some(end - view_size);
    }
    None
}

fn reveal_thumbnail(
    list: &HtmlElement,
    thumbnail: &HtmlElement,
    orientation: Orientation,
    behavior: ScrollBehavior,
) {
    let options = ScrollToOptions::new();
    options.set_behavior(behavior);
    if orientation == Orientation::Vertical {
        let top = scroll_target_of(
            thumbnail.offset_top(),
            thumbnail.offset_height(),
            list.scroll_top(),
            list.client_height(),
        );
        let Some(top) = top else {
            return;
        };
        options.set_top(f64::from(top));
        list.scroll_to_with_scroll_to_options(&options);
        return;
    }
    let left = scroll_target_of(
        thumbnail.offset_left(),
        thumbnail.offset_width(),
        list.scroll_left(),
        list.client_width(),
    );
    let Some(left) = left else {
        return;
    };
    options.set_left(f64::from(left));
    list.scroll_to_with_scroll_to_options(&options);
}

fn thumbnail_at(list: &HtmlElement, index: usize) -> Option<HtmlElement> {
    let selector = format!("[data-thumbnail-index=\"{index}\"]");
    let found = list.query_selector(&selector).ok()?;
    let element = found?;
    element.dyn_into::<HtmlElement>().ok()
}

/// A strip of thumbnails that scrolls to keep the active one in view.
#[component]
pub fn CarouselThumbnails(
    /// The thumbnails.
    children: Children,
    /// Classes of the strip.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The name of the strip, `Slides` by default.
    #[prop(into, default = MaybeProp::from("Slides"))]
    aria_label: MaybeProp<String>,
) -> impl IntoView {
    let carousel = use_carousel();
    let should_reduce_motion = use_prefers_reduced_motion();
    let list = NodeRef::<Div>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let index = carousel.index();
        let orientation = carousel.orientation.get();
        let behavior = scroll_behavior_of(should_reduce_motion.get());
        let Some(list) = list.get() else {
            return;
        };
        let Some(thumbnail) = thumbnail_at(&list, index) else {
            return;
        };
        reveal_thumbnail(&list, &thumbnail, orientation, behavior);
    });
    let list_class = move || {
        let layout = thumbnails_layout_of(carousel.orientation.get());
        let caller_class = class.get().unwrap_or_default();
        cn(&[THUMBNAILS_CLASS, layout, &caller_class])
    };

    view! {
        <div node_ref=list role="group" aria-label=move || aria_label.get() class=list_class>
            {children()}
        </div>
    }
}

const THUMBNAIL_CLASS: &str = "focus-visible:ring-ring/40 relative size-14 shrink-0 cursor-pointer overflow-hidden rounded-lg opacity-60 transition-opacity duration-150 outline-none hover:opacity-100 focus-visible:ring-[3px] data-[active=true]:opacity-100";

/// A thumbnail that opens its slide. The ring slides to the active one.
#[component]
pub fn CarouselThumbnail(
    /// The slide it opens.
    index: usize,
    children: Children,
    /// Classes of the thumbnail, `size-14` by default.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Its name, `Go to slide n` by default.
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
) -> impl IntoView {
    let carousel = use_carousel();
    let is_active = Memo::new(move |_| carousel.index() == index);
    let number = index + 1;
    let label = move || {
        let caller_label = aria_label.get();
        caller_label.unwrap_or_else(|| format!("Go to slide {number}"))
    };
    let button_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[THUMBNAIL_CLASS, &caller_class])
    };

    view! {
        <button
            type="button"
            data-thumbnail-index=index.to_string()
            data-active=move || is_active.get().to_string()
            aria-label=label
            aria-current=move || is_active.get().to_string()
            on:click=move |_| carousel.set_index(index)
            class=button_class
        >
            {children()}
            {move || is_active.get().then(|| view! { <ThumbnailRing /> })}
        </button>
    }
}

#[component]
fn ThumbnailRing() -> impl IntoView {
    let carousel = use_carousel();
    let group = carousel.travel.part(THUMBNAIL_PART);
    let ring = use_travel(group, TRAVEL_TRANSITION);

    view! {
        <span
            node_ref=ring.node()
            aria-hidden="true"
            class="ring-primary pointer-events-none absolute inset-0 rounded-lg ring-2 ring-inset"
        ></span>
    }
}

/// The spring the slides move on when `transition` is not given.
const DEFAULT_TRANSITION: Transition = Transition::Spring(SpringOptions::physical(90.0, 18.0, 1.0));

/// How far a drag goes, in pixels, before it changes the slide.
const DRAG_THRESHOLD: f64 = 10.0;

/// A dragged track comes back where it rests: the index moves it.
const DRAG_LIMITS: DragLimits = DragLimits::Sides(BoxSides {
    top: Some(0.0),
    left: Some(0.0),
    bottom: Some(0.0),
    right: Some(0.0),
});

/// The share of a slide in view for it to count as visible.
const VISIBLE_SHARE: f64 = 0.5;

const TRACK_CLASS: &str = "flex items-center";

/// What the observer of the slides calls with the entries it reports.
type EntriesCallback = Closure<dyn FnMut(Array)>;

/// Counts the slides the track shows. Dropping it stops counting.
struct SlidesWatch {
    observer: IntersectionObserver,
    _on_entries: EntriesCallback,
}

impl SlidesWatch {
    fn start(track: &Element, visible_items: RwSignal<usize>) -> Option<Self> {
        let on_entries = EntriesCallback::new(move |entries: Array| {
            let mut visible_count = 0;
            for entry in entries.iter() {
                let entry: IntersectionObserverEntry = entry.unchecked_into();
                if entry.is_intersecting() {
                    visible_count += 1;
                }
            }
            visible_items.try_set(visible_count);
        });
        let options = IntersectionObserverInit::new();
        options.set_root(Some(track));
        let threshold = JsValue::from_f64(VISIBLE_SHARE);
        options.set_threshold(&threshold);
        let callback = on_entries.as_ref().unchecked_ref();
        let observer = IntersectionObserver::new_with_options(callback, &options).ok()?;
        let slides = track.children();
        for position in 0..slides.length() {
            if let Some(slide) = slides.item(position) {
                observer.observe(&slide);
            }
        }
        Some(Self {
            observer,
            _on_entries: on_entries,
        })
    }
}

impl Drop for SlidesWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// What the track's place depends on.
struct TrackPlace {
    index: usize,
    last_index: usize,
    items_count: usize,
    visible_items: usize,
    slides_per_view: Option<f64>,
}

/// How far the track moves back, as a share of the view in percent.
fn offset_of(place: &TrackPlace) -> f64 {
    let Some(slides_per_view) = place.slides_per_view else {
        let visible_items = place.visible_items.max(1);
        let slide_share = 100.0 / visible_items as f64;
        return place.index as f64 * slide_share;
    };
    let contained_index = place.index.min(place.last_index);
    let hidden_items = place.items_count as f64 - slides_per_view;
    let furthest_start = hidden_items.max(0.0);
    let start = furthest_start.min(contained_index as f64);
    let slide_share = 100.0 / slides_per_view;
    start * slide_share
}

/// The track's transform, as motion writes it: `none` at the first slide.
fn track_transform_of(orientation: Orientation, offset: f64) -> String {
    let is_at_start = offset == 0.0;
    if is_at_start {
        return "none".to_string();
    }
    match orientation {
        Orientation::Horizontal => format!("translateX(-{offset}%)"),
        Orientation::Vertical => format!("translateY(-{offset}%)"),
    }
}

fn drag_offset_of(info: &PanInfo, orientation: Orientation) -> f64 {
    match orientation {
        Orientation::Horizontal => info.offset.x,
        Orientation::Vertical => info.offset.y,
    }
}

fn drag_direction_of(disable_drag: bool, orientation: Orientation) -> Option<DragDirection> {
    if disable_drag {
        return None;
    }
    match orientation {
        Orientation::Horizontal => Some(DragDirection::X),
        Orientation::Vertical => Some(DragDirection::Y),
    }
}

/// What motion writes on an element a press drags, while it drags.
fn drag_look_of(direction: Option<DragDirection>, value: &'static str) -> Option<&'static str> {
    direction.map(|_| value)
}

fn track_flow_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => "",
        Orientation::Vertical => "flex-col items-stretch",
    }
}

fn track_cursor_of(disable_drag: bool) -> &'static str {
    if disable_drag {
        return "";
    }
    "cursor-grab active:cursor-grabbing"
}

/// The track of the slides: it moves to the active one, and a drag past
/// 10 pixels goes to the next or the previous one.
#[component]
pub fn CarouselContent(
    /// The slides, each a `CarouselItem`.
    children: Children,
    /// Classes of the track.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// How the slides move to a new position.
    #[prop(into, default = Signal::stored(DEFAULT_TRANSITION))]
    transition: Signal<Transition>,
) -> impl IntoView {
    let carousel = use_carousel();
    let orientation = carousel.orientation;
    let disable_drag = carousel.disable_drag;
    let should_reduce_motion = use_prefers_reduced_motion();
    let track = NodeRef::<Div>::new();
    let visible_items = RwSignal::new(1_usize);
    // The page first draws the track at its start, as on the server, and
    // the track moves to its slide from there.
    let is_live = RwSignal::new(false);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = track.get() else {
            return;
        };
        // Reading the box makes the browser compute the first look.
        let _ = element.get_bounding_client_rect();
        is_live.set(true);
    });
    Effect::new(move |_| {
        carousel.items_count.track();
        let Some(element) = track.get() else {
            return;
        };
        let watch = SlidesWatch::start(&element, visible_items);
        // Owned by this run of the effect, so the watch is dropped, which
        // stops it, when the effect runs again or goes away.
        StoredValue::new_local(watch);
    });

    let direction = Signal::derive(move || {
        let is_disabled = disable_drag.get();
        drag_direction_of(is_disabled, orientation.get())
    });
    let start_drag = Callback::new(move |_: PanInfo| carousel.is_dragging.set(true));
    let end_drag = Callback::new(move |info: PanInfo| {
        carousel.is_dragging.set(false);
        let offset = drag_offset_of(&info, orientation.get_untracked());
        if offset <= -DRAG_THRESHOLD {
            carousel.next();
            return;
        }
        if offset >= DRAG_THRESHOLD {
            carousel.previous();
        }
    });
    let drag = use_drag(DragOptions {
        limits: DRAG_LIMITS,
        has_momentum: false,
        on_start: Some(start_drag),
        on_end: Some(end_drag),
        ..DragOptions::new(direction)
    });

    let track_transform = move || {
        let is_live = is_live.get();
        let offset = offset_of(&TrackPlace {
            index: carousel.index(),
            last_index: carousel.last_index(),
            items_count: carousel.items_count(),
            visible_items: visible_items.get(),
            slides_per_view: carousel.slides_per_view.get(),
        });
        if is_live {
            let transform = track_transform_of(orientation.get(), offset);
            return Some(transform);
        }
        // The server writes a transform only on a track that drags.
        let is_draggable = !disable_drag.get();
        is_draggable.then(|| "none".to_string())
    };
    let track_transition = move || {
        let is_still = !is_live.get() || should_reduce_motion.get();
        if is_still {
            return None;
        }
        let timing = transition.get().css_timing();
        Some(timing.transition("transform"))
    };
    let track_class = move || {
        let flow = track_flow_of(orientation.get());
        let cursor = track_cursor_of(disable_drag.get());
        let caller_class = class.get().unwrap_or_default();
        cn(&[TRACK_CLASS, flow, cursor, &caller_class])
    };
    let touch_action = move || direction.get().map(DragDirection::touch_action);

    view! {
        <div
            node_ref=BothNodes(drag.node(), track)
            draggable=move || drag_look_of(direction.get(), "false")
            style:transform=track_transform
            style:-webkit-touch-callout=move || drag_look_of(direction.get(), "none")
            style:-webkit-user-select=move || drag_look_of(direction.get(), "none")
            style:user-select=move || drag_look_of(direction.get(), "none")
            style:touch-action=touch_action
            style:transition=track_transition
            class=track_class
        >
            {children()}
        </div>
    }
}

const ITEM_CLASS: &str = "w-full min-w-0 shrink-0 grow-0 overflow-hidden";

fn item_flow_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => "",
        Orientation::Vertical => "min-h-0",
    }
}

fn basis_of(slides_per_view: Option<f64>) -> Option<String> {
    let slides_per_view = slides_per_view?;
    let basis = 100.0 / slides_per_view;
    Some(format!("{basis}%"))
}

/// One slide of a `CarouselContent`.
#[component]
pub fn CarouselItem(
    /// The content of the slide.
    children: Children,
    /// Classes of the slide.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let carousel = use_carousel();
    let items_count = carousel.items_count;
    // The carousel counts its slides once the page has them, as React's
    // effect does, so the server draws no dots.
    Effect::new(move |_| {
        items_count.update(|count| *count += 1);
        on_cleanup(move || {
            let _ = items_count.try_update(|count| *count -= 1);
        });
    });
    let item_class = move || {
        let flow = item_flow_of(carousel.orientation.get());
        let caller_class = class.get().unwrap_or_default();
        cn(&[ITEM_CLASS, flow, &caller_class])
    };

    view! {
        <div style:flex-basis=move || basis_of(carousel.slides_per_view.get()) class=item_class>
            {children()}
        </div>
    }
}
