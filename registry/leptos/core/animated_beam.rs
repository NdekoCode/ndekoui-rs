use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::{DomRect, Element};
use ndekoui_leptos::motion::observe_size;
use ndekoui_leptos::visibility::use_in_view;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct BeamGeometry {
    width: f64,
    height: f64,
    start: Point,
    end: Point,
}

const HEAD_LENGTH: f64 = 0.35;

const TRAVEL_SPLINES: &str = "0.77 0 0.175 1;0 0 1 1";

const BEAM_CLASS: &str = "pointer-events-none absolute inset-0 size-full";

fn centre_of(element: &Element, origin: &DomRect) -> Point {
    let rect = element.get_bounding_client_rect();
    let left = rect.left() - origin.left();
    let top = rect.top() - origin.top();
    Point {
        x: left + rect.width() / 2.0,
        y: top + rect.height() / 2.0,
    }
}

fn shifted_of(point: Point, offset: Point) -> Point {
    Point {
        x: point.x + offset.x,
        y: point.y + offset.y,
    }
}

fn curved_path_of(start: Point, end: Point, curvature: f64) -> String {
    let delta_x = end.x - start.x;
    let delta_y = end.y - start.y;
    let distance = delta_x.hypot(delta_y);
    let length = distance.max(1.0);
    let bend_x = -delta_y / length * curvature;
    let bend_y = delta_x / length * curvature;
    let control_x = (start.x + end.x) / 2.0 + bend_x;
    let control_y = (start.y + end.y) / 2.0 + bend_y;
    let from = format!("M {},{}", start.x, start.y);
    let to = format!("Q {control_x},{control_y} {},{}", end.x, end.y);
    format!("{from} {to}")
}

fn point_along(start: Point, end: Point, progress: f64) -> Point {
    let step_x = (end.x - start.x) * progress;
    let step_y = (end.y - start.y) * progress;
    Point {
        x: start.x + step_x,
        y: start.y + step_y,
    }
}

struct Travel {
    tail_from: Point,
    tail_to: Point,
    head_from: Point,
    head_to: Point,
}

fn travel_of(geometry: &BeamGeometry, reverse: bool) -> Travel {
    let mut start = geometry.start;
    let mut end = geometry.end;
    if reverse {
        std::mem::swap(&mut start, &mut end);
    }
    Travel {
        tail_from: point_along(start, end, -HEAD_LENGTH),
        tail_to: end,
        head_from: start,
        head_to: point_along(start, end, 1.0 + HEAD_LENGTH),
    }
}

#[derive(Clone)]
struct BeamTiming {
    round: String,
    begin: String,
    key_times: String,
}

fn timing_of(duration: f64, delay: f64, repeat_delay: f64) -> BeamTiming {
    let round = duration + repeat_delay;
    let travel_share = duration / round;
    BeamTiming {
        round: format!("{round}s"),
        begin: format!("{delay}s"),
        key_times: format!("0;{travel_share};1"),
    }
}

fn moving(
    attribute: &'static str,
    from: impl Fn() -> f64 + Send + Sync + 'static,
    to: impl Fn() -> f64 + Send + Sync + 'static,
    timing: BeamTiming,
) -> impl IntoView {
    let values = move || {
        let from = from();
        let to = to();
        format!("{from};{to};{to}")
    };
    let BeamTiming {
        round,
        begin,
        key_times,
    } = timing;

    view! {
        <animate
            attributeName=attribute
            values=values
            dur=round
            begin=begin
            keyTimes=key_times
            calcMode="spline"
            keySplines=TRAVEL_SPLINES
            repeatCount="indefinite"
        />
    }
}

