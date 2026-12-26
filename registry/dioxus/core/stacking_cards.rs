use dioxus::prelude::*;
use ndekoui_dioxus::motion::{ScrollContainer, scroll_script, use_page_script};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const FRAME_CLASS: &str = "sticky top-0 flex h-svh items-center justify-center";

const FRAME_REDUCED_CLASS: &str = "motion-reduce:static motion-reduce:h-auto motion-reduce:py-2";

const CARD_CLASS: &str =
    "relative top-(--stack-offset) w-full origin-top overflow-clip motion-reduce:top-0";

const SINK: &str = r#"
const reducesMotion = __REDUCED__;
function draw(progress) {
  const frames = [...element.children];
  const lastIndex = frames.length - 1;
  const evenStep = (1 - 0.9) / Math.max(lastIndex, 1);
  const scaleStep = Math.min(0.04, evenStep);
  frames.forEach((frame, index) => {
    const depth = lastIndex - index;
    const start = index / Math.max(lastIndex, 1);
    const targetScale = 1 - depth * scaleStep;
    const targetDim = Math.min(0.48, depth * 0.12);
    const scale = mapRange(progress, [start, 1], [1, targetScale]);
    const card = frame.firstElementChild;
    card.style.transform = scaleTransform('scale', scale);
    card.lastElementChild.style.opacity = mapRange(progress, [start, 1], [0, targetDim]);
  });
}
if (reducesMotion) {
  draw(0);
} else {
  followScroll(container, () => draw(progressThrough(element, ['start start', 'end end'])));
}
"#;

#[derive(Clone)]
struct StackingCardsContext {
    count: CopyValue<usize>,
    peek: f64,
    frame_class: String,
}

#[component]
pub fn StackingCards(
    #[props(into)] class: Option<String>,
    #[props(into)] frame_class: Option<String>,
    container_ref: Option<ScrollContainer>,
    #[props(default = 16.0)] peek: f64,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduced = should_reduce_motion().to_string();
    let body = SINK.replace("__REDUCED__", &reduced);
    let source = scroll_script(container_ref, &body);
    let stack = use_page_script(&source, |_: ()| {});
    use_context_provider(|| StackingCardsContext {
        count: CopyValue::new(0),
        peek,
        frame_class: frame_class.unwrap_or_default(),
    });
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative", &caller_class]);

    rsx! {
        div {
            "data-ndekoui-script": stack.mark(),
            onmounted: move |event| stack.on_mounted(event),
            class: root_class,
            {children}
        }
    }
}

#[component]
pub fn StackingCard(#[props(into)] class: Option<String>, children: Element) -> Element {
    let context = use_context::<StackingCardsContext>();
    let index = use_hook(|| {
        let mut count = context.count;
        let index = *count.peek();
        count.set(index + 1);
        index
    });
    let stack_offset = index as f64 * context.peek;
    let offset_style = format!("--stack-offset:{stack_offset}px");
    let frame_classes = cn(&[FRAME_CLASS, FRAME_REDUCED_CLASS, &context.frame_class]);
    let caller_class = class.unwrap_or_default();
    let card_class = cn(&[CARD_CLASS, &caller_class]);

    rsx! {
        div { style: offset_style, class: frame_classes,
            div { style: "transform:none", class: card_class,
                {children}
                div {
                    "aria-hidden": "true",
                    style: "opacity:0",
                    class: "bg-background pointer-events-none absolute inset-0",
                }
            }
        }
    }
}
