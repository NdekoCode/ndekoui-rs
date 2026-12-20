use leptos::context::Provider;
use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::{SpringOptions, SpringValue, use_spring_follow};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

/// Where the slider starts, in percent of the width.
const FIRST_POSITION: f64 = 50.0;

/// The slider sticks to the pointer when `spring_options` is not given.
const DEFAULT_SPRING_OPTIONS: SpringOptions = SpringOptions::timed(0.0, 0.0);

const ROOT_CLASS: &str = "relative overflow-hidden select-none";

const IMAGE_CLASS: &str = "absolute inset-0 h-full w-full object-cover";

const SLIDER_CLASS: &str = "absolute top-0 bottom-0 w-1 cursor-ew-resize";

/// Where the slider of the comparison is, from 0 to 100.
#[derive(Clone, Copy)]
struct ImageComparisonContext {
    position: SpringValue,
}

fn hover_cursor_of(enable_hover: bool) -> &'static str {
    if enable_hover {
        return "cursor-ew-resize";
    }
    ""
}

/// Two images over each other, split by a slider that follows the pointer:
/// while it is pressed, or as it hovers with `enable_hover`.
#[component]
pub fn ImageComparison(
    /// The two images and the slider.
    children: Children,
    /// Classes of the comparison.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the slider follows the pointer without a press.
    #[prop(into, optional)]
    enable_hover: Signal<bool>,
    /// The spring the slider follows the pointer on.
    #[prop(default = DEFAULT_SPRING_OPTIONS)]
    spring_options: SpringOptions,
) -> impl IntoView {
    let root = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_dragging = StoredValue::new(false);
    let position = use_spring_follow(FIRST_POSITION, spring_options);
    let follow = move |client_x: f64| {
        let is_following = is_dragging.get_value() || enable_hover.get_untracked();
        if !is_following {
            return;
        }
        let Some(root) = root.get_untracked() else {
            return;
        };
        let bounds = root.get_bounding_client_rect();
        let x = client_x - bounds.left();
        let share = x / bounds.width();
        let percentage = share * 100.0;
        let contained = percentage.clamp(0.0, 100.0);
        if should_reduce_motion.get_untracked() {
            position.jump(contained);
            return;
        }
        position.aim(contained);
    };
    let set_dragging = move |value: bool| {
        if !enable_hover.get_untracked() {
            is_dragging.set_value(value);
        }
    };
    let follow_touch = move |event: ev::TouchEvent| {
        let touches = event.touches();
        if let Some(touch) = touches.item(0) {
            follow(f64::from(touch.client_x()));
        }
    };
    let root_class = move || {
        let cursor = hover_cursor_of(enable_hover.get());
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, cursor, &caller_class])
    };

    view! {
        <Provider value=ImageComparisonContext { position }>
            <div
                node_ref=root
                class=root_class
                on:mousemove=move |event| follow(f64::from(event.client_x()))
                on:mousedown=move |_| set_dragging(true)
                on:mouseup=move |_| set_dragging(false)
                on:mouseleave=move |_| set_dragging(false)
                on:touchmove=follow_touch
                on:touchstart=move |_| set_dragging(true)
                on:touchend=move |_| set_dragging(false)
            >
                {children()}
            </div>
        </Provider>
    }
}

/// The side of the slider an image sits behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageComparisonPosition {
    /// Clipped from the left edge to the slider.
    Left,
    /// Clipped from the slider to the right edge.
    Right,
}

fn clip_path_of(side: ImageComparisonPosition, position: f64) -> String {
    match side {
        ImageComparisonPosition::Left => format!("inset(0 0 0 {position}%)"),
        ImageComparisonPosition::Right => {
            let hidden = 100.0 - position;
            format!("inset(0 {hidden}% 0 0)")
        }
    }
}

/// One image of the comparison, clipped at the slider.
#[component]
pub fn ImageComparisonImage(
    /// Classes of the image.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// What the image shows, for screen readers.
    #[prop(into)]
    alt: Signal<String>,
    /// The address of the image.
    #[prop(into)]
    src: Signal<String>,
    /// The side the image is clipped from.
    position: ImageComparisonPosition,
) -> impl IntoView {
    let comparison = expect_context::<ImageComparisonContext>();
    let image_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[IMAGE_CLASS, &caller_class])
    };

    view! {
        <img
            src=move || src.get()
            alt=move || alt.get()
            class=image_class
            style:clip-path=move || clip_path_of(position, comparison.position.get())
        />
    }
}

/// The bar between the two images, with a handle of your own as children.
#[component]
pub fn ImageComparisonSlider(
    /// Classes of the slider.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The handle.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let comparison = expect_context::<ImageComparisonContext>();
    let slider_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[SLIDER_CLASS, &caller_class])
    };
    let left = move || {
        let position = comparison.position.get();
        format!("{position}%")
    };

    view! {
        <div class=slider_class style:left=left>
            {children.map(|children| children())}
        </div>
    }
}
