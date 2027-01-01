use std::cell::Cell;
use std::rc::Rc;

use ndekoui_gpui::motion::{
    CubicBezier, Target, Transition, use_entrance, use_moving_look, use_prefers_reduced_motion,
};
use ndekoui_gpui::prelude::*;

const STAGGER: f64 = 0.06;

const SETTLE: Transition = Transition::tween(0.4, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const FADE: Transition = Transition::tween(0.2, CubicBezier::new(0.0, 0.0, 0.58, 1.0));

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(4.0),
    y: Some(8.0),
    ..Target::NONE
};

const SETTLED: Target = Target {
    opacity: Some(1.0),
    blur: Some(0.0),
    y: Some(0.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SETTLED: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const fn target_of(is_settled: bool, fades: bool) -> Target {
    match (is_settled, fades) {
        (false, false) => HIDDEN,
        (false, true) => FADE_HIDDEN,
        (true, false) => SETTLED,
        (true, true) => FADE_SETTLED,
    }
}

const fn transition_of(fades: bool) -> Transition {
    if fades {
        return FADE;
    }
    SETTLE
}

fn delay_of(place: u32) -> f64 {
    f64::from(place) * STAGGER
}

#[derive(Clone)]
struct SettleGroup {
    has_shown: bool,
    next_place: Rc<Cell<u32>>,
}

impl SettleGroup {
    fn joined(&self) -> u32 {
        let place = self.next_place.get();
        self.next_place.set(place + 1);
        place
    }
}

pub struct Settle {
    key: Key,
    is_shown: bool,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Settle);
ndekoui_gpui::default_new!(Settle);

impl Settle {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_shown: false,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Settle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Settle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let has_shown = use_hook(window, cx, || Rc::new(Cell::new(false)));
        let next_place = use_hook(window, cx, || Rc::new(Cell::new(0)));
        if self.is_shown {
            has_shown.set(true);
        }
        let group = SettleGroup {
            has_shown: has_shown.get(),
            next_place,
        };
        let content = div().look(self.look).children(self.children);
        provide(group, content)
    }
}

pub struct SettleItem {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(SettleItem);
ndekoui_gpui::default_new!(SettleItem);

impl SettleItem {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for SettleItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettleItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let content = div().children(self.children);
        let Some(group) = try_use_context::<SettleGroup>(window, cx) else {
            return content.look(self.look);
        };
        let place = use_hook(window, cx, || group.joined());
        let reduces_now = use_prefers_reduced_motion(cx);
        let fades = use_hook(window, cx, || reduces_now);
        let has_entered = use_entrance(window, cx);
        let is_settled = group.has_shown && has_entered.get();
        let target = target_of(is_settled, fades);
        let transition = transition_of(fades);
        let delay = delay_of(place);
        let moves = use_moving_look(window, cx, &target, &transition, delay, false);
        content.look(cn([self.look, moves]))
    }
}
