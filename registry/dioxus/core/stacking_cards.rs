use dioxus::prelude::*;
use ndekoui_dioxus::motion::{ScrollContainer, scroll_script, use_page_script};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const FRAME_CLASS: &str = "sticky top-0 flex h-svh items-center justify-center";

const FRAME_REDUCED_CLASS: &str = "motion-reduce:static motion-reduce:h-auto motion-reduce:py-2";

const CARD_CLASS: &str =
    "relative top-(--stack-offset) w-full origin-top overflow-clip motion-reduce:top-0";

/// Shrinks and dims each card as the next ones cover it. The deepest card
/// ends at 0.9 of its size, and each card on top takes 0.04 at most.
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

/// What the pile hands its cards. Each card counts itself in, so its place
/// is the order it is drawn in.
#[derive(Clone)]
struct StackingCardsContext {
    count: CopyValue<usize>,
    peek: f64,
    frame_class: String,
}

/// A pile of cards: each one stays while the next slides over it, and
/// shrinks and dims as it sinks. Under reduced motion the cards follow each
/// other as a plain list.
#[component]
pub fn StackingCards(
    #[props(into)] class: Option<String>,
    /// The class of the frame around each card, which takes its height.
    #[props(into)]
    frame_class: Option<String>,
    /// The scrolling area to follow, instead of the page.
    container_ref: Option<ScrollContainer>,
    /// How much of each card shows above the next one, in pixels.
    #[props(default = 16.0)]
    peek: f64,
    /// The `StackingCard`s, in order.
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

/// One card of a `StackingCards` pile.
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
