#![allow(dead_code, reason = "an app uses only some of the parts")]

use gpui::{
    Along, Axis, Bounds, BoxShadow, FocusHandle, KeyDownEvent, Pixels, Role, ScrollHandle, black,
};
use ndekoui_gpui::Orientation;
use ndekoui_gpui::frames::{use_box, use_running_time};
use ndekoui_gpui::icons::{
    ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon, ChevronUpIcon, PauseIcon, PlayIcon,
};
use ndekoui_gpui::motion::{
    BoxSides, Carry, Course, CubicBezier, DragDirection, DragLimits, DragOptions, PanInfo,
    PresenceMotion, PresenceRow, SpringOptions, Target, Transition, TravelGroup, use_drag,
    use_moving_value, use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;
use ndekoui_gpui::visibility::use_document_visible;

use crate::components::ui::timer_ring::{TimerRing, TimerRingSize};

const DEFAULT_AUTOPLAY_DELAY: f64 = 5000.0;

const HOVER_GROUP: &str = "hover";

const TRAVEL_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const INDICATOR_PART: &str = "indicator";

const THUMBNAIL_PART: &str = "thumbnail";

#[derive(Clone, Copy, PartialEq)]
struct Settings {
    disable_drag: bool,
    orientation: Orientation,
    is_loop: bool,
    slides_per_view: Option<f64>,
    autoplay: bool,
    autoplay_delay: f64,
}

#[derive(Clone, Copy)]
pub struct CarouselContext {
    settings: CopyValue<Settings>,
    index: Signal<usize>,
    items_count: Signal<usize>,
    on_index_change: CopyValue<Option<EventHandler<usize>>>,
    is_autoplay_paused: Signal<bool>,
    autoplay_progress: CopyValue<f64>,
    is_dragging: Signal<bool>,
    travel: TravelGroup,
}

impl CarouselContext {
    pub fn index(&self) -> usize {
        self.index.get()
    }

    pub fn set_index(&self, index: usize) {
        self.index.set(index);
        let on_index_change = self.on_index_change.peek().clone();
        if let Some(on_index_change) = on_index_change {
            on_index_change.call(index);
        }
    }

    pub fn items_count(&self) -> usize {
        self.items_count.get()
    }

    pub fn last_index(&self) -> usize {
        last_index_of(self.items_count(), self.settings().slides_per_view)
    }

    pub fn can_go_next(&self) -> bool {
        let has_next = self.index() < self.last_index();
        self.settings().is_loop || has_next
    }

    pub fn can_go_previous(&self) -> bool {
        let has_previous = self.index() > 0;
        self.settings().is_loop || has_previous
    }

    pub fn next(&self) {
        let has_next = self.index() < self.last_index();
        if has_next {
            self.set_index(self.index() + 1);
            return;
        }
        if self.settings().is_loop {
            self.set_index(0);
        }
    }

    pub fn previous(&self) {
        let has_previous = self.index() > 0;
        if has_previous {
            self.set_index(self.index() - 1);
            return;
        }
        if self.settings().is_loop {
            self.set_index(self.last_index());
        }
    }

    pub fn autoplay_progress(&self) -> f64 {
        *self.autoplay_progress.peek()
    }

    fn advance(&self) {
        let has_next = self.index() < self.last_index();
        if has_next {
            self.set_index(self.index() + 1);
            return;
        }
        self.set_index(0);
    }

    fn settings(&self) -> Settings {
        *self.settings.peek()
    }

    fn is_vertical(&self) -> bool {
        self.settings().orientation == Orientation::Vertical
    }
}

pub fn use_carousel(window: &mut Window, cx: &mut App) -> CarouselContext {
    use_context::<CarouselContext>(window, cx)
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

#[derive(Clone, Copy, PartialEq)]
struct SlideStart {
    index: usize,
    at: f64,
}

/// Counts the time of the present slide, and holds it while the slide show is held.
#[track_caller]
fn use_slide_clock(
    window: &mut Window,
    cx: &mut App,
    carousel: CarouselContext,
    should_advance: bool,
) {
    let elapsed = use_running_time(window, cx, should_advance);
    let index = carousel.index();
    let start = use_hook(window, cx, || CopyValue::new(SlideStart { index, at: 0.0 }));
    let has_moved = start.peek().index != index;
    if has_moved {
        start.set(SlideStart { index, at: elapsed });
    }
    let delay = carousel.settings().autoplay_delay.max(1.0);
    let spent = elapsed - start.peek().at;
    let share = spent / delay;
    let progress = share.min(1.0);
    carousel.autoplay_progress.set(progress);
    let is_over = should_advance && progress >= 1.0;
    if is_over {
        window.on_next_frame(move |_, _| carousel.advance());
    }
}

fn step_key_of(event: &KeyDownEvent, orientation: Orientation) -> Option<bool> {
    let (previous_key, next_key) = match orientation {
        Orientation::Horizontal => ("left", "right"),
        Orientation::Vertical => ("up", "down"),
    };
    let key = event.keystroke.key.as_str();
    if key == next_key {
        return Some(true);
    }
    if key == previous_key {
        return Some(false);
    }
    None
}

fn is_keyboard_inside(focus: &FocusHandle, window: &Window, cx: &App) -> bool {
    let is_inside = focus.contains_focused(window, cx);
    is_inside && window.last_input_was_keyboard()
}

pub struct Carousel {
    key: Key,
    look: Look,
    initial_index: usize,
    index: Option<usize>,
    on_index_change: Option<EventHandler<usize>>,
    disable_drag: bool,
    orientation: Orientation,
    is_loop: bool,
    slides_per_view: Option<f64>,
    autoplay: bool,
    autoplay_delay: f64,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
}

component!(Carousel);
ndekoui_gpui::default_new!(Carousel);

impl Carousel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            initial_index: 0,
            index: None,
            on_index_change: None,
            disable_drag: false,
            orientation: Orientation::default(),
            is_loop: false,
            slides_per_view: None,
            autoplay: false,
            autoplay_delay: DEFAULT_AUTOPLAY_DELAY,
            aria_label: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn initial_index(mut self, initial_index: usize) -> Self {
        self.initial_index = initial_index;
        self
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = Some(index);
        self
    }

    pub fn on_index_change(mut self, handler: impl Fn(usize) + 'static) -> Self {
        self.on_index_change = Some(Callback::new(handler));
        self
    }

    pub fn disable_drag(mut self, disable_drag: bool) -> Self {
        self.disable_drag = disable_drag;
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn r#loop(mut self, is_loop: bool) -> Self {
        self.is_loop = is_loop;
        self
    }

    pub fn slides_per_view(mut self, slides_per_view: f64) -> Self {
        self.slides_per_view = Some(slides_per_view);
        self
    }

    pub fn autoplay(mut self, autoplay: bool) -> Self {
        self.autoplay = autoplay;
        self
    }

    pub fn autoplay_delay(mut self, autoplay_delay: f64) -> Self {
        self.autoplay_delay = autoplay_delay;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }
}

impl ParentElement for Carousel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Carousel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let is_page_visible = use_document_visible(window, cx);
        let settings = Settings {
            disable_drag: self.disable_drag,
            orientation: self.orientation,
            is_loop: self.is_loop,
            slides_per_view: self.slides_per_view,
            autoplay: self.autoplay && !should_reduce_motion,
            autoplay_delay: self.autoplay_delay,
        };
        let first_index = self.index.unwrap_or(self.initial_index);
        let carousel = CarouselContext {
            settings: use_hook(window, cx, || CopyValue::new(settings)),
            index: use_signal(window, cx, || first_index),
            items_count: use_signal(window, cx, || 0_usize),
            on_index_change: use_hook(window, cx, || CopyValue::new(None)),
            is_autoplay_paused: use_signal(window, cx, || false),
            autoplay_progress: use_hook(window, cx, || CopyValue::new(0.0)),
            is_dragging: use_signal(window, cx, || false),
            travel: use_travel_group(window, cx),
        };
        carousel.settings.set(settings);
        carousel.on_index_change.set(self.on_index_change);
        use_reactive_effect(window, cx, self.index, move |held| {
            let Some(held) = held else {
                return;
            };
            let is_shown = *carousel.index.peek() == held;
            if !is_shown {
                carousel.index.set(held);
            }
        });
        let is_hovered = use_signal(window, cx, || false);
        let fresh_focus = cx.focus_handle();
        let focus = use_hook(window, cx, || fresh_focus);
        let has_several_positions = carousel.last_index() > 0;
        let is_on = settings.autoplay && has_several_positions;
        let is_user_playing = !carousel.is_autoplay_paused.get();
        let is_attended = is_hovered.get() || is_keyboard_inside(&focus, window, cx);
        let is_disturbed = is_attended || carousel.is_dragging.get();
        let is_running = is_on && is_user_playing && !is_disturbed;
        let should_advance = is_running && is_page_visible.get();
        use_slide_clock(window, cx, carousel, should_advance);
        let step = move |event: &KeyDownEvent, _: &mut Window, cx: &mut App| {
            let Some(is_next) = step_key_of(event, settings.orientation) else {
                return;
            };
            cx.stop_propagation();
            if is_next {
                carousel.next();
            } else {
                carousel.previous();
            }
        };
        let look = Look::new().group(HOVER_GROUP).relative();
        let root = div()
            .id("carousel")
            .role(Role::Region)
            .when_some(self.aria_label, |root, label| root.aria_label(label))
            .track_focus(&focus)
            .on_key_down(step)
            .on_hover(move |is_over, _, _| is_hovered.set(*is_over))
            .look(cn([look, self.look]))
            .child(div().children(self.children));
        provide(carousel, root)
    }
}

