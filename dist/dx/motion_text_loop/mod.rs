use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const DEFAULT_TRANSITION: Transition = Transition::tween(0.3, EASE_OUT);

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextLoopVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
}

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

fn fading_only(look: Target, transition: Transition) -> Target {
    Target {
        opacity_transition: Some(transition),
        ..look
    }
}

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

#[component]
pub fn TextLoop(
    items: Vec<Element>,
    #[props(into)] class: Option<String>,
    #[props(default = 2.0)] interval: f64,
    #[props(default = DEFAULT_TRANSITION)] transition: Transition,
    #[props(default = RISE)] variants: TextLoopVariants,
    on_index_change: Option<EventHandler<usize>>,
    #[props(default = true)] trigger: bool,
    #[props(default = PresenceMode::PopLayout)] mode: PresenceMode,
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
