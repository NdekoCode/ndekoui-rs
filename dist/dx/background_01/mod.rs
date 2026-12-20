use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use self::parts::demo_band::DemoBand;
use self::parts::hue::{DEFAULT_HUE, use_hue_cycle};
use self::parts::loops::{loops_js, use_scene};
use self::parts::soft_field::soft_field_of;
use crate::components::button::Button;

const FIELD_SHAPE: &str = "closest-side";

const HOST_CLASS: &str =
    "pointer-events-none absolute inset-0 overflow-hidden transition-colors duration-500";

/// A soft field: where it rests, how strong its hue is, and the path it
/// drifts along.
struct Field {
    id: &'static str,
    left: &'static str,
    top: &'static str,
    width: &'static str,
    strength: f64,
    /// Milliseconds for one round of the path. The three differ, so the
    /// fields never drift in step.
    period_ms: f64,
    path: [&'static str; 4],
}

const FIELDS: [Field; 3] = [
    Field {
        id: "near",
        left: "26%",
        top: "34%",
        width: "min(64%, 46rem)",
        strength: 24.0,
        period_ms: 47000.0,
        path: [
            "translate(0%, 0%) scale(1)",
            "translate(14%, 8%) scale(1.08)",
            "translate(5%, -10%) scale(0.94)",
            "translate(0%, 0%) scale(1)",
        ],
    },
    Field {
        id: "far",
        left: "74%",
        top: "70%",
        width: "min(56%, 40rem)",
        strength: 17.0,
        period_ms: 61000.0,
        path: [
            "translate(0%, 0%) scale(1)",
            "translate(-12%, -9%) scale(0.93)",
            "translate(-4%, 10%) scale(1.07)",
            "translate(0%, 0%) scale(1)",
        ],
    },
    Field {
        id: "high",
        left: "54%",
        top: "16%",
        width: "min(42%, 30rem)",
        strength: 13.0,
        period_ms: 79000.0,
        path: [
            "translate(0%, 0%) scale(1)",
            "translate(10%, 12%) scale(1.1)",
            "translate(-13%, 5%) scale(0.96)",
            "translate(0%, 0%) scale(1)",
        ],
    },
];

fn rest_of(field: &Field) -> String {
    let background_image = soft_field_of(FIELD_SHAPE, field.strength);
    format!(
        "left:{};top:{};width:{};background-image:{background_image}",
        field.left, field.top, field.width
    )
}

/// Each leg eases in and out, so a field turns at a waypoint without a
/// corner in its path.
fn leg_to(transform: &str) -> String {
    format!("{{\"transform\":\"{transform}\",\"easing\":\"ease-in-out\"}}")
}

fn path_of(field: &Field) -> String {
    let legs: Vec<String> = field
        .path
        .iter()
        .map(|transform| leg_to(transform))
        .collect();
    let joined = legs.join(",");
    format!("[{joined}]")
}

/// Starts the drift of each field on the matching child of the host, and
/// runs them while the host shows.
const DRIFT_BODY: &str = r#"(host) => {
__HELPERS__
const drifts = [];
__FIELDS__.forEach(([path, duration], index) => {
  const element = host.children.item(index);
  if (!element) {
    return;
  }
  const drift = element.animate(path, { duration, iterations: Infinity });
  drifts.push(drift);
});
return runWhileShowing(host, drifts);
}"#;

fn drift_of(field: &Field) -> String {
    let path = path_of(field);
    let period = field.period_ms;
    format!("[{path},{period}]")
}

fn body_of(should_reduce_motion: bool, count: usize) -> Option<String> {
    if should_reduce_motion {
        return None;
    }
    let fields: Vec<String> = FIELDS.iter().take(count).map(drift_of).collect();
    let fields = fields.join(",");
    let fields = format!("[{fields}]");
    let helpers = loops_js();
    let body = DRIFT_BODY.replace("__HELPERS__", &helpers);
    let body = body.replace("__FIELDS__", &fields);
    Some(body)
}

/// Three fields of one hue drifting behind a band, with a button that
/// steps the hue.
#[component]
pub fn Background01() -> Element {
    let cycle = use_hue_cycle();
    let hue = cycle.hue();
    rsx! {
        DemoBand {
            title: "Three fields of one hue, drifting",
            background: rsx! {
                DriftingFields { hue }
            },
            Button { onclick: move |_| cycle.next_hue(), "Change hue" }
        }
    }
}

/// Up to three soft fields of one hue that drift behind content. Each is a
/// radial gradient that fades to nothing, moved by a transform alone: no
/// filter, and nothing repainted while they drift. It fills its parent,
/// which must be positioned. Under reduced motion the fields rest in place.
#[component]
fn DriftingFields(
    #[props(into)] class: Option<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`.
    /// The fields wear it at different strengths.
    #[props(into, default = DEFAULT_HUE.to_string())]
    hue: String,
    /// How many fields drift, from 1 to 3.
    #[props(default = 3)]
    count: usize,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let body = body_of(should_reduce_motion(), count);
    let scene = use_scene(body);
    let caller_class = class.unwrap_or_default();
    let host_class = cn(&[HOST_CLASS, &caller_class]);
    rsx! {
        div {
            aria_hidden: "true",
            style: "color:{hue}",
            class: host_class,
            "data-ndekoui-scene": scene.mark(),
            onmounted: move |event| scene.on_mounted(event),
            for field in FIELDS.iter().take(count) {
                div {
                    key: "{field.id}",
                    style: rest_of(field),
                    class: "absolute aspect-5/4 -translate-1/2",
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
