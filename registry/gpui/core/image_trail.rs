use gpui::{HitboxBehavior, MouseMoveEvent, Pixels, Point, canvas};
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

const DEFAULT_DISTANCE: f64 = 80.0;

const DEFAULT_MAX_VISIBLE: usize = 5;

const DEFAULT_LIFETIME: u64 = 900;

const ENTER_MS: f64 = 240.0;

const EXIT_MS: f64 = 200.0;

const ENTER_SCALE: f32 = 0.9;

const EXIT_SCALE: f32 = 0.82;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageTrailImage {
    pub src: String,
}

/// One image left behind by the pointer.
#[derive(Clone, Debug)]
struct Print {
    number: usize,
    at: Point<Pixels>,
    born_at: f64,
    leaves_at: Option<f64>,
}

impl Print {
    fn leave(&mut self, now: f64) {
        let planned = self.leaves_at.unwrap_or(now);
        self.leaves_at = Some(planned.min(now));
    }

    fn is_gone(&self, now: f64) -> bool {
        let leaves_at = self.leaves_at;
        leaves_at.is_some_and(|leaves_at| now >= leaves_at + EXIT_MS)
    }

    fn is_moving(&self, now: f64) -> bool {
        let is_entering = now < self.born_at + ENTER_MS;
        let is_leaving = self.leaves_at.is_some_and(|leaves_at| now >= leaves_at);
        is_entering || is_leaving
    }

    fn look(&self, now: f64) -> Look {
        let entered = eased(now - self.born_at, ENTER_MS);
        let mut opacity = entered;
        let mut scale = ENTER_SCALE + (1.0 - ENTER_SCALE) * entered;
        if let Some(leaves_at) = self.leaves_at {
            let left = eased(now - leaves_at, EXIT_MS);
            opacity *= 1.0 - left;
            scale += (EXIT_SCALE - scale) * left;
        }
        Look::new()
            .absolute()
            .left(self.at.x)
            .top(self.at.y)
            .opacity(opacity)
            .scale(scale)
    }
}

fn eased(elapsed: f64, duration: f64) -> f32 {
    let share = (elapsed / duration).clamp(0.0, 1.0);
    Curve::OutStrong.ease(share as f32)
}

#[derive(Default)]
struct Trail {
    prints: Vec<Print>,
    last: Option<Point<Pixels>>,
    count: usize,
}

impl Trail {
    fn has_moved_far_enough(&self, at: Point<Pixels>, distance: f64) -> bool {
        let Some(last) = self.last else {
            return true;
        };
        let moved = at - last;
        let length = f64::from(moved.x).hypot(f64::from(moved.y));
        length >= distance
    }

    fn leave_print(&mut self, at: Point<Pixels>, rules: Rules) {
        let now = now_ms();
        self.last = Some(at);
        let oldest_kept = (self.count + 1).saturating_sub(rules.max_visible);
        for print in &mut self.prints {
            if print.number < oldest_kept {
                print.leave(now);
            }
        }
        let leaves_at = rules.lifetime.map(|lifetime| now + lifetime as f64);
        self.prints.push(Print {
            number: self.count,
            at,
            born_at: now,
            leaves_at,
        });
        self.count += 1;
    }
}

#[derive(Clone, Copy)]
struct Rules {
    distance: f64,
    max_visible: usize,
    lifetime: Option<u64>,
}

fn picture_look() -> Look {
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0));
    Look::new()
        .h_40()
        .w_32()
        .translate(relative(-0.5), relative(-0.5))
        .rounded(theme().radius_lg)
        .object_fit(ObjectFit::Cover)
        .shadow_css(&[shade])
}

/// Loads the images before the first one is shown.
fn preload(images: &[ImageTrailImage]) -> impl IntoElement + use<> {
    let sources = images
        .iter()
        .map(|image| SharedString::from(image.src.clone()));
    let pictures = sources.map(|source| img(source).size(px(1.0)));
    div()
        .absolute()
        .opacity(0.0)
        .children(pictures.collect::<Vec<_>>())
}

