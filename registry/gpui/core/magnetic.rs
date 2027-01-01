use gpui::{Bounds, Hitbox, MouseMoveEvent, Pixels, Point, point};
use ndekoui_gpui::look::parent_box;
use ndekoui_gpui::motion::{Carry, Mover, SpringOptions, SpringValue, use_spring_follow};
use ndekoui_gpui::prelude::*;

const PULL_SPRING: SpringOptions = SpringOptions::physical(26.7, 4.1, 0.2);

#[allow(dead_code, reason = "an app uses only some of the areas")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MagneticActionArea {
    #[default]
    Itself,
    Parent,
    Global,
}

fn pull_of(distance: Point<Pixels>, intensity: f64, range: f64) -> (f64, f64) {
    let distance_x = f64::from(distance.x);
    let distance_y = f64::from(distance.y);
    let absolute = distance_x.hypot(distance_y);
    if absolute > range {
        return (0.0, 0.0);
    }
    let scale = 1.0 - absolute / range;
    let pull_x = distance_x * intensity * scale;
    let pull_y = distance_y * intensity * scale;
    (pull_x, pull_y)
}

#[derive(Clone, Copy)]
struct Magnet {
    x: SpringValue,
    y: SpringValue,
    intensity: f64,
    range: f64,
    area: MagneticActionArea,
    is_still: bool,
    was_pulled: CopyValue<bool>,
    parent: CopyValue<Bounds<Pixels>>,
}

impl Magnet {
    fn shift(self) -> Point<Pixels> {
        point(px(self.x.get() as f32), px(self.y.get() as f32))
    }

    fn feels(self, pointer: Point<Pixels>, own: &Hitbox, window: &Window) -> bool {
        match self.area {
            MagneticActionArea::Itself => own.is_hovered(window),
            MagneticActionArea::Parent => self.parent.get().contains(&pointer),
            MagneticActionArea::Global => true,
        }
    }

    fn follow(self, pointer: Point<Pixels>, own: &Hitbox, window: &Window) {
        let is_pulled = !self.is_still && self.feels(pointer, own, window);
        let was_pulled = self.was_pulled.get();
        self.was_pulled.set(is_pulled);
        if is_pulled {
            let distance = pointer - own.bounds.center();
            let (pull_x, pull_y) = pull_of(distance, self.intensity, self.range);
            self.x.aim(pull_x);
            self.y.aim(pull_y);
            return;
        }
        if was_pulled {
            self.x.aim(0.0);
            self.y.aim(0.0);
        }
    }
}

impl Mover for Magnet {
    fn placed(&self, _: Bounds<Pixels>, _: &mut Window, _: &mut App) -> Point<Pixels> {
        self.parent.set(parent_box());
        self.shift()
    }

    fn listens(&self) -> bool {
        true
    }

    fn listen(&self, hitbox: Hitbox, window: &mut Window, _: &mut App) {
        let magnet = *self;
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
            if phase.capture() {
                magnet.follow(event.position, &hitbox, window);
            }
        });
    }
}

pub struct Magnetic {
    key: Key,
    children: Vec<AnyElement>,
    intensity: f64,
    range: f64,
    action_area: MagneticActionArea,
    spring_options: SpringOptions,
}

component!(Magnetic);
ndekoui_gpui::default_new!(Magnetic);

impl Magnetic {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
            intensity: 0.6,
            range: 100.0,
            action_area: MagneticActionArea::default(),
            spring_options: PULL_SPRING,
        }
    }

    pub fn intensity(mut self, intensity: f64) -> Self {
        self.intensity = intensity;
        self
    }

    pub fn range(mut self, range: f64) -> Self {
        self.range = range;
        self
    }

    pub fn action_area(mut self, action_area: MagneticActionArea) -> Self {
        self.action_area = action_area;
        self
    }

    pub fn spring_options(mut self, spring_options: SpringOptions) -> Self {
        self.spring_options = spring_options;
        self
    }
}

impl ParentElement for Magnetic {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Magnetic {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let magnet = Magnet {
            x: use_spring_follow(window, cx, 0.0, self.spring_options),
            y: use_spring_follow(window, cx, 0.0, self.spring_options),
            intensity: self.intensity,
            range: self.range,
            area: self.action_area,
            is_still: use_prefers_reduced_motion(cx),
            was_pulled: use_hook(window, cx, || CopyValue::new(false)),
            parent: use_hook(window, cx, || CopyValue::new(Bounds::default())),
        };
        div().children(self.children).carried(magnet)
    }
}
