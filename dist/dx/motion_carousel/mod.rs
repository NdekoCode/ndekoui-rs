use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, use_cleanup_effect};
use ndekoui_dioxus::icons::{
    ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon, ChevronUpIcon, PauseIcon, PlayIcon,
};
use ndekoui_dioxus::motion::{
    BoxSides, CubicBezier, DragDirection, DragLimits, DragOptions, PanInfo, PresenceMotion,
    PresenceRow, SpringOptions, Target, Transition, TravelGroup, use_drag, use_page_script,
    use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::visibility::use_document_visible;
use ndekoui_dioxus::{Orientation, cn, use_prefers_reduced_motion};

/// How long each slide stays when `autoplay_delay` is not given, in
/// milliseconds.
const DEFAULT_AUTOPLAY_DELAY: f64 = 5000.0;

const ROOT_CLASS: &str = "group/hover relative";

const TRAVEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

/// The parts of the carousel's travel group: the dot and the ring of the
/// thumbnails travel apart.
const INDICATOR_PART: &str = "indicator";

const THUMBNAIL_PART: &str = "thumbnail";

/// What the caller sets on the carousel.
#[derive(Clone, Copy, PartialEq)]
struct Settings {
    disable_drag: bool,
    orientation: Orientation,
    is_loop: bool,
    slides_per_view: Option<f64>,
    /// Off under reduced motion.
    autoplay: bool,
    autoplay_delay: f64,
}

/// The state of a carousel, for its parts and for parts of your own.
#[derive(Clone, Copy)]
pub struct CarouselContext {
    settings: Memo<Settings>,
    index: Signal<usize>,
    items_count: Signal<usize>,
    last_index: Memo<usize>,
    on_index_change: Option<EventHandler<usize>>,
    is_autoplay_paused: Signal<bool>,
    autoplay_progress: Signal<f64>,
    is_dragging: Signal<bool>,
    travel: TravelGroup,
}

impl CarouselContext {
    /// The position the carousel shows.
    pub fn index(&self) -> usize {
        *self.index.read()
    }

    /// Goes to another position.
    pub fn set_index(&self, index: usize) {
        let mut current = self.index;
        current.set(index);
        if let Some(on_index_change) = self.on_index_change {
            on_index_change.call(index);
        }
    }

    /// How many slides the carousel has: 0 until the page has them.
    pub fn items_count(&self) -> usize {
        *self.items_count.read()
    }

    /// The last position the carousel reaches, lower than the count of its
    /// slides with `slides_per_view`.
    pub fn last_index(&self) -> usize {
        *self.last_index.read()
    }

    /// Whether `next` moves.
    pub fn can_go_next(&self) -> bool {
        let has_next = self.index() < self.last_index();
        self.settings().is_loop || has_next
    }

    /// Whether `previous` moves.
    pub fn can_go_previous(&self) -> bool {
        let has_previous = self.index() > 0;
        self.settings().is_loop || has_previous
    }

    /// Goes to the next slide, wrapping with `loop`.
    pub fn next(&self) {
        let index = *self.index.peek();
        let has_next = index < *self.last_index.peek();
        if has_next {
            self.set_index(index + 1);
            return;
        }
        if self.settings.peek().is_loop {
            self.set_index(0);
        }
    }

    /// Goes to the previous slide, wrapping with `loop`.
    pub fn previous(&self) {
        let index = *self.index.peek();
        let has_previous = index > 0;
        if has_previous {
            self.set_index(index - 1);
            return;
        }
        if self.settings.peek().is_loop {
            let last_index = *self.last_index.peek();
            self.set_index(last_index);
        }
    }

    /// The time spent on the current slide, from 0 to 1.
    pub fn autoplay_progress(&self) -> f64 {
        *self.autoplay_progress.read()
    }

    /// What autoplay does once a slide's time is up: the first slide
    /// follows the last, with or without `loop`.
    fn advance(&self) {
        let index = *self.index.peek();
        let has_next = index < *self.last_index.peek();
        if has_next {
            self.set_index(index + 1);
            return;
        }
        self.set_index(0);
    }

    fn settings(&self) -> Settings {
        *self.settings.read()
    }

    fn is_vertical(&self) -> bool {
        self.settings().orientation == Orientation::Vertical
    }
}

/// The state of the carousel around a part: where it is, `next`,
/// `previous` and `set_index`.
pub fn use_carousel() -> CarouselContext {
    use_context::<CarouselContext>()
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

/// Fills the progress of the slide from where it was held, then moves on.
/// Its task goes with the run of the effect that started it.
async fn run_slide_clock(carousel: CarouselContext, delay: f64) {
    let mut autoplay_progress = carousel.autoplay_progress;
    let held_at = *autoplay_progress.peek();
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let share = elapsed / delay;
        let reached = held_at + share;
        let progress = reached.min(1.0);
        autoplay_progress.set(progress);
        let is_over = progress >= 1.0;
        if is_over {
            carousel.advance();
            return;
        }
    }
}

/// Moves to the next slide each time `autoplay_delay` milliseconds have
/// passed while `should_advance`, keeping the time already spent when it is
/// held.
fn use_slide_clock(carousel: CarouselContext, should_advance: Memo<bool>) {
    let mut timed_index = use_hook(|| CopyValue::new(None::<usize>));
    use_cleanup_effect(move || {
        let index = carousel.index();
        // A slide more or fewer starts the clock again.
        let _ = carousel.last_index();
        let delay = carousel.settings().autoplay_delay.max(1.0);
        let has_moved = *timed_index.peek() != Some(index);
        if has_moved {
            timed_index.set(Some(index));
            let mut autoplay_progress = carousel.autoplay_progress;
            autoplay_progress.set(0.0);
        }
        if !should_advance() {
            return;
        }
        let clock = spawn(run_slide_clock(carousel, delay));
        on_cleanup(move || clock.cancel());
    });
}

/// Tells the carousel of a keyboard user who comes in or leaves, and of the
/// arrow keys pressed outside a field.
const FOLLOW_KEYBOARD: &str = r#"
function isEditable(target) {
  return (
    target instanceof HTMLElement &&
    (target.matches("input, textarea, select") || target.isContentEditable)
  );
}
listen(element, "focusin", (event) => {
  if (event.target.matches(":focus-visible")) {
    dioxus.send("focus");
  }
});
listen(element, "focusout", (event) => {
  if (!element.contains(event.relatedTarget)) {
    dioxus.send("blur");
  }
});
const steps = { __PREVIOUS_KEY__: "previous", __NEXT_KEY__: "next" };
function step(event) {
  const move = steps[event.key];
  if (!move || isEditable(event.target)) {
    return;
  }
  event.preventDefault();
  dioxus.send(move);
}
listen(element, "keydown", step, false);
"#;

fn keyboard_script_of(orientation: Orientation) -> String {
    let (previous_key, next_key) = match orientation {
        Orientation::Horizontal => ("ArrowLeft", "ArrowRight"),
        Orientation::Vertical => ("ArrowUp", "ArrowDown"),
    };
    let script = FOLLOW_KEYBOARD.replace("__PREVIOUS_KEY__", previous_key);
    script.replace("__NEXT_KEY__", next_key)
}

/// A row of slides that moves one position at a time: with the pointer,
/// the arrow keys, its navigation, its indicators or on its own. Autoplay
/// holds under the pointer, while a keyboard user is inside, while a slide
/// is dragged and in a hidden tab. Under reduced motion the slides change
/// at once and autoplay is off.
#[component]
pub fn Carousel(
    /// The content elements of the carousel.
    children: Element,
    /// Classes of the carousel's container.
    #[props(into)]
    class: Option<String>,
    /// The position the carousel starts at.
    #[props(default)]
    initial_index: usize,
    /// The position the carousel shows, when the caller holds it.
    index: Option<usize>,
    /// Called with each new position.
    on_index_change: Option<EventHandler<usize>>,
    /// Whether dragging is disabled.
    #[props(default)]
    disable_drag: bool,
    /// The axis of the slides, the arrows, the arrow keys and the drag.
    #[props(default)]
    orientation: Orientation,
    /// Whether the last slide leads back to the first, and the first to the
    /// last.
    #[props(default)]
    r#loop: bool,
    /// How many slides fit in the view: it sets their width and stops at
    /// the last full view.
    slides_per_view: Option<f64>,
    /// Whether the slides advance on their own. Off under reduced motion.
    #[props(default)]
    autoplay: bool,
    /// The time on each slide, in milliseconds.
    #[props(default = DEFAULT_AUTOPLAY_DELAY)]
    autoplay_delay: f64,
    /// The name of the carousel region.
    #[props(into)]
    aria_label: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_page_visible = use_document_visible();
    let is_motion_allowed = !should_reduce_motion();
    let latest = Settings {
        disable_drag,
        orientation,
        is_loop: r#loop,
        slides_per_view,
        autoplay: autoplay && is_motion_allowed,
        autoplay_delay,
    };
    let settings = use_memo(use_reactive((&latest,), |(latest,)| latest));
    let mut current_index = use_signal(|| index.unwrap_or(initial_index));
    let items_count = use_signal(|| 0_usize);
    let last_index = use_memo(move || {
        let slides_per_view = settings.read().slides_per_view;
        last_index_of(items_count(), slides_per_view)
    });
    let is_autoplay_paused = use_signal(|| false);
    let autoplay_progress = use_signal(|| 0.0);
    let mut is_hovered = use_signal(|| false);
    let mut is_keyboard_focused = use_signal(|| false);
    let is_dragging = use_signal(|| false);
    let travel = use_travel_group();
    let carousel = use_context_provider(|| CarouselContext {
        settings,
        index: current_index,
        items_count,
        last_index,
        on_index_change,
        is_autoplay_paused,
        autoplay_progress,
        is_dragging,
        travel,
    });
    // Follows the position the caller holds, each time it changes.
    use_effect(use_reactive((&index,), move |(held,)| {
        let Some(held) = held else {
            return;
        };
        let is_shown = *current_index.peek() == held;
        if !is_shown {
            current_index.set(held);
        }
    }));
    let should_advance = use_memo(move || {
        let has_several_positions = last_index() > 0;
        let is_on = settings.read().autoplay && has_several_positions;
        let is_user_playing = !is_autoplay_paused();
        let is_attended = is_hovered() || is_keyboard_focused();
        let is_disturbed = is_attended || is_dragging();
        let is_running = is_on && is_user_playing && !is_disturbed;
        is_running && is_page_visible()
    });
    use_slide_clock(carousel, should_advance);
    let script = keyboard_script_of(orientation);
    let page = use_page_script(&script, move |message: String| match message.as_str() {
        "focus" => is_keyboard_focused.set(true),
        "blur" => is_keyboard_focused.set(false),
        "next" => carousel.next(),
        "previous" => carousel.previous(),
        _ => {}
    });
    let handle_pointer_enter = move |event: PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        if is_mouse {
            is_hovered.set(true);
        }
    };
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);

    rsx! {
        div {
            role: "region",
            aria_roledescription: "carousel",
            aria_label,
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            onpointerenter: handle_pointer_enter,
            onpointerleave: move |_| is_hovered.set(false),
            class: root_class,
            div { class: "overflow-hidden", {children} }
        }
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

fn previous_icon_of(is_vertical: bool) -> Element {
    if is_vertical {
        return rsx! {
            ChevronUpIcon { class: NAVIGATION_ICON, size: NAVIGATION_ICON_SIZE }
        };
    }
    rsx! {
        ChevronLeftIcon { class: NAVIGATION_ICON, size: NAVIGATION_ICON_SIZE }
    }
}

fn next_icon_of(is_vertical: bool) -> Element {
    if is_vertical {
        return rsx! {
            ChevronDownIcon { class: NAVIGATION_ICON, size: NAVIGATION_ICON_SIZE }
        };
    }
    rsx! {
        ChevronRightIcon { class: NAVIGATION_ICON, size: NAVIGATION_ICON_SIZE }
    }
}

/// The previous and next buttons, shown while the pointer is over the
/// carousel.
#[component]
pub fn CarouselNavigation(
    /// Classes of the navigation container.
    #[props(into)]
    class: Option<String>,
    /// Classes of the navigation buttons.
    #[props(into)]
    class_button: Option<String>,
    /// Whether the navigation buttons are always visible.
    #[props(default)]
    always_show: bool,
) -> Element {
    let carousel = use_carousel();
    let layout = navigation_layout_of(carousel.settings().orientation);
    let caller_class = class.unwrap_or_default();
    let container_class = cn(&[layout, &caller_class]);
    let visibility = navigation_visibility_of(always_show);
    let caller_button_class = class_button.unwrap_or_default();
    let button_class = cn(&[NAVIGATION_BUTTON, visibility, &caller_button_class]);
    let is_vertical = carousel.is_vertical();

    rsx! {
        div { class: container_class,
            button {
                r#type: "button",
                aria_label: "Previous slide",
                class: button_class.clone(),
                disabled: !carousel.can_go_previous(),
                onclick: move |_| carousel.previous(),
                {previous_icon_of(is_vertical)}
            }
            button {
                r#type: "button",
                class: button_class,
                aria_label: "Next slide",
                disabled: !carousel.can_go_next(),
                onclick: move |_| carousel.next(),
                {next_icon_of(is_vertical)}
            }
        }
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
    #[props(into)]
    class: Option<String>,
    /// Classes of the indicator buttons.
    #[props(into)]
    class_button: Option<String>,
    /// With `Travel`, one dot slides to the active position.
    #[props(default)]
    variant: CarouselIndicatorVariant,
) -> Element {
    let carousel = use_carousel();
    let orientation = carousel.settings().orientation;
    let positions = positions_of(carousel.items_count(), carousel.last_index());
    let caller_class = class.unwrap_or_default();
    let container_class = cn(&[indicator_layout_of(orientation), &caller_class]);

    rsx! {
        div { class: container_class,
            div { class: indicator_row_of(orientation),
                for position in 0..positions {
                    IndicatorButton {
                        key: "{position}",
                        position,
                        class: class_button.clone(),
                        variant,
                    }
                }
            }
        }
    }
}

#[component]
fn IndicatorButton(
    position: usize,
    class: Option<String>,
    variant: CarouselIndicatorVariant,
) -> Element {
    let carousel = use_carousel();
    let is_active = carousel.index() == position;
    let is_travel = variant == CarouselIndicatorVariant::Travel;
    let shows_travelling_dot = is_travel && is_active;
    // The travelling dot carries the strong tone on its own.
    let is_strong = is_active && !is_travel;
    let tone = indicator_tone_of(is_strong);
    let caller_class = class.unwrap_or_default();
    let button_class = cn(&[INDICATOR_BUTTON, tone, &caller_class]);
    let number = position + 1;

    rsx! {
        button {
            r#type: "button",
            aria_label: "Go to slide {number}",
            aria_current: "{is_active}",
            onclick: move |_| carousel.set_index(position),
            class: button_class,
            if shows_travelling_dot {
                TravellingDot {}
            }
        }
    }
}

#[component]
fn TravellingDot() -> Element {
    let carousel = use_carousel();
    let group = carousel.travel.part(INDICATOR_PART);
    let dot = use_travel(group, TRAVEL_TRANSITION);

    rsx! {
        span {
            "data-ndekoui-travel": dot.mark(),
            onmounted: move |event| dot.on_mounted(event),
            class: "bg-foreground absolute inset-0 rounded-full",
        }
    }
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
    #[props(into)]
    class: Option<String>,
    /// Classes of the bar.
    #[props(into)]
    class_bar: Option<String>,
    /// The position among the slides, or the time left on this slide.
    #[props(default)]
    r#type: CarouselProgressType,
) -> Element {
    let carousel = use_carousel();
    if r#type == CarouselProgressType::Position {
        return rsx! {
            PositionProgress { class, class_bar }
        };
    }
    let is_available = carousel.settings().autoplay;
    rsx! {
        if is_available {
            AutoplayProgress { class, class_bar }
        }
    }
}

#[component]
fn AutoplayProgress(class: Option<String>, class_bar: Option<String>) -> Element {
    let carousel = use_carousel();
    let caller_class = class.unwrap_or_default();
    let track_class = cn(&[PROGRESS_TRACK, &caller_class]);
    let caller_bar_class = class_bar.unwrap_or_default();
    let bar_class = cn(&[PROGRESS_BAR, &caller_bar_class]);

    rsx! {
        div { aria_hidden: "true", class: track_class,
            div {
                transform: progress_transform_of(carousel.autoplay_progress()),
                class: bar_class,
            }
        }
    }
}

#[component]
fn PositionProgress(class: Option<String>, class_bar: Option<String>) -> Element {
    let carousel = use_carousel();
    let index = carousel.index();
    let last_index = carousel.last_index();
    let shift = position_shift_of(index, last_index);
    let caller_class = class.unwrap_or_default();
    let track_class = cn(&[PROGRESS_TRACK, &caller_class]);
    let caller_bar_class = class_bar.unwrap_or_default();
    let bar_class = cn(&[PROGRESS_BAR, PROGRESS_BAR_MOTION, &caller_bar_class]);

    rsx! {
        div {
            role: "progressbar",
            aria_label: "Slide position",
            aria_valuemin: "1",
            aria_valuemax: last_index + 1,
            aria_valuenow: index + 1,
            class: track_class,
            div { transform: "translateX({shift}%)", class: bar_class }
        }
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

fn autoplay_icon_of(is_paused: bool) -> Element {
    if is_paused {
        return rsx! {
            PlayIcon { class: "size-4" }
        };
    }
    rsx! {
        PauseIcon { class: "size-4" }
    }
}

/// A button that pauses the slideshow for good, or plays it again. It shows
/// only with `autoplay`.
#[component]
pub fn CarouselAutoplayToggle(
    /// Classes of the button.
    #[props(into)]
    class: Option<String>,
) -> Element {
    let carousel = use_carousel();
    let is_available = carousel.settings().autoplay;

    rsx! {
        if is_available {
            AutoplayButton { class }
        }
    }
}

#[component]
fn AutoplayButton(class: Option<String>) -> Element {
    let carousel = use_carousel();
    let mut is_autoplay_paused = carousel.is_autoplay_paused;
    let is_paused = is_autoplay_paused();
    let swap = use_swap(&is_paused, |is_paused| *is_paused);
    let caller_class = class.unwrap_or_default();
    let button_class = cn(&[AUTOPLAY_TOGGLE, &caller_class]);

    rsx! {
        button {
            r#type: "button",
            aria_label: autoplay_label_of(is_paused),
            onclick: move |_| is_autoplay_paused.toggle(),
            class: button_class,
            for row in swap.rows() {
                AutoplayIcon {
                    key: "{row.key}",
                    is_paused: row.item,
                    presence: row.presence,
                }
            }
        }
    }
}

/// One icon of the toggle, entering and leaving its place.
#[component]
fn AutoplayIcon(is_paused: bool, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, SWAP_MOTION);

    rsx! {
        span {
            class: "grid place-items-center",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {autoplay_icon_of(is_paused)}
        }
    }
}

const THUMBNAILS_CLASS: &str = "relative flex [scrollbar-width:none] gap-2 p-1";

fn thumbnails_layout_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => "flex-row overflow-x-auto",
        Orientation::Vertical => "flex-col overflow-y-auto",
    }
}