#[component]
pub fn AnimatedBeam(
    container_ref: NodeRef<Div>,
    from_ref: NodeRef<Div>,
    to_ref: NodeRef<Div>,
    #[prop(optional)] curvature: f64,
    #[prop(optional)] reverse: bool,
    #[prop(default = 3.0)] duration: f64,
    #[prop(optional)] delay: f64,
    #[prop(default = 1.0)] repeat_delay: f64,
    #[prop(optional)] start_x_offset: f64,
    #[prop(optional)] start_y_offset: f64,
    #[prop(optional)] end_x_offset: f64,
    #[prop(optional)] end_y_offset: f64,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let is_in_view = use_in_view(container_ref, 0.0);
    let measured = RwSignal::new(None::<BeamGeometry>);
    let gradient_id = format!("beam-{}", use_id());
    let gradient_id = StoredValue::new(gradient_id);
    let start_offset = Point {
        x: start_x_offset,
        y: start_y_offset,
    };
    let end_offset = Point {
        x: end_x_offset,
        y: end_y_offset,
    };
    Effect::new(move |_| {
        let Some(container) = container_ref.get() else {
            return;
        };
        let Some(from) = from_ref.get() else {
            return;
        };
        let Some(to) = to_ref.get() else {
            return;
        };
        let measured_container = container.clone();
        let measured_from = from.clone();
        let measured_to = to.clone();
        observe_size(&[&container, &from, &to], move || {
            let origin = measured_container.get_bounding_client_rect();
            let from_centre = centre_of(&measured_from, &origin);
            let to_centre = centre_of(&measured_to, &origin);
            let geometry = BeamGeometry {
                width: origin.width(),
                height: origin.height(),
                start: shifted_of(from_centre, start_offset),
                end: shifted_of(to_centre, end_offset),
            };
            measured.set(Some(geometry));
        });
    });
    let is_measured = Memo::new(move |_| measured.get().is_some());
    let is_travelling = Memo::new(move |_| is_in_view.get() && !prefers_reduced_motion.get());
    let view_box = move || {
        let geometry = measured.get()?;
        let BeamGeometry { width, height, .. } = geometry;
        Some(format!("0 0 {width} {height}"))
    };
    let path = move || {
        let geometry = measured.get()?;
        Some(curved_path_of(geometry.start, geometry.end, curvature))
    };
    let along = move |read: fn(&Travel) -> f64| {
        move || {
            let geometry = measured.get();
            geometry.map_or(0.0, |geometry| {
                let travel = travel_of(&geometry, reverse);
                read(&travel)
            })
        }
    };
    let beam_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[BEAM_CLASS, &caller_class])
    };
    let timing = StoredValue::new(timing_of(duration, delay, repeat_delay));
    let light = move || {
        let gradient_id = gradient_id.get_value();
        let stroke = format!("url(#{gradient_id})");
        let timing = timing.get_value();
        view! {
            <path d=path stroke=stroke stroke-width="2" stroke-linecap="round" />
            <defs>
                <linearGradient
                    id=gradient_id
                    gradientUnits="userSpaceOnUse"
                    x1=along(|travel| travel.tail_from.x)
                    y1=along(|travel| travel.tail_from.y)
                    x2=along(|travel| travel.head_from.x)
                    y2=along(|travel| travel.head_from.y)
                >
                    {moving(
                        "x1",
                        along(|travel| travel.tail_from.x),
                        along(|travel| travel.tail_to.x),
                        timing.clone(),
                    )}
                    {moving(
                        "y1",
                        along(|travel| travel.tail_from.y),
                        along(|travel| travel.tail_to.y),
                        timing.clone(),
                    )}
                    {moving(
                        "x2",
                        along(|travel| travel.head_from.x),
                        along(|travel| travel.head_to.x),
                        timing.clone(),
                    )}
                    {moving(
                        "y2",
                        along(|travel| travel.head_from.y),
                        along(|travel| travel.head_to.y),
                        timing,
                    )}
                    <stop offset="0" style="stop-color:var(--primary)" stop-opacity="0" />
                    <stop offset="0.75" style="stop-color:var(--primary)" />
                    <stop offset="1" style="stop-color:var(--primary)" stop-opacity="0" />
                </linearGradient>
            </defs>
        }
    };

    view! {
        <Show when=move || is_measured.get()>
            <svg aria-hidden="true" class=beam_class viewBox=view_box fill="none">
                <path
                    d=path
                    class="stroke-foreground/12"
                    stroke-width="1.5"
                    stroke-linecap="round"
                />
                <Show when=move || is_travelling.get()>{light}</Show>
            </svg>
        </Show>
    }
}

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BeamNodeSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl BeamNodeSize {
    fn classes(self) -> &'static str {
        match self {
            Self::Sm => "size-10 rounded-lg [&_svg]:size-4",
            Self::Md => "size-12 rounded-xl [&_svg]:size-5",
            Self::Lg => "size-16 rounded-2xl [&_svg]:size-6",
        }
    }
}

#[allow(dead_code, reason = "an app uses only some of the materials")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BeamNodeMaterial {
    #[default]
    Tile,
    Keycap,
    Gem,
}

impl BeamNodeMaterial {
    fn classes(self) -> &'static str {
        match self {
            Self::Tile => "bg-muted text-muted-foreground",
            Self::Keycap => "keycap-3d text-muted-foreground",
            Self::Gem => "gem-plate [--gem:var(--primary)]",
        }
    }
}

const NODE_CLASS: &str = "relative z-10 grid shrink-0 place-items-center";

#[component]
pub fn BeamNode(
    #[prop(optional)] node_ref: NodeRef<Div>,
    #[prop(optional)] material: BeamNodeMaterial,
    #[prop(optional)] size: BeamNodeSize,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let node_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[
            NODE_CLASS,
            material.classes(),
            size.classes(),
            &caller_class,
        ])
    };

    view! {
        <div node_ref=node_ref class=node_class>
            {children()}
        </div>
    }
}