const NAVIGATION_ICON_SIZE: Pixels = px(16.0);

fn low_shadow() -> BoxShadow {
    let fall = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05));
    fall.blur_radius(px(2.0))
}

fn navigation_button_look(always_show: bool) -> Look {
    let look = Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .h_fit()
        .w_fit()
        .rounded_full()
        .p_2()
        .text_color(theme().foreground)
        .shadow_css(&[low_shadow()])
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .active(|look| look.scale(0.97));
    if always_show {
        return look.opacity(1.0).disabled(|look| look.opacity(0.4));
    }
    look.opacity(0.0).group_hover(HOVER_GROUP, |look| {
        look.opacity(1.0).disabled(|look| look.opacity(0.4))
    })
}

fn navigation_layout_of(orientation: Orientation) -> Look {
    let layout = Look::new().absolute().flex().justify_between();
    match orientation {
        Orientation::Horizontal => layout
            .top(relative(0.5))
            .left(relative(-0.125))
            .w(relative(1.25))
            .translate_y(relative(-0.5))
            .px_2(),
        Orientation::Vertical => layout
            .top_2()
            .bottom_2()
            .left(relative(0.5))
            .translate_x(relative(-0.5))
            .flex_col()
            .items_center(),
    }
}

fn previous_icon_of(is_vertical: bool) -> AnyElement {
    if is_vertical {
        return ChevronUpIcon::new()
            .size(NAVIGATION_ICON_SIZE)
            .into_any_element();
    }
    ChevronLeftIcon::new()
        .size(NAVIGATION_ICON_SIZE)
        .into_any_element()
}