/// Scrolls the strip so that it shows the active thumbnail whole, unless
/// it already does.
const REVEAL_THUMBNAIL: &str = r#"
const isVertical = __IS_VERTICAL__;
function targetOf(start, size, viewStart, viewSize) {
  if (start < viewStart) {
    return start;
  }
  if (start + size > viewStart + viewSize) {
    return start + size - viewSize;
  }
  return null;
}
function reveal(thumbnail) {
  if (isVertical) {
    const top = targetOf(
      thumbnail.offsetTop,
      thumbnail.offsetHeight,
      element.scrollTop,
      element.clientHeight,
    );
    if (top !== null) {
      element.scrollTo({ top, behavior: "__BEHAVIOR__" });
    }
    return;
  }
  const left = targetOf(
    thumbnail.offsetLeft,
    thumbnail.offsetWidth,
    element.scrollLeft,
    element.clientWidth,
  );
  if (left !== null) {
    element.scrollTo({ left, behavior: "__BEHAVIOR__" });
  }
}
const active = element.querySelector('[data-thumbnail-index="__INDEX__"]');
if (active) {
  reveal(active);
}
"#;

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

fn reveal_script_of(index: usize, is_vertical: bool, behavior: &str) -> String {
    let script = REVEAL_THUMBNAIL.replace("__INDEX__", &index.to_string());
    let script = script.replace("__IS_VERTICAL__", &is_vertical.to_string());
    script.replace("__BEHAVIOR__", behavior)
}

