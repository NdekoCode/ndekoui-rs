use leptos::context::Provider;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::{
    ElementNode, InViewOptions, ScrollBoost, use_frame_loop, use_in_view_within, use_measured_size,
    use_scroll, wrap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

/// The way a row runs at rest.
#[allow(dead_code, reason = "an app runs its rows one way or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollVelocityDirection {
    #[default]
    Left,
    Right,
}

const MS_PER_SECOND: f64 = 1000.0;

/// How far a row leans for each boost, in degrees.
const LEAN_PER_BOOST: f64 = 2.0;

const MAX_LEAN: f64 = 6.0;

const FIRST_COPY_COUNT: usize = 3;

const MAX_COPIES: f64 = 24.0;

const FADE_CLASS: &str = "mask-x-from-85%";

const COPY_CLASS: &str = "flex shrink-0 items-center";

/// What a `ScrollVelocity` hands its rows.
#[derive(Clone, Copy)]
struct ScrollVelocityContext {
    boost: RwSignal<f64>,
    is_running: Signal<bool>,
    reverse_on_scroll_up: bool,
    lean: bool,
}

fn sign_of(direction: ScrollVelocityDirection) -> f64 {
    match direction {
        ScrollVelocityDirection::Left => -1.0,
        ScrollVelocityDirection::Right => 1.0,
    }
}

/// The way a row runs under `boost`. One that reverses keeps its way when
/// the scroll stops.
fn next_sign_of(boost: f64, base_sign: f64, current: f64, reverses: bool) -> f64 {
    if !reverses {
        return base_sign;
    }
    if boost < 0.0 {
        return -base_sign;
    }
    if boost > 0.0 {
        return base_sign;
    }
    current
}

/// Enough copies to cover the row twice over the width of one copy, so
/// neither edge ever shows a gap.
fn copy_count_of(row_width: f64, copy_width: f64) -> usize {
    if copy_width <= 0.0 {
        return FIRST_COPY_COUNT;
    }
    let covering = row_width / copy_width;
    let with_spares = covering.ceil() + 2.0;
    with_spares.min(MAX_COPIES) as usize
}

/// How far a row leans against the way it runs, in degrees.
fn lean_of(boost: f64, sign: f64) -> f64 {
    let raw = boost.abs() * LEAN_PER_BOOST;
    let held = raw.min(MAX_LEAN);
    held * -sign
}

fn padding_of(gap: f64) -> String {
    if gap == 0.0 {
        return "padding-inline-end:0".to_string();
    }
    format!("padding-inline-end:{gap}px")
}

/// Rows of content that run without end, faster while the page scrolls.
/// They rest out of view, and stay still under reduced motion.
#[component]
pub fn ScrollVelocity(
    /// The `ScrollVelocityRow`s.
    children: Children,
    /// The scrolling area to follow, instead of the page.
    #[prop(optional)]
    container_ref: Option<NodeRef<Div>>,
    /// Turns the rows around while the page scrolls up.
    #[prop(default = true)]
    reverse_on_scroll_up: bool,
    /// Leans the rows against the way they run, with the speed.
    #[prop(default = true)]
    lean: bool,
    /// Fades the rows out at both ends.
    #[prop(default = true)]
    fade: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let root = ElementNode::new();
    let is_in_view = use_in_view_within(root, InViewOptions::default());
    let should_reduce_motion = use_prefers_reduced_motion();
    let scroll_top = use_scroll(container_ref).y();
    let is_running = Signal::derive(move || is_in_view.get() && !should_reduce_motion.get());
    let boost = RwSignal::new(0.0_f64);
    let scroll_boost = StoredValue::new(ScrollBoost::default());
    use_frame_loop(is_running, move |now, _| {
        let top = scroll_top.get_untracked();
        let advanced = scroll_boost.try_update_value(|boost| boost.advance(top, now));
        boost.set(advanced.unwrap_or_default());
    });
    let context = ScrollVelocityContext {
        boost,
        is_running,
        reverse_on_scroll_up,
        lean,
    };
    let mut fade_class = "";
    if fade {
        fade_class = FADE_CLASS;
    }
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["flex flex-col overflow-hidden", fade_class, &caller_class])
    };

    view! {
        <div node_ref=root class=root_class>
            <Provider value=context>{children()}</Provider>
        </div>
    }
}

/// One row of a `ScrollVelocity`. Its content repeats as often as the row
/// needs; only one copy reaches screen readers and the keyboard.
#[component]
pub fn ScrollVelocityRow(
    children: ChildrenFn,
    /// How fast the row runs at rest, in pixels per second.
    #[prop(default = 40.0)]
    speed: f64,
    #[prop(optional)] direction: ScrollVelocityDirection,
    /// The space after each copy, in pixels.
    #[prop(default = 32.0)]
    gap: f64,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let context = expect_context::<ScrollVelocityContext>();
    let ScrollVelocityContext {
        boost,
        is_running,
        reverse_on_scroll_up,
        lean,
    } = context;
    let row = use_measured_size();
    let copy = use_measured_size();
    let base_sign = sign_of(direction);
    let sign = StoredValue::new(base_sign);
    let offset = RwSignal::new(0.0_f64);
    let tilt = RwSignal::new(0.0_f64);
    let copy_width = Memo::new(move |_| {
        let width = copy.size().map(|size| size.width);
        width.unwrap_or_default()
    });
    let copy_count = Memo::new(move |_| {
        let row_width = row.size().map(|size| size.width);
        copy_count_of(row_width.unwrap_or_default(), copy_width.get())
    });
    use_frame_loop(is_running, move |_, delta| {
        let current_boost = boost.get_untracked();
        let current_sign = sign.get_value();
        let next_sign = next_sign_of(current_boost, base_sign, current_sign, reverse_on_scroll_up);
        sign.set_value(next_sign);
        let width = copy_width.get_untracked();
        if width <= 0.0 {
            return;
        }
        let seconds = delta / MS_PER_SECOND;
        let multiplier = 1.0 + current_boost.abs();
        let distance = speed * seconds * multiplier;
        let travelled = offset.get_untracked() + next_sign * distance;
        offset.set(wrap(-width, 0.0, travelled));
        if lean {
            tilt.set(lean_of(current_boost, next_sign));
        }
    });
    // The track starts one copy to the left, so the readable copy sits at
    // the left edge at rest.
    let track_style = move || {
        let shifted = offset.get() - copy_width.get();
        let lean = tilt.get();
        format!("transform:translateX({shifted}px) skewX({lean}deg)")
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["flex overflow-hidden", &caller_class])
    };
    let content = StoredValue::new(children);
    let repeated_copy = move || {
        view! {
            <div aria-hidden="true" inert=true class=COPY_CLASS style=padding_of(gap)>
                {content.with_value(|content| content())}
            </div>
        }
    };

    view! {
        <div node_ref=row.node() class=root_class>
            <div class="flex w-max shrink-0 whitespace-nowrap" style=track_style>
                {repeated_copy()}
                <div node_ref=copy.node() class=COPY_CLASS style=padding_of(gap)>
                    {content.with_value(|content| content())}
                </div>
                <For
                    each=move || 2..copy_count.get()
                    key=|index| *index
                    children=move |_| repeated_copy()
                />
            </div>
        </div>
    }
}