fn next_icon_of(is_vertical: bool) -> AnyElement {
    if is_vertical {
        return ChevronDownIcon::new()
            .size(NAVIGATION_ICON_SIZE)
            .into_any_element();
    }
    ChevronRightIcon::new()
        .size(NAVIGATION_ICON_SIZE)
        .into_any_element()
}

pub struct CarouselNavigation {
    key: Key,
    look: Look,
    look_button: Look,
    always_show: bool,
}

component!(CarouselNavigation);
ndekoui_gpui::default_new!(CarouselNavigation);

impl CarouselNavigation {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            look_button: Look::new(),
            always_show: false,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn look_button(mut self, look_button: Look) -> Self {
        self.look_button = look_button;
        self
    }

    pub fn always_show(mut self, always_show: bool) -> Self {
        self.always_show = always_show;
        self
    }
}

fn navigation_button(
    label: &'static str,
    look: Look,
    is_disabled: bool,
    step: impl Fn() + 'static,
    icon: AnyElement,
) -> impl IntoElement {
    div()
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .when(!is_disabled, |button| {
            button.tab_index(0).on_click(move |_, _, _| step())
        })
        .look(look)
        .data("disabled", is_disabled)
        .child(icon)
}

impl RenderOnce for CarouselNavigation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let layout = navigation_layout_of(carousel.settings().orientation);
        let is_vertical = carousel.is_vertical();
        let button_look = cn([navigation_button_look(self.always_show), self.look_button]);
        let previous = navigation_button(
            "Previous slide",
            button_look.clone(),
            !carousel.can_go_previous(),
            move || carousel.previous(),
            previous_icon_of(is_vertical),
        );
        let next = navigation_button(
            "Next slide",
            button_look,
            !carousel.can_go_next(),
            move || carousel.next(),
            next_icon_of(is_vertical),
        );
        div()
            .look(cn([layout, self.look]))
            .child(previous)
            .child(next)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselIndicatorVariant {
    #[default]
    Dots,
    Travel,
}