/// A strip of thumbnails that scrolls to keep the active one in view.
#[component]
pub fn CarouselThumbnails(
    /// The thumbnails.
    children: Element,
    /// Classes of the strip.
    #[props(into)]
    class: Option<String>,
    /// The name of the strip, `Slides` by default.
    #[props(into, default = "Slides".to_string())]
    aria_label: String,
) -> Element {
    let carousel = use_carousel();
    let should_reduce_motion = use_prefers_reduced_motion();
    let behavior = scroll_behavior_of(should_reduce_motion());
    let script = reveal_script_of(carousel.index(), carousel.is_vertical(), behavior);
    let page = use_page_script(&script, |_: bool| {});
    let layout = thumbnails_layout_of(carousel.settings().orientation);
    let caller_class = class.unwrap_or_default();
    let list_class = cn(&[THUMBNAILS_CLASS, layout, &caller_class]);

    rsx! {
        div {
            role: "group",
            aria_label,
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            class: list_class,
            {children}
        }
    }
}

const THUMBNAIL_CLASS: &str = "focus-visible:ring-ring/40 relative size-14 shrink-0 cursor-pointer overflow-hidden rounded-lg opacity-60 transition-opacity duration-150 outline-none hover:opacity-100 focus-visible:ring-[3px] data-[active=true]:opacity-100";

