use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::{
    ElementNode, InViewOptions, ScrollBoost, use_frame_loop, use_in_view_within, use_measured_size,
    use_scroll, wrap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

/// The way the text runs at rest.
#[allow(dead_code, reason = "an app runs its text one way or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollTextMarqueeDirection {
    #[default]
    Left,
    Right,
}

const MS_PER_SECOND: f64 = 1000.0;

const ROOT_CLASS: &str =
    "flex overflow-hidden text-5xl leading-tight font-semibold whitespace-nowrap sm:text-7xl";

const COPY_CLASS: &str = "shrink-0 pr-[0.4em]";

fn sign_of(direction: ScrollTextMarqueeDirection) -> f64 {
    match direction {
        ScrollTextMarqueeDirection::Left => -1.0,
        ScrollTextMarqueeDirection::Right => 1.0,
    }
}

/// The way the text runs under `boost`. A bidirectional one turns with the
/// scroll and keeps its way when the scroll stops.
fn next_sign_of(boost: f64, base_sign: f64, current: f64, bidirectional: bool) -> f64 {
    if !bidirectional {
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

fn translate_of(offset: f64, copy_width: f64) -> String {
    if copy_width == 0.0 {
        return "translateX(0px)".to_string();
    }
    let wrapped_offset = wrap(-copy_width, 0.0, offset);
    format!("translateX({wrapped_offset}px)")
}

/// A line of large text that runs without end, faster while the page
/// scrolls. It rests out of view, and stays still under reduced motion.
#[component]
pub fn ScrollTextMarquee(
    children: ChildrenFn,
    /// How fast the text runs at rest, in pixels per second.
    #[prop(default = 60.0)]
    speed: f64,
    #[prop(optional)] direction: ScrollTextMarqueeDirection,
    /// Turns the text around while the page scrolls up.
    #[prop(optional)]
    bidirectional: bool,
    /// How many copies of the text follow each other.
    #[prop(default = 4)]
    repeat: usize,
    /// The scrolling area to follow, instead of the page.
    #[prop(optional)]
    container_ref: Option<NodeRef<Div>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let root = ElementNode::new();
    let copy = use_measured_size();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_in_view = use_in_view_within(root, InViewOptions::default());
    let scroll_top = use_scroll(container_ref).y();
    let base_sign = sign_of(direction);
    let sign = StoredValue::new(base_sign);
    let boost = StoredValue::new(ScrollBoost::default());
    let offset = RwSignal::new(0.0_f64);
    let is_moving = Signal::derive(move || is_in_view.get() && !should_reduce_motion.get());
    use_frame_loop(is_moving, move |now, delta| {
        let top = scroll_top.get_untracked();
        let advanced = boost.try_update_value(|boost| boost.advance(top, now));
        let current_boost = advanced.unwrap_or_default();
        let next_sign = next_sign_of(current_boost, base_sign, sign.get_value(), bidirectional);
        sign.set_value(next_sign);
        let seconds = delta / MS_PER_SECOND;
        let distance_at_rest = speed * seconds;
        let multiplier = 1.0 + current_boost.abs();
        let distance = distance_at_rest * multiplier;
        offset.update(|offset| *offset += next_sign * distance);
    });
    let track_style = move || {
        let copy_width = copy.size().map(|size| size.width);
        let transform = translate_of(offset.get(), copy_width.unwrap_or_default());
        format!("transform:{transform}")
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };

    view! {
        <div node_ref=root class=root_class>
            <div class="flex w-max" style=track_style>
                <span node_ref=copy.node() class=COPY_CLASS>
                    {children()}
                </span>
                {(1..repeat)
                    .map(|_| {
                        view! {
                            <span aria-hidden="true" class=COPY_CLASS>
                                {children()}
                            </span>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