fn positions_of(items_count: usize, last_index: usize) -> usize {
    if items_count == 0 {
        return 0;
    }
    last_index + 1
}

fn indicator_layout_of(orientation: Orientation) -> Look {
    let layout = Look::new()
        .absolute()
        .z(10)
        .flex()
        .items_center()
        .justify_center();
    match orientation {
        Orientation::Horizontal => layout.bottom_0().w_full(),
        Orientation::Vertical => layout.top_0().bottom_0().right_0(),
    }
}

fn indicator_row_of(orientation: Orientation) -> Look {
    let row = Look::new().flex().gap_2();
    match orientation {
        Orientation::Horizontal => row,
        Orientation::Vertical => row.flex_col(),
    }
}

pub struct CarouselIndicator {
    key: Key,
    look: Look,
    look_button: Look,
    variant: CarouselIndicatorVariant,
}

component!(CarouselIndicator);
ndekoui_gpui::default_new!(CarouselIndicator);

impl CarouselIndicator {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            look_button: Look::new(),
            variant: CarouselIndicatorVariant::default(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn look_button(mut self, look_button: Look) -> Self {
        self.look_button = look_button;
        self
    }

    pub fn variant(mut self, variant: CarouselIndicatorVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for CarouselIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let orientation = carousel.settings().orientation;
        let positions = positions_of(carousel.items_count(), carousel.last_index());
        let mut buttons = Vec::new();
        for position in 0..positions {
            let button = IndicatorButton {
                key: Key::here().named(position),
                position,
                look: self.look_button.clone(),
                variant: self.variant,
            };
            buttons.push(button);
        }
        let row = div().look(indicator_row_of(orientation)).children(buttons);
        div()
            .look(cn([indicator_layout_of(orientation), self.look]))
            .child(row)
    }
}

struct IndicatorButton {
    key: Key,
    position: usize,
    look: Look,
    variant: CarouselIndicatorVariant,
}

component!(IndicatorButton);

impl RenderOnce for IndicatorButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let position = self.position;
        let is_active = carousel.index() == position;
        let is_travel = self.variant == CarouselIndicatorVariant::Travel;
        let shows_travelling_dot = is_travel && is_active;
        let is_strong = is_active && !is_travel;
        let mut tone = theme().foreground.opacity(0.2);
        if is_strong {
            tone = theme().foreground;
        }
        let look = Look::new()
            .relative()
            .size_2()
            .rounded_full()
            .bg(tone)
            .focus_visible(|look| look.outline(px(1.0), theme().ring.opacity(0.5)))
            .transition(Moves::OPACITY, 300, Curve::Default);
        let number = position + 1;
        let dot = shows_travelling_dot.then(|| TravellingDot { key: Key::here() });
        div()
            .id("indicator")
            .role(Role::Button)
            .aria_label(format!("Go to slide {number}"))
            .aria_selected(is_active)
            .tab_index(0)
            .on_click(move |_, _, _| carousel.set_index(position))
            .look(cn([look, self.look]))
            .children(dot)
    }
}

