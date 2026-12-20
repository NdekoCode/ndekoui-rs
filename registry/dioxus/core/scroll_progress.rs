use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    ScrollContainer, SpringOptions, scroll_script, spring_literal, use_page_script,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const DEFAULT_STIFFNESS: f64 = 200.0;

const DEFAULT_DAMPING: f64 = 50.0;

const DEFAULT_REST_DELTA: f64 = 0.001;

const ROOT_CLASS: &str = "inset-x-0 top-0 h-1 origin-left";

/// Fills the bar with the scroll, on its spring or as it is.
const FILL: &str = r#"
const reducesMotion = __REDUCED__;
const follower = springFollower(__SPRING__, 0);
function draw(progress) {
  element.style.transform = scaleTransform('scaleX', progress);
}
const spring = frameLoop((now) => {
  draw(follower.tick(now));
  return follower.isMoving();
});
followScroll(container, () => {
  const progress = yProgressOf(container);
  if (reducesMotion) {
    draw(progress);
    return;
  }
  follower.aim(progress, performance.now());
  if (follower.isMoving()) {
    spring.start();
  }
});
"#;

/// The caller's spring over the default one, field by field.
fn spring_of(options: SpringOptions) -> SpringOptions {
    SpringOptions {
        stiffness: options.stiffness.or(Some(DEFAULT_STIFFNESS)),
        damping: options.damping.or(Some(DEFAULT_DAMPING)),
        rest_delta: options.rest_delta.or(Some(DEFAULT_REST_DELTA)),
        ..options
    }
}

/// A bar that fills as the page, or a scrolling area, is read. A spring
/// smooths it; under reduced motion it follows the scroll as it is.
#[component]
pub fn ScrollProgress(
    #[props(into)] class: Option<String>,
    /// The spring of the bar. What it leaves out keeps the default: a
    /// stiffness of 200 and a damping of 50.
    #[props(default = SpringOptions::NONE)]
    spring_options: SpringOptions,
    /// The area to follow, instead of the page.
    container_ref: Option<ScrollContainer>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduced = should_reduce_motion().to_string();
    let spring = spring_literal(&spring_of(spring_options));
    let body = FILL.replace("__REDUCED__", &reduced);
    let body = body.replace("__SPRING__", &spring);
    let source = scroll_script(container_ref, &body);
    let page = use_page_script(&source, |_: ()| {});
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);

    rsx! {
        div {
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            class: root_class,
            style: "transform:scaleX(0)",
        }
    }
}
