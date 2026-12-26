use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{SpringOptions, SpringValue, use_spring_follow};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const FIRST_POSITION: f64 = 50.0;

const DEFAULT_SPRING_OPTIONS: SpringOptions = SpringOptions::timed(0.0, 0.0);

const ROOT_CLASS: &str = "relative overflow-hidden select-none";

const IMAGE_CLASS: &str = "absolute inset-0 h-full w-full object-cover";

const SLIDER_CLASS: &str = "absolute top-0 bottom-0 w-1 cursor-ew-resize";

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

async fn position_from(root: Rc<MountedData>, client_x: f64) -> Option<f64> {
    let bounds = root.get_client_rect().await.ok()?;
    let x = client_x - bounds.origin.x;
    let share = x / bounds.size.width;
    let percentage = share * 100.0;
    Some(percentage.clamp(0.0, 100.0))
}

#[component]
pub fn ImageComparison(
    children: Element,
    #[props(into)] class: Option<String>,
    #[props(default)] enable_hover: bool,
    #[props(default = DEFAULT_SPRING_OPTIONS)] spring_options: SpringOptions,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut root = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let mut is_dragging = use_hook(|| CopyValue::new(false));
    let position = use_spring_follow(FIRST_POSITION, spring_options);
    use_context_provider(|| ImageComparisonContext { position });
    let follow = move |client_x: f64| {
        let is_following = *is_dragging.peek() || enable_hover;
        if !is_following {
            return;
        }
        let mounted = root.peek().clone();
        let Some(mounted) = mounted else {
            return;
        };
        spawn(async move {
            let Some(contained) = position_from(mounted, client_x).await else {
                return;
            };
            if *should_reduce_motion.peek() {
                position.jump(contained);
                return;
            }
            position.aim(contained);
        });
    };
    let mut set_dragging = move |value: bool| {
        if !enable_hover {
            is_dragging.set(value);
        }
    };
    let follow_touch = move |event: TouchEvent| {
        let touches = event.touches();
        if let Some(touch) = touches.first() {
            follow(touch.client_coordinates().x);
        }
    };
    let cursor = hover_cursor_of(enable_hover);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, cursor, &caller_class]);

    rsx! {
        div {
            class: root_class,
            onmounted: move |event: MountedEvent| root.set(Some(event.data())),
            onmousemove: move |event| follow(event.client_coordinates().x),
            onmousedown: move |_| set_dragging(true),
            onmouseup: move |_| set_dragging(false),
            onmouseleave: move |_| set_dragging(false),
            ontouchmove: follow_touch,
            ontouchstart: move |_| set_dragging(true),
            ontouchend: move |_| set_dragging(false),
            {children}
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageComparisonPosition {
    Left,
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

#[component]
pub fn ImageComparisonImage(
    #[props(into)] class: Option<String>,
    #[props(into)] alt: String,
    #[props(into)] src: String,
    position: ImageComparisonPosition,
) -> Element {
    let comparison = use_context::<ImageComparisonContext>();
    let clip_path = clip_path_of(position, comparison.position.get());
    let caller_class = class.unwrap_or_default();
    let image_class = cn(&[IMAGE_CLASS, &caller_class]);

    rsx! {
        img { src, alt, class: image_class, clip_path }
    }
}

#[component]
pub fn ImageComparisonSlider(#[props(into)] class: Option<String>, children: Element) -> Element {
    let comparison = use_context::<ImageComparisonContext>();
    let position = comparison.position.get();
    let caller_class = class.unwrap_or_default();
    let slider_class = cn(&[SLIDER_CLASS, &caller_class]);

    rsx! {
        div { class: slider_class, left: "{position}%", {children} }
    }
}