struct TravellingDot {
    key: Key,
}

component!(TravellingDot);

impl RenderOnce for TravellingDot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let group = carousel.travel.part(INDICATOR_PART);
        let dot = use_travel(window, cx, group, TRAVEL_TRANSITION);
        let look = Look::new()
            .absolute()
            .inset_0()
            .rounded_full()
            .bg(theme().foreground);
        div().look(cn([look, dot.look()])).carried(dot)
    }
}

fn position_shift_of(index: usize, last_index: usize) -> f32 {
    let positions = last_index + 1;
    let shown = index + 1;
    let reached = shown as f32 / positions as f32;
    reached - 1.0
}

pub struct CarouselProgress {
    key: Key,
    look: Look,
    look_bar: Look,
}

component!(CarouselProgress);
ndekoui_gpui::default_new!(CarouselProgress);

impl CarouselProgress {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            look_bar: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn look_bar(mut self, look_bar: Look) -> Self {
        self.look_bar = look_bar;
        self
    }
}

impl RenderOnce for CarouselProgress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let index = carousel.index();
        let last_index = carousel.last_index();
        let shift = position_shift_of(index, last_index);
        let track = Look::new()
            .relative()
            .h_1()
            .w_full()
            .overflow_hidden()
            .rounded_full()
            .bg(theme().foreground.opacity(0.1));
        let bar = Look::new()
            .absolute()
            .inset_0()
            .rounded_full()
            .bg(theme().foreground)
            .translate_x(relative(shift))
            .transition(Moves::MOVE, 300, Curve::OutStrong);
        div()
            .id("progress")
            .role(Role::ProgressIndicator)
            .aria_label("Slide position")
            .aria_min_numeric_value(1.0)
            .aria_max_numeric_value((last_index + 1) as f64)
            .aria_numeric_value((index + 1) as f64)
            .look(cn([track, self.look]))
            .child(div().look(cn([bar, self.look_bar])))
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

fn autoplay_toggle_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size_8()
        .rounded_full()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .text_color(theme().foreground)
        .shadow_css(&[low_shadow()])
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
        .active(|look| look.scale(0.97))
}

fn autoplay_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Play slideshow";
    }
    "Pause slideshow"
}

fn autoplay_icon_of(is_paused: bool) -> AnyElement {
    let look = Look::new().size_3p5();
    if is_paused {
        return PlayIcon::new().look(look).into_any_element();
    }
    PauseIcon::new().look(look).into_any_element()
}

pub struct CarouselAutoplayToggle {
    key: Key,
    look: Look,
}

component!(CarouselAutoplayToggle);
ndekoui_gpui::default_new!(CarouselAutoplayToggle);

impl CarouselAutoplayToggle {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

fn key_of_paused(is_paused: &bool) -> bool {
    *is_paused
}

impl RenderOnce for CarouselAutoplayToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let is_autoplay_paused = carousel.is_autoplay_paused;
        let is_paused = is_autoplay_paused.get();
        let swap = use_swap(window, cx, &is_paused, key_of_paused);
        if !carousel.settings().autoplay {
            return div().into_any_element();
        }
        let mut icons = Vec::new();
        for row in swap.rows() {
            let icon = AutoplayIcon {
                key: Key::here().named(usize::from(row.key)),
                is_paused: row.item,
                presence: row.presence,
            };
            icons.push(icon);
        }
        let ring = TimerRing::new()
            .size(TimerRingSize::Around)
            .share(carousel.autoplay_progress());
        div()
            .id("autoplay")
            .role(Role::Button)
            .aria_label(autoplay_label_of(is_paused))
            .tab_index(0)
            .on_click(move |_, _, _| is_autoplay_paused.toggle())
            .look(cn([autoplay_toggle_look(), self.look]))
            .child(ring)
            .children(icons)
            .into_any_element()
    }
}