/// A thumbnail that opens its slide. The ring slides to the active one.
#[component]
pub fn CarouselThumbnail(
    /// The slide it opens.
    index: usize,
    children: Element,
    /// Classes of the thumbnail, `size-14` by default.
    #[props(into)]
    class: Option<String>,
    /// Its name, `Go to slide n` by default.
    #[props(into)]
    aria_label: Option<String>,
) -> Element {
    let carousel = use_carousel();
    let is_active = carousel.index() == index;
    let number = index + 1;
    let label = aria_label.unwrap_or_else(|| format!("Go to slide {number}"));
    let caller_class = class.unwrap_or_default();
    let button_class = cn(&[THUMBNAIL_CLASS, &caller_class]);

    rsx! {
        button {
            r#type: "button",
            "data-thumbnail-index": "{index}",
            "data-active": "{is_active}",
            aria_label: label,
            aria_current: "{is_active}",
            onclick: move |_| carousel.set_index(index),
            class: button_class,
            {children}
            if is_active {
                ThumbnailRing {}
            }
        }
    }
}

#[component]
fn ThumbnailRing() -> Element {
    let carousel = use_carousel();
    let group = carousel.travel.part(THUMBNAIL_PART);
    let ring = use_travel(group, TRAVEL_TRANSITION);

    rsx! {
        span {
            "data-ndekoui-travel": ring.mark(),
            onmounted: move |event| ring.on_mounted(event),
            aria_hidden: "true",
            class: "ring-primary pointer-events-none absolute inset-0 rounded-lg ring-2 ring-inset",
        }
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

/// Counts the slides the track shows at least half of. It starts again
/// when the carousel has more or fewer slides.
const COUNT_SLIDES: &str = r#"
// The track holds __COUNT__ slides.
function count(entries) {
  const shown = entries.filter((entry) => entry.isIntersecting);
  dioxus.send(shown.length);
}
const observer = new IntersectionObserver(count, { root: element, threshold: 0.5 });
for (const slide of element.children) {
  observer.observe(slide);
}
onClose(() => observer.disconnect());
"#;

const TRACK_CLASS: &str = "flex items-center";

const STYLE: &str = "style";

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

fn style_attribute(name: &'static str, value: String) -> Attribute {
    Attribute::new(name, value, Some(STYLE), false)
}

/// What motion writes on an element a press drags, while it drags.
fn drag_styles_of(direction: Option<DragDirection>) -> Vec<Attribute> {
    let Some(direction) = direction else {
        return Vec::new();
    };
    let touch_action = direction.touch_action();
    vec![
        style_attribute("-webkit-touch-callout", "none".to_string()),
        style_attribute("-webkit-user-select", "none".to_string()),
        style_attribute("user-select", "none".to_string()),
        style_attribute("touch-action", touch_action.to_string()),
    ]
}

fn transform_styles_of(transform: Option<String>) -> Vec<Attribute> {
    let Some(transform) = transform else {
        return Vec::new();
    };
    vec![style_attribute("transform", transform)]
}

fn transition_styles_of(transition: &Transition, is_still: bool) -> Vec<Attribute> {
    if is_still {
        return Vec::new();
    }
    let timing = transition.css_timing();
    let written = timing.transition("transform");
    vec![style_attribute("transition", written)]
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
    children: Element,
    /// Classes of the track.
    #[props(into)]
    class: Option<String>,
    /// How the slides move to a new position.
    #[props(default = DEFAULT_TRANSITION)]
    transition: Transition,
) -> Element {
    let carousel = use_carousel();
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut visible_items = use_signal(|| 1_usize);
    // The page first draws the track at its start, as on the server, and
    // the track moves to its slide from there.
    let mut is_live = use_signal(|| false);
    let settings = carousel.settings();
    let orientation = settings.orientation;
    let direction = drag_direction_of(settings.disable_drag, orientation);
    let mut is_dragging = carousel.is_dragging;
    let start_drag = use_callback(move |_: PanInfo| is_dragging.set(true));
    let end_drag = use_callback(move |info: PanInfo| {
        is_dragging.set(false);
        let offset = drag_offset_of(&info, orientation);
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
    let items_count = carousel.items_count();
    let script = COUNT_SLIDES.replace("__COUNT__", &items_count.to_string());
    let page = use_page_script(&script, move |count: usize| visible_items.set(count));
    let handle_mounted = move |event: MountedEvent| {
        let track = event.data();
        drag.on_mounted(event.clone());
        page.on_mounted(event);
        spawn(async move {
            // Reading the box makes the browser compute the first look.
            let _ = track.get_client_rect().await;
            is_live.set(true);
        });
    };

    let offset = offset_of(&TrackPlace {
        index: carousel.index(),
        last_index: carousel.last_index(),
        items_count,
        visible_items: visible_items(),
        slides_per_view: settings.slides_per_view,
    });
    // The server writes a transform only on a track that drags.
    let mut transform = direction.map(|_| "none".to_string());
    if is_live() {
        transform = Some(track_transform_of(orientation, offset));
    }
    let is_still = !is_live() || should_reduce_motion();
    let transform_styles = transform_styles_of(transform);
    let drag_styles = drag_styles_of(direction);
    let transition_styles = transition_styles_of(&transition, is_still);
    let flow = track_flow_of(orientation);
    let cursor = track_cursor_of(settings.disable_drag);
    let caller_class = class.unwrap_or_default();
    let track_class = cn(&[TRACK_CLASS, flow, cursor, &caller_class]);

    rsx! {
        div {
            draggable: direction.map(|_| "false"),
            class: track_class,
            "data-ndekoui-drag": drag.mark(),
            "data-ndekoui-script": page.mark(),
            onmounted: handle_mounted,
            ..transform_styles,
            ..drag_styles,
            ..transition_styles,
            {children}
        }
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
    children: Element,
    /// Classes of the slide.
    #[props(into)]
    class: Option<String>,
) -> Element {
    let carousel = use_carousel();
    let mut items_count = carousel.items_count;
    // The carousel counts its slides once the page has them, as React's
    // effect does, so the server draws no dots.
    use_effect(move || items_count += 1);
    use_drop(move || {
        let Ok(mut count) = items_count.try_write() else {
            return;
        };
        *count = count.saturating_sub(1);
    });
    let settings = carousel.settings();
    let flow = item_flow_of(settings.orientation);
    let caller_class = class.unwrap_or_default();
    let item_class = cn(&[ITEM_CLASS, flow, &caller_class]);

    rsx! {
        div { flex_basis: basis_of(settings.slides_per_view), class: item_class, {children} }
    }
}
