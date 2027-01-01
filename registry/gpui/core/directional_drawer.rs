#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{
    Bounds, Hitbox, HitboxBehavior, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    canvas,
};
use ndekoui_gpui::control;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::ui::sheet::SheetContent;
pub use crate::components::ui::sheet::SheetSide as DrawerSide;
pub use crate::components::ui::sheet::{
    Sheet as DirectionalDrawer, SheetClose as DirectionalDrawerClose,
    SheetDescription as DirectionalDrawerDescription, SheetFooter as DirectionalDrawerFooter,
    SheetHeader as DirectionalDrawerHeader, SheetTitle as DirectionalDrawerTitle,
    SheetTrigger as DirectionalDrawerTrigger,
};

use crate::components::ui::dialog::use_dialog;
use ndekoui_gpui::layer::Layer;
use ndekoui_gpui::popup::OpenChangeReason;

/// In pixels per millisecond.
const FLICK_VELOCITY: f64 = 0.11;

const DISMISS_FRACTION: f64 = 0.35;

const DRAG_THRESHOLD: f64 = 6.0;

const WRONG_WAY_LIMIT: f64 = 28.0;

const VELOCITY_WINDOW_MS: f64 = 100.0;

const MAX_SAMPLES: usize = 12;

fn moves_across(side: DrawerSide) -> bool {
    matches!(side, DrawerSide::Left | DrawerSide::Right)
}

/// Which way the panel leaves: towards the start of the window, or towards its end.
fn dismiss_sign_of(side: DrawerSide) -> f64 {
    let goes_back = matches!(side, DrawerSide::Top | DrawerSide::Left);
    if goes_back {
        return -1.0;
    }
    1.0
}

fn dampened(travel: f64) -> f64 {
    if travel >= 0.0 {
        return travel;
    }
    let share = travel / WRONG_WAY_LIMIT;
    let left = share.exp();
    -(WRONG_WAY_LIMIT * (1.0 - left))
}

#[derive(Clone, Copy)]
struct Sample {
    travel: f64,
    time: f64,
}

#[derive(Clone)]
struct Session {
    start: Point<Pixels>,
    panel_size: f64,
    is_active: bool,
    samples: Vec<Sample>,
}

impl Session {
    fn push(&mut self, travel: f64) {
        self.samples.push(Sample {
            travel,
            time: now_ms(),
        });
        if self.samples.len() > MAX_SAMPLES {
            self.samples.remove(0);
        }
    }

    fn velocity(&self) -> f64 {
        let Some(latest) = self.samples.last() else {
            return 0.0;
        };
        let mut samples = self.samples.iter();
        let first = samples.find(|sample| latest.time - sample.time <= VELOCITY_WINDOW_MS);
        let first = first.unwrap_or(latest);
        let elapsed = latest.time - first.time;
        if elapsed <= 0.0 {
            return 0.0;
        }
        (latest.travel - first.travel) / elapsed
    }

    fn should_dismiss(&self) -> bool {
        let latest = self.samples.last();
        let travel = latest.map_or(0.0, |sample| sample.travel);
        let velocity = self.velocity();
        let is_flick = velocity > FLICK_VELOCITY;
        let is_past_threshold = travel > self.panel_size * DISMISS_FRACTION;
        let is_pulling_back = velocity < -FLICK_VELOCITY;
        let is_far_enough = is_past_threshold && !is_pulling_back;
        is_flick || is_far_enough
    }
}

/// A press on the panel that pulls it towards the side it came from.
#[derive(Clone, Copy)]
struct Pull {
    side: DrawerSide,
    layer: Layer,
    session: CopyValue<Option<Session>>,
    /// How far the panel is drawn from its place, or nothing when it is not held.
    held_at: Signal<Option<f64>>,
}

impl Pull {
    fn along(self, x: Pixels, y: Pixels) -> f64 {
        if moves_across(self.side) {
            return f64::from(x);
        }
        f64::from(y)
    }