struct AutoplayIcon {
    key: Key,
    is_paused: bool,
    presence: PresenceRow,
}

component!(AutoplayIcon);

impl RenderOnce for AutoplayIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_row_presence(window, cx, self.presence, SWAP_MOTION);
        div()
            .look(presence.look())
            .child(autoplay_icon_of(self.is_paused))
            .carried(presence)
    }
}

/// The browser's own smooth scroll, near enough.
const REVEAL: Transition = Transition::tween(0.35, CubicBezier::new(0.4, 0.0, 0.2, 1.0));

#[derive(Clone, Copy, PartialEq)]
struct Reveal {
    from: Pixels,
    to: Pixels,
    started_at: f64,
}

/// The offset that brings an item into view, or nothing when it is there already.
fn revealing_offset_of(
    scroll: &ScrollHandle,
    index: usize,
    axis: Axis,
) -> Option<(Pixels, Pixels)> {
    let item = scroll.bounds_for_item(index)?;
    let view = scroll.bounds();
    let offset = scroll.offset().along(axis);
    let view_start = view.origin.along(axis);
    let view_end = view_start + view.size.along(axis);
    let item_start = item.origin.along(axis);
    let item_end = item_start + item.size.along(axis);
    let is_before = item_start + offset < view_start;
    if is_before {
        return Some((offset, view_start - item_start));
    }
    let is_after = item_end + offset > view_end;
    if is_after {
        return Some((offset, view_end - item_end));
    }
    None
}

fn scroll_along(scroll: &ScrollHandle, axis: Axis, value: Pixels) {
    let offset = scroll.offset();
    let moved = offset.apply_along(axis, |_| value);
    scroll.set_offset(moved);
}

/// Scrolls the list until the item of `index` is in view, each time the index changes.
#[track_caller]
fn use_reveal_item(
    window: &mut Window,
    cx: &mut App,
    scroll: &ScrollHandle,
    index: usize,
    axis: Axis,
) {
    let should_reduce_motion = prefers_reduced_motion(cx);
    let shown = use_hook(window, cx, || CopyValue::new(None::<usize>));
    let reveal = use_hook(window, cx, || CopyValue::new(None::<Reveal>));
    let is_laid_out = scroll.bounds_for_item(index).is_some();
    let has_moved = *shown.peek() != Some(index);
    if has_moved && is_laid_out {
        shown.set(Some(index));
        let target = revealing_offset_of(scroll, index, axis);
        let started_at = now_ms();
        let next = target.map(|(from, to)| Reveal {
            from,
            to,
            started_at,
        });
        reveal.set(next);
    }
    if !is_laid_out {
        window.request_animation_frame();
    }
    let Some(moving) = reveal.get() else {
        return;
    };
    let course = Course::new(&REVEAL);
    let elapsed = now_ms() - moving.started_at;
    let is_over = should_reduce_motion || course.is_over(elapsed);
    if is_over {
        scroll_along(scroll, axis, moving.to);
        reveal.set(None);
        return;
    }
    let share = course.share(elapsed) as f32;
    let travelled = (moving.to - moving.from) * share;
    scroll_along(scroll, axis, moving.from + travelled);
    window.request_animation_frame();
}

pub struct CarouselThumbnails {
    key: Key,
    look: Look,
    aria_label: SharedString,
    children: Vec<AnyElement>,
}

component!(CarouselThumbnails);
ndekoui_gpui::default_new!(CarouselThumbnails);

impl CarouselThumbnails {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            aria_label: SharedString::from("Slides"),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = aria_label.into();
        self
    }
}

