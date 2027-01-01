use gpui::{
    Bounds, DefiniteLength, Hitbox, HitboxBehavior, Length, MouseMoveEvent, Pixels, Point, canvas,
    deferred, point,
};
use ndekoui_gpui::motion::{
    Carry, CubicBezier, Mover, PresenceMotion, SpringOptions, SpringValue, Target, Transition,
    use_presence, use_spring_follow,
};
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursorVariants {
    pub initial: Target,
    pub animate: Target,
    pub exit: Target,
}

const NO_VARIANTS: CursorVariants = CursorVariants {
    initial: Target::NONE,
    animate: Target::NONE,
    exit: Target::NONE,
};

const TIGHT_SPRING: SpringOptions = SpringOptions {
    duration: Some(0.0),
    ..SpringOptions::NONE
};

const DEFAULT_TRANSITION: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

/// Over the page and its floating pieces.
const LAYER: usize = 50;

fn faded(look: Target) -> Target {
    Target {
        scale: None,
        height: None,
        ..look
    }
}

fn variants_of(variants: Option<CursorVariants>, reduces_motion: bool) -> CursorVariants {
    let variants = variants.unwrap_or(NO_VARIANTS);
    if !reduces_motion {
        return variants;
    }
    CursorVariants {
        initial: faded(variants.initial),
        animate: faded(variants.animate),
        exit: faded(variants.exit),
    }
}

fn motion_of(variants: CursorVariants, transition: Transition) -> PresenceMotion {
    PresenceMotion {
        initial: variants.initial,
        animate: variants.animate,
        exit: variants.exit,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    }
}

/// A side of the look in pixels. The caller moves the cursor away from the pointer with it.
fn pixels_of(side: Option<Length>, window: &Window) -> Pixels {
    match side {
        Some(Length::Definite(DefiniteLength::Absolute(length))) => {
            length.to_pixels(window.rem_size())
        }
        _ => px(0.0),
    }
}

/// Keeps the middle of the cursor on a point of the window.
#[derive(Clone, Copy)]
struct Centered(Point<Pixels>);

impl Mover for Centered {
    fn placed(&self, bounds: Bounds<Pixels>, _: &mut Window, _: &mut App) -> Point<Pixels> {
        self.0 - bounds.center()
    }
}

#[derive(Clone)]
struct Follow {
    x: SpringValue,
    y: SpringValue,
    is_visible: Signal<bool>,
    attach_to_parent: bool,
    is_still: bool,
    on_position_change: Option<Callback<(f64, f64)>>,
}

impl Follow {
    fn listen(self, parent: Hitbox, window: &mut Window) {
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
            if !phase.capture() {
                return;
            }
            if self.attach_to_parent {
                self.show_over(&parent, window);
            }
            self.move_to(event.position);
        });
    }

    fn show_over(&self, parent: &Hitbox, window: &Window) {
        let is_over = parent.is_hovered(window);
        let was_over = *self.is_visible.peek();
        if is_over != was_over {
            self.is_visible.set(is_over);
        }
    }

    fn move_to(&self, pointer: Point<Pixels>) {
        let pointer_x = f64::from(pointer.x);
        let pointer_y = f64::from(pointer.y);
        if self.is_still {
            self.x.jump(pointer_x);
            self.y.jump(pointer_y);
        } else {
            self.x.aim(pointer_x);
            self.y.aim(pointer_y);
        }
        if let Some(on_position_change) = &self.on_position_change {
            on_position_change.call((pointer_x, pointer_y));
        }
    }
}

/// Its children follow the pointer, over the whole window or over the element it is put in.
pub struct Cursor {
    key: Key,
    children: Vec<AnyElement>,
    look: Look,
    spring_config: SpringOptions,
    attach_to_parent: bool,
    transition: Transition,
    variants: Option<CursorVariants>,
    on_position_change: Option<Callback<(f64, f64)>>,
}

component!(Cursor);
ndekoui_gpui::default_new!(Cursor);

impl Cursor {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
            look: Look::new(),
            spring_config: TIGHT_SPRING,
            attach_to_parent: false,
            transition: DEFAULT_TRANSITION,
            variants: None,
            on_position_change: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn spring_config(mut self, spring_config: SpringOptions) -> Self {
        self.spring_config = spring_config;
        self
    }

    pub fn attach_to_parent(mut self, attach_to_parent: bool) -> Self {
        self.attach_to_parent = attach_to_parent;
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = transition;
        self
    }

    pub fn variants(mut self, variants: CursorVariants) -> Self {
        self.variants = Some(variants);
        self
    }

    pub fn on_position_change(mut self, on_change: impl Fn((f64, f64)) + 'static) -> Self {
        self.on_position_change = Some(Callback::new(on_change));
        self
    }
}

impl ParentElement for Cursor {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Cursor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let attach_to_parent = self.attach_to_parent;
        let is_still = prefers_reduced_motion(cx);
        let is_visible = use_signal(window, cx, || !attach_to_parent);
        let middle = window.viewport_size().center();
        let start_x = f64::from(middle.x);
        let start_y = f64::from(middle.y);
        let x = use_spring_follow(window, cx, start_x, self.spring_config);
        let y = use_spring_follow(window, cx, start_y, self.spring_config);
        let variants = variants_of(self.variants, is_still);
        let motion = motion_of(variants, self.transition);
        let presence = use_presence(window, cx, is_visible.get(), motion);
        let follow = Follow {
            x,
            y,
            is_visible,
            attach_to_parent,
            is_still,
            on_position_change: self.on_position_change,
        };
        let watcher = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hitbox, window, _| follow.listen(hitbox, window),
        );
        let mut look = self.look;
        let inset = look.style().inset.clone();
        let away = point(pixels_of(inset.left, window), pixels_of(inset.top, window));
        let pointer = point(px(x.get() as f32), px(y.get() as f32));
        let place = pointer + away;
        let watched = div()
            .absolute()
            .inset_0()
            .child(watcher.absolute().inset_0());
        watched.when(presence.is_mounted(), |watched| {
            let content = div()
                .look(presence.look())
                .children(self.children)
                .carried(presence);
            let cursor = div()
                .look(cn([Look::new().absolute(), look]))
                .child(content)
                .carried(Centered(place));
            watched.child(deferred(cursor).with_priority(LAYER))
        })
    }
}