pub struct ImageTrail {
    key: Key,
    images: Vec<ImageTrailImage>,
    children: Vec<AnyElement>,
    look: Look,
    image_look: Look,
    distance: f64,
    max_visible: usize,
    lifetime: u64,
    persist: bool,
}

component!(ImageTrail);
ndekoui_gpui::default_new!(ImageTrail);

impl ImageTrail {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            images: Vec::new(),
            children: Vec::new(),
            look: Look::new(),
            image_look: Look::new(),
            distance: DEFAULT_DISTANCE,
            max_visible: DEFAULT_MAX_VISIBLE,
            lifetime: DEFAULT_LIFETIME,
            persist: false,
        }
    }

    pub fn images(mut self, images: Vec<ImageTrailImage>) -> Self {
        self.images = images;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn image_look(mut self, image_look: Look) -> Self {
        self.image_look = image_look;
        self
    }

    pub fn distance(mut self, distance: f64) -> Self {
        self.distance = distance;
        self
    }

    pub fn max_visible(mut self, max_visible: usize) -> Self {
        self.max_visible = max_visible;
        self
    }

    pub fn lifetime(mut self, lifetime: u64) -> Self {
        self.lifetime = lifetime;
        self
    }

    pub fn persist(mut self, persist: bool) -> Self {
        self.persist = persist;
        self
    }
}

impl ParentElement for ImageTrail {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Follows the pointer over the box, and leaves a print each time it has gone far enough.
fn watcher(trail: CopyValue<Trail>, turn: Signal<u32>, rules: Rules) -> impl IntoElement {
    let watcher = canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, _| {
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
                if !phase.capture() {
                    return;
                }
                if !hitbox.is_hovered(window) {
                    trail.with_mut(|trail| trail.last = None);
                    return;
                }
                let at = event.position - bounds.origin;
                let is_far = trail.with(|trail| trail.has_moved_far_enough(at, rules.distance));
                if !is_far {
                    return;
                }
                trail.with_mut(|trail| trail.leave_print(at, rules));
                let redraw = move || turn.with_mut(|turn| *turn += 1);
                redraw();
                if let Some(lifetime) = rules.lifetime {
                    start_timeout(redraw, lifetime);
                }
            });
        },
    );
    watcher.absolute().inset_0()
}

impl RenderOnce for ImageTrail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let trail = use_hook(window, cx, || CopyValue::new(Trail::default()));
        let turn = use_signal(window, cx, || 0_u32);
        let _ = turn.get();
        let is_still = use_prefers_reduced_motion(cx);
        let can_draw = !is_still && !self.images.is_empty();
        let rules = Rules {
            distance: self.distance,
            max_visible: self.max_visible,
            lifetime: (!self.persist).then_some(self.lifetime),
        };
        let now = now_ms();
        trail.with_mut(|trail| trail.prints.retain(|print| !print.is_gone(now)));
        let prints = trail.with(|trail| trail.prints.clone());
        let is_moving = prints.iter().any(|print| print.is_moving(now));
        if is_moving {
            window.request_animation_frame();
        }
        let look = cn([picture_look(), self.image_look]);
        let layer = div().absolute().inset_0().overflow_hidden();
        let layer = layer.when(can_draw, |layer| {
            let images = self.images;
            let preload = preload(&images);
            let pictures = prints.into_iter().map(move |print| {
                let source = images[print.number % images.len()].src.clone();
                let picture = img(SharedString::from(source)).look(look.clone());
                div().look(print.look(now)).child(picture)
            });
            layer
                .child(preload)
                .children(pictures)
                .child(watcher(trail, turn, rules))
        });
        let root = Look::new().relative().overflow_hidden();
        div()
            .look(cn([root, self.look]))
            .child(layer)
            .child(div().relative().children(self.children))
    }
}
