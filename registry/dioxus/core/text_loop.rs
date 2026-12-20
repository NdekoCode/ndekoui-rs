use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

/// Items that take each other's place on a timer: the next one enters while
/// the last one leaves. Under reduced motion they only fade.
#[component]
pub fn TextLoop(
    /// The items, in the order the loop shows them.
    items: Vec<Element>,
    #[props(into)] class: Option<String>,
    /// How long each item stays, in seconds.
    #[props(default = 2.0)]
    interval: f64,
    /// How an item enters and leaves.
    #[props(default = DEFAULT_TRANSITION)]
    transition: Transition,
    /// How an item looks before it enters, while it shows, and once it has
    /// left. A leaving item keeps the looks it had while it showed.
    #[props(default = RISE)]
    variants: TextLoopVariants,
    /// Called with the place of each new item.
    on_index_change: Option<EventHandler<usize>>,
    /// Whether the loop runs.
    #[props(default = true)]
    trigger: bool,
    /// Whether the last item leaves its place at once, in the flow, or
    /// before the next one enters.
    #[props(default = PresenceMode::PopLayout)]
    mode: PresenceMode,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let mut current_index = use_signal(|| 0_usize);
    let count = items.len();
    let has_items = count > 0;
    let is_running = trigger && has_items;
    let interval_ms = interval * MILLISECONDS_PER_SECOND;
    let dependencies = (&is_running, &interval_ms, &count);
    let turn = use_reactive(dependencies, move |(is_running, interval_ms, count)| {
        if !is_running {
            return;
        }
        let show_next = move || {
            let following = *current_index.peek() + 1;
            let next = following % count;
            current_index.set(next);
            if let Some(on_index_change) = on_index_change {
                on_index_change.call(next);
            }
        };
        let timer = start_interval(show_next, interval_ms as u64);
        on_cleanup(move || timer.clear());
    });
    use_cleanup_effect(turn);
    let shown_index = current_index();
    let list = use_presence_list(&[shown_index], |index: &usize| *index, mode);
    let motion = motion_of(variants, transition, reduce);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&["relative inline-block whitespace-nowrap", &caller_class]);

    rsx! {
        span { class: root_class,
            for row in list.rows() {
                LoopItem {
                    key: "{row.key}",
                    is_current: row.key == shown_index,
                    presence: row.presence,
                    motion,
                    item: items.get(row.key).cloned(),
                }
            }
        }
    }
}

/// One item of the loop, entering, at rest or leaving.
#[component]
fn LoopItem(
    is_current: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
    item: Option<Element>,
) -> Element {
    let mut kept_motion = use_hook(|| CopyValue::new(motion));
    if is_current {
        kept_motion.set(motion);
    }
    let shown_motion = *kept_motion.peek();
    let presence = use_row_presence(presence, shown_motion);

    rsx! {
        span {
            class: "inline-block",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {item}
        }
    }
}