impl ParentElement for CarouselThumbnails {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CarouselThumbnails {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let scroll = use_hook(window, cx, ScrollHandle::new);
        let is_vertical = carousel.is_vertical();
        let has_children = !self.children.is_empty();
        let mut axis = Axis::Horizontal;
        if is_vertical {
            axis = Axis::Vertical;
        }
        if has_children {
            use_reveal_item(window, cx, &scroll, carousel.index(), axis);
        }
        let mut look = Look::new().relative().flex().gap_2().p_1();
        if is_vertical {
            look = look.flex_col().overflow_y_scroll();
        } else {
            look = look.overflow_x_scroll();
        }
        div()
            .id("thumbnails")
            .role(Role::Group)
            .aria_label(self.aria_label)
            .track_scroll(&scroll)
            .look(cn([look, self.look]))
            .children(self.children)
    }
}

fn thumbnail_look() -> Look {
    Look::new()
        .relative()
        .size(px(56.0))
        .flex_shrink_0()
        .cursor_pointer()
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .opacity(0.6)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .hover(|look| look.opacity(1.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("active=true", |look| look.opacity(1.0))
}

pub struct CarouselThumbnail {
    key: Key,
    index: usize,
    look: Look,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
}

component!(CarouselThumbnail);
ndekoui_gpui::default_new!(CarouselThumbnail);

impl CarouselThumbnail {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            look: Look::new(),
            aria_label: None,
            children: Vec::new(),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }
}

impl ParentElement for CarouselThumbnail {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CarouselThumbnail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let index = self.index;
        let is_active = carousel.index() == index;
        let number = index + 1;
        let fallback = || SharedString::from(format!("Go to slide {number}"));
        let label = self.aria_label.unwrap_or_else(fallback);
        let ring = is_active.then(|| ThumbnailRing { key: Key::here() });
        div()
            .id(("thumbnail", index))
            .role(Role::Button)
            .aria_label(label)
            .aria_selected(is_active)
            .tab_index(0)
            .on_click(move |_, _, _| carousel.set_index(index))
            .look(cn([thumbnail_look(), self.look]))
            .data("active=true", is_active)
            .children(self.children)
            .children(ring)
    }
}

struct ThumbnailRing {
    key: Key,
}

component!(ThumbnailRing);

impl RenderOnce for ThumbnailRing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let group = carousel.travel.part(THUMBNAIL_PART);
        let ring = use_travel(window, cx, group, TRAVEL_TRANSITION);
        let look = Look::new()
            .absolute()
            .inset_0()
            .rounded(theme().radius_lg)
            .border_2()
            .border_color(theme().primary);
        div().look(cn([look, ring.look()])).carried(ring)
    }
}

const DEFAULT_TRANSITION: Transition = Transition::Spring(SpringOptions::physical(90.0, 18.0, 1.0));

const DRAG_THRESHOLD: f64 = 10.0;

const DRAG_LIMITS: DragLimits = DragLimits::Sides(BoxSides {
    top: Some(0.0),
    left: Some(0.0),
    bottom: Some(0.0),
    right: Some(0.0),
});

const HALF: f32 = 0.5;

struct TrackPlace {
    index: usize,
    last_index: usize,
    items_count: usize,
    visible_items: usize,
    slides_per_view: Option<f64>,
}

/// How far the track has gone, in shares of its own length.
fn offset_of(place: &TrackPlace) -> f64 {
    let Some(slides_per_view) = place.slides_per_view else {
        let visible_items = place.visible_items.max(1);
        return place.index as f64 / visible_items as f64;
    };
    let contained_index = place.index.min(place.last_index);
    let hidden_items = place.items_count as f64 - slides_per_view;
    let furthest_start = hidden_items.max(0.0);
    let start = furthest_start.min(contained_index as f64);
    start / slides_per_view
}

/// The slides that are at least half inside the track, before it moves.
fn visible_count_of(slides: &[Bounds<Pixels>], track: Bounds<Pixels>, axis: Axis) -> usize {
    let mut count = 0;
    let first_start = slides.first().map(|slide| slide.origin.along(axis));
    let Some(first_start) = first_start else {
        return count;
    };
    let track_length = track.size.along(axis);
    for slide in slides {
        let length = slide.size.along(axis);
        let start = slide.origin.along(axis) - first_start;
        let shown = (track_length - start).min(length);
        let is_seen = shown >= length * HALF;
        if is_seen {
            count += 1;
        }
    }
    count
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

pub struct CarouselContent {
    key: Key,
    look: Look,
    transition: Transition,
    children: Vec<AnyElement>,
}

component!(CarouselContent);
ndekoui_gpui::default_new!(CarouselContent);

impl CarouselContent {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            transition: DEFAULT_TRANSITION,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = transition;
        self
    }
}

