use ndekoui_gpui::html;
use ndekoui_gpui::motion::{Length, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::{EASE_OUT_STRONG, INSTANT};

const OPEN: Target = Target {
    height: Some(Length::Auto),
    opacity: Some(1.0),
    ..Target::NONE
};

const CLOSED: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

fn closed_style_look() -> Look {
    Look::new().h_0().opacity(0.0)
}

const MOTION: PresenceMotion = PresenceMotion {
    initial: CLOSED,
    animate: OPEN,
    exit: CLOSED,
    transition: Transition::tween(0.2, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: Transition::tween(0.14, EASE_OUT_STRONG),
    exit_delay: 0.0,
};

const STILL_MOTION: PresenceMotion = PresenceMotion {
    transition: INSTANT,
    exit_transition: INSTANT,
    ..MOTION
};

fn motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STILL_MOTION;
    }
    MOTION
}

fn panel_style_of(style: Look) -> Look {
    if style.is_empty() {
        return closed_style_look();
    }
    style
}

fn inert_of(open: bool) -> Option<bool> {
    if open {
        return None;
    }
    Some(true)
}

pub struct Collapse {
    key: Key,
    open: bool,
    id: String,
    children: Vec<AnyElement>,
}

component!(Collapse);
ndekoui_gpui::default_new!(Collapse);

#[allow(dead_code)]
impl Collapse {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            open: false,
            id: String::new(),
            children: Vec::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }
}

impl ParentElement for Collapse {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Collapse {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            open, id, children, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let presence = use_presence(window, cx, open, motion_of(should_reduce_motion()));
        let style = panel_style_of(presence.look());
        html::tag()
            .look(cn([Look::new().m_neg_1().overflow_hidden().p_1(), style]))
            .id(id)
            .inert(inert_of(open).is_some())
            .children(children)
            .carried(presence)
    }
}
