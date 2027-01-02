use ndekoui_gpui::paint::{Shape, circle, ellipse, line, rect, vector};
use ndekoui_gpui::prelude::*;

use super::session::LoadStatus;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlateTone {
    Ok,
    Error,
    Running,
}

const VIEW_WIDTH: f32 = 200.0;

const VIEW_HEIGHT: f32 = 128.0;

const PLATE_TOPS: [f32; 3] = [14.0, 50.0, 86.0];

const MIDDLE_PLATE: usize = 1;

const LIGHT_RADIUS: f32 = 3.0;

const FIRST_LIGHT_X: f32 = 46.0;

const LIGHT_XS: [f32; 3] = [FIRST_LIGHT_X, 56.0, 66.0];

const OTHER_LIGHT_XS: [f32; 2] = [56.0, 66.0];

const VENT_XS: [f32; 3] = [140.0, 146.0, 152.0];

const FILL_MS: u64 = 300;

const BLINK_MS: u64 = 900;

const BLINK_STAGGER_MS: u64 = 150;

const DIMMED: f32 = 0.25;

fn first_light_fill_of(tone: PlateTone) -> Hsla {
    match tone {
        PlateTone::Ok => theme().success,
        PlateTone::Error => theme().destructive,
        PlateTone::Running => theme().info,
    }
}

fn plate_tint_of(tone: PlateTone) -> Hsla {
    match tone {
        PlateTone::Ok => theme().success.opacity(0.0),
        PlateTone::Error => theme().destructive.opacity(0.07),
        PlateTone::Running => theme().info.opacity(0.06),
    }
}

fn middle_tone_of(status: LoadStatus) -> PlateTone {
    if status == LoadStatus::Retrying {
        return PlateTone::Running;
    }
    if status == LoadStatus::Recovered {
        return PlateTone::Ok;
    }
    PlateTone::Error
}

fn tone_of(index: usize, status: LoadStatus) -> PlateTone {
    if index == MIDDLE_PLATE {
        return middle_tone_of(status);
    }
    PlateTone::Ok
}

fn filled(color: Hsla) -> Look {
    Look::new().fill(color)
}

fn gliding_fill(color: Hsla) -> Look {
    filled(color).transition(Moves::COLORS, FILL_MS, Curve::Default)
}

fn blink(time: f32) -> Pose {
    let share = 1.0 - (2.0 * time - 1.0).abs();
    Pose {
        opacity: DIMMED + (1.0 - DIMMED) * share,
        ..Pose::REST
    }
}

/// The lights of a plate at work are over the drawing: it is not drawn again at each step.
fn running_light(index: usize, x: f32, y: f32) -> impl IntoElement {
    let left = (x - LIGHT_RADIUS) / VIEW_WIDTH;
    let top = (y - LIGHT_RADIUS) / VIEW_HEIGHT;
    let side = LIGHT_RADIUS * 2.0;
    let animation = Animation::Custom(Keyframes {
        ms: BLINK_MS,
        is_endless: true,
        curve: Curve::InOut,
        pose: blink,
    });
    let delay = index as u64 * BLINK_STAGGER_MS;
    let light = Look::new()
        .absolute()
        .left(relative(left))
        .top(relative(top))
        .w(relative(side / VIEW_WIDTH))
        .h(relative(side / VIEW_HEIGHT))
        .rounded_full()
        .bg(theme().info)
        .animate(animation)
        .animation_delay(delay);
    div().id(index).look(light)
}

fn light_y_of(top: f32) -> f32 {
    top + 14.0
}

fn plate(top: f32, tone: PlateTone) -> Vec<Shape> {
    let ink = theme().foreground;
    let light_y = light_y_of(top);
    let plate = || rect(30.0, top, 140.0, 28.0, 7.0);
    let edge = filled(theme().card)
        .stroke(theme().border)
        .stroke_width(px(1.0));
    let outlined = plate().look(edge);
    let mut shapes = vec![
        outlined.attribute("vector-effect", "non-scaling-stroke"),
        plate().look(gliding_fill(plate_tint_of(tone))),
    ];
    let first = circle(FIRST_LIGHT_X, light_y, LIGHT_RADIUS);
    let is_running = tone == PlateTone::Running;
    let mut first_fill = first_light_fill_of(tone);
    let mut other_fill = ink.opacity(0.15);
    if is_running {
        first_fill = first_fill.opacity(0.0);
        other_fill = other_fill.opacity(0.0);
    }
    shapes.push(first.look(filled(first_fill)));
    for x in OTHER_LIGHT_XS {
        let other = circle(x, light_y, LIGHT_RADIUS);
        shapes.push(other.look(filled(other_fill)));
    }
    let bar = rect(82.0, light_y - 2.0, 40.0, 4.0, 2.0);
    shapes.push(bar.look(filled(ink.opacity(0.1))));
    let vent_look = Look::new().stroke(ink.opacity(0.15)).stroke_width(px(1.5));
    for x in VENT_XS {
        let vent = line((x, top + 9.0), (x, top + 19.0));
        let vent = vent.look(vent_look.clone());
        shapes.push(vent.attribute("stroke-linecap", "round"));
    }
    shapes
}

pub struct ServerStack {
    key: Key,
    status: LoadStatus,
}

component!(ServerStack);

impl ServerStack {
    #[track_caller]
    pub fn new(status: LoadStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for ServerStack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let status = self.status;
        let ground = ellipse(100.0, 122.0, 76.0, 4.0);
        let ground = ground.look(filled(theme().foreground.opacity(0.05)));
        let plates = PLATE_TOPS.into_iter().enumerate();
        let plates = plates.flat_map(|(index, top)| plate(top, tone_of(index, status)));
        let is_running = status == LoadStatus::Retrying;
        let lights_y = light_y_of(PLATE_TOPS[MIDDLE_PLATE]);
        let drawing = vector(VIEW_WIDTH, VIEW_HEIGHT)
            .look(Look::new().w_full().max_w(rems(12.0)))
            .data("aria-hidden", true)
            .shape(ground)
            .shapes(plates);
        if !is_running {
            return drawing;
        }
        let lights = LIGHT_XS.into_iter().enumerate();
        drawing.children(lights.map(|(index, x)| running_light(index, x, lights_y)))
    }
}
