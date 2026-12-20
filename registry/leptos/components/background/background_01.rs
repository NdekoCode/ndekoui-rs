use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use leptos::web_sys::Element;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::demo_band::DemoBand;
use super::parts::hue::{DEFAULT_HUE, use_hue_cycle};
use super::parts::loops::{animate, use_loops};
use super::parts::soft_field::soft_field_of;
use crate::components::ui::button::Button;

const FIELD_SHAPE: &str = "closest-side";

const HOST_CLASS: &str =
    "pointer-events-none absolute inset-0 overflow-hidden transition-colors duration-500";

/// A soft field: where it rests, how strong its hue is, and the path it
/// drifts along.
struct Field {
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

fn drifts_of(host: &Element, count: usize) -> Vec<JsValue> {
    let children = host.children();
    let mut drifts = Vec::new();
    for (index, field) in FIELDS.iter().take(count).enumerate() {
        let position = u32::try_from(index).unwrap_or_default();
        let Some(element) = children.item(position) else {
            continue;
        };
        let path = path_of(field);
        let options = format!("{{\"duration\":{}}}", field.period_ms);
        let drift = animate(&element, &path, &options, true);
        if let Some(drift) = drift {
            drifts.push(drift);
        }
    }
    drifts
}

/// Three fields of one hue drifting behind a band, with a button that
/// steps the hue.
#[component]
pub fn Background01() -> impl IntoView {
    let cycle = use_hue_cycle();
    let hue = Signal::derive(move || cycle.hue().to_string());
    view! {
        <DemoBand
            title="Three fields of one hue, drifting"
            background=move || view! { <DriftingFields hue=hue /> }
        >
            <Button on_click=move |_| cycle.next_hue()>"Change hue"</Button>
        </DemoBand>
    }
}

/// Up to three soft fields of one hue that drift behind content. Each is a
/// radial gradient that fades to nothing, moved by a transform alone: no
/// filter, and nothing repainted while they drift. It fills its parent,
/// which must be positioned. Under reduced motion the fields rest in place.
#[component]
fn DriftingFields(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`.
    /// The fields wear it at different strengths.
    #[prop(into, default = Signal::stored(DEFAULT_HUE.to_string()))]
    hue: Signal<String>,
    /// How many fields drift, from 1 to 3.
    #[prop(into, default = Signal::stored(3))]
    count: Signal<usize>,
) -> impl IntoView {
    let host = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let loops = use_loops(host);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let reduce = should_reduce_motion.get();
        let drifting = count.get();
        let Some(element) = host.get() else {
            return;
        };
        if reduce {
            loops.replace(Vec::new());
            return;
        }
        let drifts = drifts_of(&element, drifting);
        loops.replace(drifts);
    });
    let host_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[HOST_CLASS, &caller_class])
    };
    let host_style = move || format!("color:{}", hue.get());
    let fields = move || {
        FIELDS
            .iter()
            .take(count.get())
            .map(|field| {
                view! { <div style=rest_of(field) class="absolute aspect-5/4 -translate-1/2" /> }
            })
            .collect_view()
    };
    view! {
        <div node_ref=host aria-hidden="true" style=host_style class=host_class>
            {fields}
        </div>
    }
}
