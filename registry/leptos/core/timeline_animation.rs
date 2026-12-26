use leptos::context::Provider;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, ElementNode, InViewOptions, Reveal, Target, Transition, scale_transform,
    use_in_view_within, use_reveal, use_scroll_progress,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const SETTLE: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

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

#[derive(Clone, Copy)]
struct TimelineAnimationContext {
    container_ref: Option<NodeRef<Div>>,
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

fn reached_opacity_of(progress: f64) -> u8 {
    if progress > 0.0 {
        return 1;
    }
    0
}

#[component]
pub fn TimelineAnimation(
    children: Children,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] container_ref: Option<NodeRef<Div>>,
) -> impl IntoView {
    let context = TimelineAnimationContext { container_ref };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["flex flex-col", &caller_class])
    };

    view! {
        <ol class=root_class>
            <Provider value=context>{children()}</Provider>
        </ol>
    }
}

#[component]
pub fn TimelineAnimationItem(
    children: Children,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let item = ElementNode::new();
    let segment = ElementNode::new();
    let context = use_context::<TimelineAnimationContext>();
    let container_ref = context.and_then(|context| context.container_ref);
    let should_reduce_motion = use_prefers_reduced_motion();
    let options = InViewOptions {
        root: container_ref,
        margin: Some(SETTLE_MARGIN),
        once: true,
        ..InViewOptions::default()
    };
    let is_in_view = use_in_view_within(item, options);
    let is_settled = Signal::derive(move || is_in_view.get() || should_reduce_motion.get());
    let settle = Signal::derive(move || settle_of(should_reduce_motion.get()));
    let settle_style = use_reveal(settle, is_settled);
    let progress = use_scroll_progress(segment, container_ref, ["start center", "end center"]);
    let line_fill = move || {
        if should_reduce_motion.get() {
            return 1.0;
        }
        progress.get()
    };
    let line_style = move || {
        let transform = scale_transform("scaleY", line_fill());
        format!("transform:{transform}")
    };
    let dot_style = move || {
        let opacity = reached_opacity_of(line_fill());
        format!("opacity:{opacity}")
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["group/item relative ps-8 pb-10 last:pb-0", &caller_class])
    };

    view! {
        <li node_ref=item class=root_class>
            <span
                node_ref=segment
                aria-hidden="true"
                class="bg-border absolute start-[7.5px] top-2.5 -bottom-2.5 w-px group-last/item:invisible"
            >
                <span style=line_style class="bg-primary absolute inset-0 origin-top"></span>
            </span>
            <span
                aria-hidden="true"
                class="bg-muted absolute start-0 top-0.5 grid size-4 place-items-center rounded-full"
            >
                <span class="bg-foreground/15 col-start-1 row-start-1 size-1.5 rounded-full"></span>
                <span
                    style=dot_style
                    class="bg-primary col-start-1 row-start-1 size-1.5 rounded-full transition-opacity duration-200"
                ></span>
            </span>
            <div style=settle_style>{children()}</div>
        </li>
    }
}
