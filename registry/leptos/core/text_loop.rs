use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

/// motion's `easeOut`, which a transition without an `ease` takes.
const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const DEFAULT_TRANSITION: Transition = Transition::tween(0.3, EASE_OUT);

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// How an item looks before it enters, while it shows, and once it has
/// left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextLoopVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
}

/// An item rises from below, and leaves above.
const RISE: TextLoopVariants = TextLoopVariants {
    initial: Target {
        opacity: Some(0.0),
        y: Some(20.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-20.0),
        ..Target::NONE
    },
};

/// The look with its opacity still fading while the rest lands at once.
fn fading_only(look: Target, transition: Transition) -> Target {
    Target {
        opacity_transition: Some(transition),
        ..look
    }
}

/// How an item enters and leaves. Under reduced motion it only fades.
fn motion_of(
    variants: TextLoopVariants,
    transition: Transition,
    should_reduce_motion: bool,
) -> PresenceMotion {
    let motion = PresenceMotion {
        initial: variants.initial,
        animate: variants.animate,
        exit: variants.exit,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    };
    if !should_reduce_motion {
        return motion;
    }
    PresenceMotion {
        animate: fading_only(motion.animate, transition),
        exit: fading_only(motion.exit, transition),
        transition: Transition::Instant,
        exit_transition: Transition::Instant,
        ..motion
    }
}

/// What each item reads from the loop.
#[derive(Clone, Copy)]
struct LoopParts {
    items: StoredValue<Vec<ViewFn>>,
    current_index: RwSignal<usize>,
    variants: Signal<TextLoopVariants>,
    transition: Transition,
    should_reduce_motion: Signal<bool>,
}

/// Items that take each other's place on a timer: the next one enters while
/// the last one leaves. Under reduced motion they only fade.
#[component]
pub fn TextLoop(
    /// The items, in the order the loop shows them.
    items: Vec<ViewFn>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// How long each item stays, in seconds.
    #[prop(default = 2.0)]
    interval: f64,
    /// How an item enters and leaves.
    #[prop(default = DEFAULT_TRANSITION)]
    transition: Transition,
    /// How an item looks before it enters, while it shows, and once it has
    /// left. A leaving item keeps the looks it had while it showed.
    #[prop(into, default = Signal::stored(RISE))]
    variants: Signal<TextLoopVariants>,
    /// Called with the place of each new item.
    #[prop(into, optional)]
    on_index_change: Option<Callback<usize>>,
    /// Whether the loop runs.
    #[prop(into, default = Signal::stored(true))]
    trigger: Signal<bool>,
    /// Whether the last item leaves its place at once, in the flow, or
    /// before the next one enters.
    #[prop(default = PresenceMode::PopLayout)]
    mode: PresenceMode,
) -> impl IntoView {
    let count = items.len();
    let current_index = RwSignal::new(0_usize);
    let parts = LoopParts {
        items: StoredValue::new(items),
        current_index,
        variants,
        transition,
        should_reduce_motion: use_prefers_reduced_motion(),
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let has_items = count > 0;
        let is_running = trigger.get() && has_items;
        if !is_running {
            return;
        }
        let show_next = move || {
            let following = current_index.get_untracked() + 1;
            let next = following % count;
            current_index.set(next);
            if let Some(on_index_change) = on_index_change {
                on_index_change.run(next);
            }
        };
        let interval_ms = interval * MILLISECONDS_PER_SECOND;
        let timer = start_interval(show_next, interval_ms as u64);
        on_cleanup(move || timer.clear());
    });
    let shown = Signal::derive(move || vec![current_index.get()]);
    let list = use_presence_list(shown, |index: &usize| *index, mode);
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["relative inline-block whitespace-nowrap", &caller_class])
    };

    view! {
        <span class=root_class>
            <For each=move || list.rows() key=|row| row.key let:row>
                <LoopItem index=row.key presence=row.presence parts=parts />
            </For>
        </span>
    }
}

/// One item of the loop, entering, at rest or leaving.
#[component]
fn LoopItem(index: usize, presence: PresenceRow, parts: LoopParts) -> impl IntoView {
    let motion = Memo::new(move |last: Option<&PresenceMotion>| {
        let is_current = parts.current_index.get() == index;
        let variants = parts.variants.get();
        let reduce = parts.should_reduce_motion.get();
        let fresh = motion_of(variants, parts.transition, reduce);
        if is_current {
            return fresh;
        }
        last.copied().unwrap_or(fresh)
    });
    let presence = use_row_presence(presence, motion);
    let item = parts.items.with_value(|items| items.get(index).cloned());

    view! {
        <span class="inline-block" style=move || presence.style() node_ref=presence.node()>
            {item.map(|item| item.run())}
        </span>
    }
}
