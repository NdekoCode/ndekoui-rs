use std::cell::RefCell;
use std::rc::Rc;

use ndekoui_gpui::motion::{
    Carry, CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_moving_value,
    use_prefers_reduced_motion, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const SWAP_PRESENCE: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const FOLD_OPENING: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const FOLD_CLOSING: Transition = Transition::tween(0.1, EASE_OUT_STRONG);

fn swap() -> Look {
    Look::new().relative().flex().w_fit().items_center()
}

fn swap_content() -> Look {
    Look::new().flex().items_center()
}

type Draw = Rc<dyn Fn() -> Vec<AnyElement>>;

#[derive(Clone)]
struct SwapContent {
    key: SharedString,
    draw: Draw,
}

fn key_of_content(content: &SwapContent) -> SharedString {
    content.key.clone()
}

fn swap_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    SWAP_PRESENCE
}

/// An element is drawn once, so children given with `.child(..)` enter but cannot be drawn again
/// to leave. Content given with `.content(..)` does both.
pub struct Swap {
    key: Key,
    swap_key: SharedString,
    look: Look,
    content: Option<Draw>,
    children: Vec<AnyElement>,
}

component!(Swap);
ndekoui_gpui::default_new!(Swap);

impl Swap {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            swap_key: SharedString::default(),
            look: Look::new(),
            content: None,
            children: Vec::new(),
        }
    }

    pub fn swap_key(mut self, swap_key: impl Into<SharedString>) -> Self {
        self.swap_key = swap_key.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    #[allow(dead_code, reason = "an app may only swap plain children")]
    pub fn content<E: IntoElement>(mut self, draw: impl Fn() -> E + 'static) -> Self {
        let draw = move || vec![draw().into_any_element()];
        self.content = Some(Rc::new(draw));
        self
    }
}

impl ParentElement for Swap {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn drawn_once(children: Vec<AnyElement>) -> Draw {
    let children = RefCell::new(children);
    Rc::new(move || children.take())
}

impl RenderOnce for Swap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let motion = swap_presence_of(should_reduce_motion);
        let children = self.children;
        let draw = self.content.unwrap_or_else(|| drawn_once(children));
        let content = SwapContent {
            key: self.swap_key,
            draw,
        };
        let list = use_swap(window, cx, &content, key_of_content);
        let rows = list.rows().into_iter().map(|row| {
            let swap_row = SwapRow {
                key: Key::here(),
                content: row.item,
                presence: row.presence,
                motion,
            };
            swap_row.key(row.key)
        });
        div().look(cn([swap(), self.look])).children(rows)
    }
}

struct SwapRow {
    key: Key,
    content: SwapContent,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_row_presence(window, cx, self.presence, self.motion);
        let children = (self.content.draw)();
        div()
            .look(cn([swap_content(), presence.look()]))
            .children(children)
            .carried(presence)
    }
}

pub struct Fold {
    key: Key,
    open: bool,
    id: Option<SharedString>,
    look: Look,
    content_look: Look,
    children: Vec<AnyElement>,
}

component!(Fold);
ndekoui_gpui::default_new!(Fold);

impl Fold {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            open: false,
            id: None,
            look: Look::new(),
            content_look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn content_look(mut self, content_look: Look) -> Self {
        self.content_look = content_look;
        self
    }
}

impl ParentElement for Fold {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn fold_goal_of(open: bool) -> (f64, Transition) {
    if open {
        return (1.0, FOLD_OPENING);
    }
    (0.0, FOLD_CLOSING)
}

fn fold_look_of(open: bool, opacity: f64) -> Look {
    let look = Look::new().opacity(opacity as f32);
    if open {
        return look;
    }
    let look = look.h_0();
    let is_gone = opacity <= 0.0;
    if is_gone {
        // Nothing hidden takes the focus.
        return look.invisible();
    }
    look
}

impl RenderOnce for Fold {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (goal, transition) = fold_goal_of(self.open);
        let opacity = use_moving_value(window, cx, goal, &transition, 0.0);
        let state = fold_look_of(self.open, opacity);
        let id = self.id.unwrap_or(SharedString::new_static("fold"));
        let content = div()
            .id(id)
            .look(cn([self.content_look, state]))
            .children(self.children);
        AnimatedSize::new().look(self.look).child(content)
    }
}
