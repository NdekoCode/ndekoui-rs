use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, InViewOptions, Reveal, ScrollContainer, Target, Transition, scroll_script,
    use_in_view_within, use_page_script, use_reveal,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const SETTLE: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

/// How far below its place an entry starts, in pixels.
const SETTLE_DISTANCE: f64 = 8.0;

const SETTLE_MARGIN: &str = "0px 0px -10% 0px";

const SETTLING: Target = Target {
    opacity: Some(0.0),
    y: Some(SETTLE_DISTANCE),
    ..Target::NONE
};

const SETTLED: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
    ..Target::NONE
};

/// The scrolling area the entries follow.
#[derive(Clone, Copy)]
struct TimelineAnimationContext {
    container_ref: Option<ScrollContainer>,
}

fn settle_of(should_reduce_motion: bool) -> Reveal {
    if should_reduce_motion {
        return Reveal {
            hidden: SETTLED,
            visible: SETTLED,
            transition: Some(Transition::Instant),
            delay: 0.0,
            skips_movement: true,
        };
    }
    Reveal {
        hidden: SETTLING,
        visible: SETTLED,
        transition: Some(SETTLE),
        delay: 0.0,
        skips_movement: false,
    }
}

/// Fills the line of one entry as the middle of the scrolling area goes
/// down it, and lights its dot as soon as the line leaves it. The segment
/// runs from this dot to the next one.
const FILL: &str = r#"
const reducesMotion = __REDUCED__;
const line = element.firstElementChild;
const dot = element.nextElementSibling.lastElementChild;
function reachedOpacityOf(progress) {
  if (progress > 0) {
    return 1;
  }
  return 0;
}
function draw(progress) {
  line.style.transform = scaleTransform('scaleY', progress);
  dot.style.opacity = reachedOpacityOf(progress);
}
if (reducesMotion) {
  draw(1);
} else {
  followScroll(container, () => draw(progressThrough(element, ['start center', 'end center'])));
}
"#;

/// A list of entries on a line that fills as it is scrolled through.
#[component]
pub fn TimelineAnimation(
    #[props(into)] class: Option<String>,
    /// The scrolling area to follow, instead of the page.
    container_ref: Option<ScrollContainer>,
    children: Element,
) -> Element {
    use_context_provider(|| TimelineAnimationContext { container_ref });
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["flex flex-col", &caller_class]);

    rsx! {
        ol { class: root_class, {children} }
    }
}

/// One entry: its dot, the line down to the next one, and its content,
/// which settles into place the first time it is in view. Under reduced
/// motion the line is full and the content is in place.
#[component]
pub fn TimelineAnimationItem(#[props(into)] class: Option<String>, children: Element) -> Element {
    let context = try_use_context::<TimelineAnimationContext>();
    let container_ref = context.and_then(|context| context.container_ref);
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let view = use_in_view_within(InViewOptions {
        root: container_ref,
        margin: Some(SETTLE_MARGIN),
        once: true,
        ..InViewOptions::default()
    });
    let is_settled = view.is_in_view() || reduces_motion;
    let settle = settle_of(reduces_motion);
    let settle_style = use_reveal(&settle, is_settled);
    let body = FILL.replace("__REDUCED__", &reduces_motion.to_string());
    let source = scroll_script(container_ref, &body);
    let segment = use_page_script(&source, |_: ()| {});
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["group/item relative ps-8 pb-10 last:pb-0", &caller_class]);

    rsx! {
        li {
            "data-ndekoui-script": view.mark(),
            onmounted: move |event| view.on_mounted(event),
            class: root_class,
            span {
                "data-ndekoui-script": segment.mark(),
                onmounted: move |event| segment.on_mounted(event),
                "aria-hidden": "true",
                class: "bg-border absolute start-[7.5px] top-2.5 -bottom-2.5 w-px group-last/item:invisible",
                span {
                    style: "transform:scaleY(0)",
                    class: "bg-primary absolute inset-0 origin-top",
                }
            }
            span {
                "aria-hidden": "true",
                class: "bg-muted absolute start-0 top-0.5 grid size-4 place-items-center rounded-full",
                span { class: "bg-foreground/15 col-start-1 row-start-1 size-1.5 rounded-full" }
                span {
                    style: "opacity:0",
                    class: "bg-primary col-start-1 row-start-1 size-1.5 rounded-full transition-opacity duration-200",
                }
            }
            div { style: settle_style, {children} }
        }
    }
}