impl ParentElement for CarouselContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CarouselContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let should_reduce_motion = prefers_reduced_motion(cx);
        let visible_items = use_signal(window, cx, || 1_usize);
        let track_box = use_box(window, cx);
        let settings = carousel.settings();
        let orientation = settings.orientation;
        let direction = drag_direction_of(settings.disable_drag, orientation);
        let is_dragging = carousel.is_dragging;
        let end_drag = move |info: PanInfo| {
            is_dragging.set(false);
            let offset = drag_offset_of(&info, orientation);
            if offset <= -DRAG_THRESHOLD {
                carousel.next();
                return;
            }
            if offset >= DRAG_THRESHOLD {
                carousel.previous();
            }
        };
        let options = DragOptions {
            limits: DRAG_LIMITS,
            has_momentum: false,
            on_start: Some(Callback::new(move |_: PanInfo| is_dragging.set(true))),
            on_end: Some(Callback::new(end_drag)),
            ..DragOptions::new(direction)
        };
        let drag = use_drag(window, cx, options);
        let offset = offset_of(&TrackPlace {
            index: carousel.index(),
            last_index: carousel.last_index(),
            items_count: carousel.items_count(),
            visible_items: visible_items.get(),
            slides_per_view: settings.slides_per_view,
        });
        let mut transition = self.transition;
        if should_reduce_motion {
            transition = Transition::Instant;
        }
        let travelled = use_moving_value(window, cx, offset, &transition, 0.0) as f32;
        let mut axis = Axis::Horizontal;
        if carousel.is_vertical() {
            axis = Axis::Vertical;
        }
        let slides_count = self.children.len();
        let count_slides = move |slides: Vec<Bounds<Pixels>>, window: &mut Window, _: &mut App| {
            let Some(track) = track_box.get() else {
                return;
            };
            let count = visible_count_of(&slides[..slides_count], track, axis);
            let has_changed = *visible_items.peek() != count;
            if has_changed {
                visible_items.set(count);
                window.request_animation_frame();
            }
        };
        let mut look = Look::new().relative().flex();
        if carousel.is_vertical() {
            look = look.flex_col().translate_y(relative(-travelled));
        } else {
            look = look.items_center().translate_x(relative(-travelled));
        }
        if direction.is_some() {
            look = look.cursor_grab().active(|look| look.cursor_grabbing());
        }
        let slides = div()
            .on_children_prepainted(count_slides)
            .look(cn([look, self.look]))
            .children(self.children)
            .child(track_box.probe())
            .carried(drag);
        // The slides are cut here and not on the carousel: its arrows stand outside.
        div().overflow_hidden().child(slides)
    }
}

fn item_look(orientation: Orientation, slides_per_view: Option<f64>) -> Look {
    let mut look = Look::new()
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .flex_grow_0()
        .overflow_hidden();
    if orientation == Orientation::Vertical {
        look = look.min_h_0();
    }
    if let Some(slides_per_view) = slides_per_view {
        let share = 1.0 / slides_per_view;
        look = look.flex_basis(relative(share as f32));
    }
    look
}

pub struct CarouselItem {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(CarouselItem);
ndekoui_gpui::default_new!(CarouselItem);

impl CarouselItem {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for CarouselItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CarouselItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let carousel = use_carousel(window, cx);
        let items_count = carousel.items_count;
        use_hook(window, cx, || items_count.with_mut(|count| *count += 1));
        use_drop(window, cx, move || {
            if let Ok(mut count) = items_count.try_write() {
                *count = count.saturating_sub(1);
            }
        });
        let settings = carousel.settings();
        let look = item_look(settings.orientation, settings.slides_per_view);
        div().look(cn([look, self.look])).children(self.children)
    }
}
