use leptos::ev::FocusEvent;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{DomRect, Element, HtmlElement, ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::motion::{
    BothNodes, ElementNode, offset_transform, scale_transform, use_measured_size, use_scroll,
    use_scroll_progress,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

/// The space left before a card the focus brings into view, in pixels.
const FOCUS_INSET: f64 = 24.0;

const FRAME_CLASS: &str = "sticky top-0 flex h-svh flex-col justify-center gap-6";

const FRAME_REDUCED_CLASS: &str = "motion-reduce:static motion-reduce:h-auto motion-reduce:py-8";

/// 1 when lines read left to right, and -1 the other way.
fn direction_sign_of(element: &Element) -> f64 {
    let style = window().get_computed_style(element);
    let Ok(Some(style)) = style else {
        return 1.0;
    };
    let direction = style.get_property_value("direction");
    let is_right_to_left = direction.is_ok_and(|direction| direction == "rtl");
    if is_right_to_left {
        return -1.0;
    }
    1.0
}

fn start_gap_of(card: &DomRect, viewport: &DomRect, sign: f64) -> f64 {
    if sign < 0.0 {
        return viewport.right() - card.right();
    }
    card.left() - viewport.left()
}

fn viewport_height_of(container: Option<&Element>) -> f64 {
    if let Some(container) = container {
        return f64::from(container.client_height());
    }
    let height = window().inner_height().ok();
    let pixels = height.and_then(|height| height.as_f64());
    pixels.unwrap_or_default()
}

/// Scrolls the container, or the page without one, down by `distance`.
fn scroll_down_by(container: Option<&Element>, distance: f64) {
    let options = ScrollToOptions::new();
    options.set_top(distance);
    options.set_behavior(ScrollBehavior::Instant);
    if let Some(container) = container {
        container.scroll_by_with_scroll_to_options(&options);
        return;
    }
    window().scroll_by_with_scroll_to_options(&options);
}

/// A row that stays in view while the page scrolls down, and slides
/// sideways with it from its first item to its last. Under reduced motion
/// it is a row to scroll by hand.
#[component]
pub fn HorizontalScroll(
    children: Children,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The class of the frame that stays, which takes its height.
    #[prop(into, optional)]
    frame_class: MaybeProp<String>,
    /// The class of the row that slides.
    #[prop(into, optional)]
    track_class: MaybeProp<String>,
    /// The scrolling area to follow, instead of the page.
    #[prop(optional)]
    container_ref: Option<NodeRef<Div>>,
    /// Draws how far the row has gone under it.
    #[prop(optional)]
    show_progress: bool,
    /// The name of the section for screen readers.
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
) -> impl IntoView {
    let section = ElementNode::new();
    let viewport = NodeRef::<Div>::new();
    let viewport_box = use_measured_size();
    let track_box = use_measured_size();
    let should_reduce_motion = use_prefers_reduced_motion();
    let pinned_progress = use_scroll_progress(section, container_ref, ["start start", "end end"]);
    let row_progress = use_scroll(Some(viewport)).x_progress();
    let distance = RwSignal::new(0.0_f64);
    let direction_sign = RwSignal::new(1.0_f64);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = viewport.get() else {
            return;
        };
        let Some(viewport_size) = viewport_box.size() else {
            return;
        };
        let Some(track_size) = track_box.size() else {
            return;
        };
        let overflow = track_size.width.round() - viewport_size.width.round();
        distance.set(overflow.max(0.0));
        direction_sign.set(direction_sign_of(&element));
    });
    let travel = move || pinned_progress.get() * distance.get();
    let track_style = move || {
        let mut offset = 0.0;
        if !should_reduce_motion.get() {
            offset = -travel() * direction_sign.get();
        }
        let transform = offset_transform("translateX", offset);
        format!("transform:{transform}")
    };
    let progress = move || {
        if should_reduce_motion.get() {
            return row_progress.get();
        }
        pinned_progress.get()
    };
    let progress_style = move || {
        let transform = scale_transform("scaleX", progress());
        format!("transform:{transform}")
    };
    let spacer_style = move || {
        let height = distance.get();
        format!("height:{height}px")
    };
    // The track is clipped, not scrolled, so the browser cannot bring a
    // focused card into view by itself: the page scrolls by the distance
    // that moves the card in.
    let reveal_focused_element = move |event: FocusEvent| {
        if should_reduce_motion.get_untracked() {
            return;
        }
        let Some(viewport) = viewport.get_untracked() else {
            return;
        };
        let section = untrack(move || section.get());
        let section = section.and_then(|section| section.dyn_into::<HtmlElement>().ok());
        let Some(section) = section else {
            return;
        };
        let focused = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok());
        let Some(focused) = focused else {
            return;
        };
        let card_rect = focused.get_bounding_client_rect();
        let viewport_rect = viewport.get_bounding_client_rect();
        let starts_before = card_rect.left() < viewport_rect.left();
        let ends_after = card_rect.right() > viewport_rect.right();
        let is_fully_visible = !starts_before && !ends_after;
        let total_travel = distance.get_untracked();
        let is_still = total_travel == 0.0;
        if is_fully_visible || is_still {
            return;
        }
        let current_travel = untrack(travel);
        let sign = direction_sign.get_untracked();
        let start_gap = start_gap_of(&card_rect, &viewport_rect, sign);
        let shift = start_gap - FOCUS_INSET;
        let unclamped_travel = current_travel + shift;
        let wanted_travel = unclamped_travel.clamp(0.0, total_travel);
        let container = container_ref.and_then(|container| container.get_untracked());
        let container = container.map(Element::from);
        let viewport_height = viewport_height_of(container.as_ref());
        let section_height = f64::from(section.offset_height());
        let scroll_range = section_height - viewport_height;
        let pixels_per_travel = scroll_range / total_travel;
        let travel_delta = wanted_travel - current_travel;
        scroll_down_by(container.as_ref(), travel_delta * pixels_per_travel);
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative", &caller_class])
    };
    let frame_classes = move || {
        let caller_class = frame_class.get().unwrap_or_default();
        cn(&[FRAME_CLASS, FRAME_REDUCED_CLASS, &caller_class])
    };
    let track_classes = move || {
        let caller_class = track_class.get().unwrap_or_default();
        cn(&["flex w-max gap-4 px-6", &caller_class])
    };
    let progress_bar = show_progress.then(|| {
        view! {
            <div
                aria-hidden="true"
                class="bg-foreground/10 mx-6 h-0.5 overflow-clip rounded-full"
            >
                <div
                    style=progress_style
                    class="bg-primary h-full origin-left rtl:origin-right"
                ></div>
            </div>
        }
    });

    view! {
        <section node_ref=section aria-label=move || aria_label.get() class=root_class>
            <div class=frame_classes>
                <div
                    node_ref=BothNodes(viewport_box.node(), viewport)
                    on:focusin=reveal_focused_element
                    class="overflow-clip motion-reduce:overflow-x-auto"
                >
                    <div node_ref=track_box.node() style=track_style class=track_classes>
                        {children()}
                    </div>
                </div>
                {progress_bar}
            </div>
            <div aria-hidden="true" style=spacer_style class="motion-reduce:hidden"></div>
        </section>
    }
}
