use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::motion::{
    Carry, CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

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

pub struct TextLoop {
    key: Key,
    items: Vec<AnyElement>,
    look: Look,
    interval: f64,
    transition: Transition,
    variants: TextLoopVariants,
    on_index_change: Option<EventHandler<usize>>,
    trigger: bool,
    mode: PresenceMode,
}

component!(TextLoop);
ndekoui_gpui::default_new!(TextLoop);

impl TextLoop {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            items: Vec::new(),
            look: Look::new(),
            interval: 2.0,
            transition: DEFAULT_TRANSITION,
            variants: RISE,
            on_index_change: None,
            trigger: true,
            mode: PresenceMode::PopLayout,
        }
    }

    pub fn items(mut self, items: Vec<AnyElement>) -> Self {
        self.items = items;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn interval(mut self, interval: f64) -> Self {
        self.interval = interval;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = transition;
        self
    }

    pub fn variants(mut self, variants: TextLoopVariants) -> Self {
        self.variants = variants;
        self
    }

    pub fn on_index_change(mut self, handler: impl Fn(usize) + 'static) -> Self {
        self.on_index_change = Some(Callback::new(handler));
        self
    }

    pub fn trigger(mut self, trigger: bool) -> Self {
        self.trigger = trigger;
        self
    }

    pub fn mode(mut self, mode: PresenceMode) -> Self {
        self.mode = mode;
        self
    }
}

/// What starts the clock again when it changes.
#[derive(Clone, Copy, PartialEq)]
struct Turn {
    is_running: bool,
    interval_ms: f64,
    count: usize,
}

impl RenderOnce for TextLoop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let current_index = use_signal(window, cx, || 0_usize);
        let count = self.items.len();
        let has_items = count > 0;
        let latest = Turn {
            is_running: self.trigger && has_items,
            interval_ms: self.interval * MILLISECONDS_PER_SECOND,
            count,
        };
        let turn = use_signal(window, cx, || latest);
        let is_same_turn = *turn.peek() == latest;
        if !is_same_turn {
            turn.set(latest);
        }
        let handler = use_hook(window, cx, || CopyValue::new(None::<EventHandler<usize>>));
        handler.set(self.on_index_change);
        use_cleanup_effect(window, cx, move || {
            let Turn {
                is_running,
                interval_ms,
                count,
            } = turn.get();
            if !is_running {
                return;
            }
            let show_next = move || {
                let following = *current_index.peek() + 1;
                let next = following % count;
                current_index.set(next);
                let on_index_change = handler.peek().clone();
                if let Some(on_index_change) = on_index_change {
                    on_index_change.call(next);
                }
            };
            let timer = start_interval(show_next, interval_ms as u64);
            on_cleanup(move || timer.clear());
        });
        let shown_index = current_index.get();
        let key_of = |index: &usize| *index;
        let list = use_presence_list(window, cx, &[shown_index], key_of, self.mode);
        let motion = motion_of(self.variants, self.transition, should_reduce_motion);
        let mut items: Vec<Option<AnyElement>> = self.items.into_iter().map(Some).collect();
        let mut rows = Vec::new();
        for row in list.rows() {
            let item = items.get_mut(row.key).and_then(Option::take);
            let row = LoopItem {
                key: Key::here().named(row.key),
                is_current: row.key == shown_index,
                presence: row.presence,
                motion,
                item,
            };
            rows.push(row);
        }
        let look = Look::new().relative().w_fit().whitespace_nowrap();
        div().look(cn([look, self.look])).children(rows)
    }
}

struct LoopItem {
    key: Key,
    is_current: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
    item: Option<AnyElement>,
}

component!(LoopItem);

impl RenderOnce for LoopItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let kept_motion = use_hook(window, cx, || CopyValue::new(self.motion));
        if self.is_current {
            kept_motion.set(self.motion);
        }
        let shown_motion = *kept_motion.peek();
        let presence = use_row_presence(window, cx, self.presence, shown_motion);
        div()
            .look(presence.look())
            .children(self.item)
            .carried(presence)
    }
}
