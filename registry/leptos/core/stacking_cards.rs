use leptos::context::Provider;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::{ElementNode, map_range, scale_transform, use_scroll_progress};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

const DEEPEST_SCALE: f64 = 0.9;

const MAX_SCALE_STEP: f64 = 0.04;

const DIM_STEP: f64 = 0.12;

const MAX_DIM: f64 = 0.48;

const FRAME_CLASS: &str = "sticky top-0 flex h-svh items-center justify-center";

const FRAME_REDUCED_CLASS: &str = "motion-reduce:static motion-reduce:h-auto motion-reduce:py-2";

const CARD_CLASS: &str =
    "relative top-(--stack-offset) w-full origin-top overflow-clip motion-reduce:top-0";

#[derive(Clone, Copy)]
struct StackingCardsContext {
    progress: Signal<f64>,
    count: RwSignal<usize>,
    peek: f64,
    frame_class: MaybeProp<String>,
}

fn scale_step_of(count: usize) -> f64 {
    if count < 2 {
        return 0.0;
    }
    let scale_range = 1.0 - DEEPEST_SCALE;
    let gaps = (count - 1) as f64;
    let even_step = scale_range / gaps;
    even_step.min(MAX_SCALE_STEP)
}

fn range_start_of(index: usize, last_index: usize) -> f64 {
    if last_index == 0 {
        return 0.0;
    }
    index as f64 / last_index as f64
}

fn depth_of(index: usize, count: usize) -> f64 {
    let covering = count.saturating_sub(index + 1);
    covering as f64
}

fn scale_of(index: usize, count: usize, progress: f64) -> f64 {
    let last_index = count.saturating_sub(1);
    let range_start = range_start_of(index, last_index);
    let shrink = depth_of(index, count) * scale_step_of(count);
    let target_scale = 1.0 - shrink;
    map_range(progress, [range_start, 1.0], [1.0, target_scale])
}

fn dim_of(index: usize, count: usize, progress: f64) -> f64 {
    let last_index = count.saturating_sub(1);
    let range_start = range_start_of(index, last_index);
    let depth_dim = depth_of(index, count) * DIM_STEP;
    let target_dim = depth_dim.min(MAX_DIM);
    map_range(progress, [range_start, 1.0], [0.0, target_dim])
}

#[component]
pub fn StackingCards(
    children: Children,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] frame_class: MaybeProp<String>,
    #[prop(optional)] container_ref: Option<NodeRef<Div>>,
    #[prop(default = 16.0)] peek: f64,
) -> impl IntoView {
    let stack = ElementNode::new();
    let progress = use_scroll_progress(stack, container_ref, ["start start", "end end"]);
    let context = StackingCardsContext {
        progress,
        count: RwSignal::new(0),
        peek,
        frame_class,
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative", &caller_class])
    };

    view! {
        <div node_ref=stack class=root_class>
            <Provider value=context>{children()}</Provider>
        </div>
    }
}

#[component]
pub fn StackingCard(
    children: Children,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let context = expect_context::<StackingCardsContext>();
    let StackingCardsContext {
        progress,
        count,
        peek,
        frame_class,
    } = context;
    let should_reduce_motion = use_prefers_reduced_motion();
    let index = count.get_untracked();
    count.set(index + 1);
    let stack_offset = index as f64 * peek;
    let offset_style = format!("--stack-offset:{stack_offset}px");
    let scale = move || {
        if should_reduce_motion.get() {
            return 1.0;
        }
        scale_of(index, count.get(), progress.get())
    };
    let dim = move || {
        if should_reduce_motion.get() {
            return 0.0;
        }
        dim_of(index, count.get(), progress.get())
    };
    let card_style = move || {
        let transform = scale_transform("scale", scale());
        format!("transform:{transform}")
    };
    let dim_style = move || {
        let opacity = dim();
        format!("opacity:{opacity}")
    };
    let frame_classes = move || {
        let caller_class = frame_class.get().unwrap_or_default();
        cn(&[FRAME_CLASS, FRAME_REDUCED_CLASS, &caller_class])
    };
    let card_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[CARD_CLASS, &caller_class])
    };

    view! {
        <div style=offset_style class=frame_classes>
            <div style=card_style class=card_class>
                {children()}
                <div
                    aria-hidden="true"
                    style=dim_style
                    class="bg-background pointer-events-none absolute inset-0"
                ></div>
            </div>
        </div>
    }
}