    fn look(self) -> Look {
        let Some(travel) = self.held_at.get() else {
            return Look::new();
        };
        let offset = dampened(travel) * dismiss_sign_of(self.side);
        let offset = px(offset as f32);
        let held = Look::new().no_transition().cursor_grabbing().select_none();
        if moves_across(self.side) {
            return held.translate(offset, px(0.0));
        }
        held.translate(px(0.0), offset)
    }

    fn press(self, event: &MouseDownEvent, panel: Bounds<Pixels>) {
        let panel_size = self.along(panel.size.width, panel.size.height);
        self.session.set(Some(Session {
            start: event.position,
            panel_size,
            is_active: false,
            samples: Vec::new(),
        }));
    }

    fn follow(self, at: Point<Pixels>) {
        let Some(mut session) = self.session.get() else {
            return;
        };
        let moved = at - session.start;
        let distance = self.along(moved.x, moved.y);
        let travel = distance * dismiss_sign_of(self.side);
        let is_short = travel.abs() < DRAG_THRESHOLD;
        let is_still_a_press = !session.is_active && is_short;
        if is_still_a_press {
            return;
        }
        session.is_active = true;
        session.push(travel);
        self.session.set(Some(session));
        self.held_at.set(Some(travel));
    }

    /// Lets the panel go: its own look brings it back to its place, or out of the window.
    fn finish(self) {
        let Some(session) = self.session.get() else {
            return;
        };
        self.session.set(None);
        if !session.is_active {
            return;
        }
        self.held_at.set(None);
        if session.should_dismiss() {
            self.layer.change(false, OpenChangeReason::None);
        }
    }

    fn listen(self, panel: Bounds<Pixels>, hitbox: Hitbox, window: &mut Window) {
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
            let is_main_button = event.button == MouseButton::Left;
            let is_over = hitbox.is_hovered(window);
            // A control under the pointer has already taken the press.
            let is_free = !window.default_prevented();
            if phase.bubble() && is_main_button && is_over && is_free {
                self.press(event, panel);
            }
        });
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, _| {
            if phase.capture() {
                self.follow(event.position);
            }
        });
        window.on_mouse_event(move |_: &MouseUpEvent, phase, _, _| {
            if phase.capture() {
                self.finish();
            }
        });
    }

    /// The first child of the panel, so that every control of the panel hears a press before it.
    fn probe(self) -> impl IntoElement {
        let probe = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, _| self.listen(bounds, hitbox, window),
        );
        probe.absolute().inset_0()
    }
}

fn grip_look(side: DrawerSide) -> Look {
    let grip = Look::new()
        .absolute()
        .rounded_full()
        .bg(theme().foreground.opacity(0.15));
    let flat = Look::new()
        .left(relative(0.5))
        .h_1()
        .w_10()
        .translate(relative(-0.5), px(0.0));
    let upright = Look::new()
        .top(relative(0.5))
        .h_10()
        .w_1()
        .translate(px(0.0), relative(-0.5));
    match side {
        DrawerSide::Top => cn([grip, flat.bottom_2()]),
        DrawerSide::Right => cn([grip, upright.left_2()]),
        DrawerSide::Bottom => cn([grip, flat.top_2()]),
        DrawerSide::Left => cn([grip, upright.right_2()]),
    }
}

control! {
    DirectionalDrawerContent as "directional-drawer-content" {
        props { side: DrawerSide = DrawerSide::default() }
    }
}

impl RenderOnce for DirectionalDrawerContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_dialog(window, cx).layer;
        let pull = Pull {
            side: self.side,
            layer,
            session: use_hook(window, cx, || CopyValue::new(None)),
            held_at: use_signal(window, cx, || None),
        };
        SheetContent::new()
            .side(self.side)
            .look(cn([self.look, pull.look()]))
            .child(pull.probe())
            .child(div().look(grip_look(self.side)))
            .children(self.children)
    }
}
