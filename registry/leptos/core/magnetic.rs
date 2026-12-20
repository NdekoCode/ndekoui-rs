use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::{HtmlElement, MouseEvent};
use ndekoui_leptos::motion::{SpringOptions, listen, use_spring_follow};
use ndekoui_leptos::use_prefers_reduced_motion;

const PULL_SPRING: SpringOptions = SpringOptions::physical(26.7, 4.1, 0.2);

/// Where the pointer must be for the element to feel it.
#[allow(dead_code, reason = "an app uses only some of the areas")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MagneticActionArea {
    /// Over the element itself, as React's `self`.
    #[default]
    Itself,
    /// Over the element's parent.
    Parent,
    /// Anywhere on the page.
    Global,
}

/// The transform motion writes for an offset: `none` at rest.
fn transform_of(x: f64, y: f64) -> String {
    let mut parts = Vec::new();
    if x != 0.0 {
        parts.push(format!("translateX({x}px)"));
    }
    if y != 0.0 {
        parts.push(format!("translateY({y}px)"));
    }
    if parts.is_empty() {
        return "none".to_string();
    }
    parts.join(" ")
}

/// How far the element is pulled when the pointer is `distance` away from
/// its centre: less and less towards the edge of the range.
fn pull_of(distance: (f64, f64), intensity: f64, range: f64) -> (f64, f64) {
    let (distance_x, distance_y) = distance;
    let absolute = distance_x.hypot(distance_y);
    if absolute > range {
        return (0.0, 0.0);
    }
    let scale = 1.0 - absolute / range;
    let pull_x = distance_x * intensity * scale;
    let pull_y = distance_y * intensity * scale;
    (pull_x, pull_y)
}

/// How far the pointer is from the centre of `element`.
fn distance_from(element: &HtmlElement, event: &MouseEvent) -> (f64, f64) {
    let rect = element.get_bounding_client_rect();
    let center_x = rect.left() + rect.width() / 2.0;
    let center_y = rect.top() + rect.height() / 2.0;
    let distance_x = f64::from(event.client_x()) - center_x;
    let distance_y = f64::from(event.client_y()) - center_y;
    (distance_x, distance_y)
}

/// An element the pointer pulls towards itself, on a spring, once it comes
/// within range. Under reduced motion it stays in place.
#[component]
pub fn Magnetic(
    children: Children,
    /// How much of the pointer's distance the element covers.
    #[prop(default = 0.6)]
    intensity: f64,
    /// How far the pull reaches, in pixels from the element's centre.
    #[prop(default = 100.0)]
    range: f64,
    /// Where the pointer must be for the element to feel it.
    #[prop(optional)]
    action_area: MagneticActionArea,
    /// The spring the element moves on.
    #[prop(default = PULL_SPRING)]
    spring_options: SpringOptions,
) -> impl IntoView {
    let element = NodeRef::<Div>::new();
    let is_hovered = StoredValue::new(false);
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let x = use_spring_follow(0.0, spring_options);
    let y = use_spring_follow(0.0, spring_options);
    let is_global = action_area == MagneticActionArea::Global;
    let is_own = action_area == MagneticActionArea::Itself;
    let release = move || {
        x.aim(0.0);
        y.aim(0.0);
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(pulled) = element.get() else {
            return;
        };
        let follow = move |event: MouseEvent| {
            let can_move = !prefers_reduced_motion.get_untracked();
            let is_attracting = is_global || is_hovered.get_value();
            let should_pull = can_move && is_attracting;
            if !should_pull {
                release();
                return;
            }
            let distance = distance_from(&pulled, &event);
            let (pull_x, pull_y) = pull_of(distance, intensity, range);
            x.aim(pull_x);
            y.aim(pull_y);
        };
        listen(&document(), "mousemove", follow);
    });
    Effect::new(move |_| {
        if action_area != MagneticActionArea::Parent {
            return;
        }
        let Some(pulled) = element.get() else {
            return;
        };
        let Some(parent) = pulled.parent_element() else {
            return;
        };
        listen(&parent, "mouseenter", move |_: MouseEvent| {
            is_hovered.set_value(true);
        });
        listen(&parent, "mouseleave", move |_: MouseEvent| {
            is_hovered.set_value(false);
        });
    });
    let enter = move |_: MouseEvent| {
        if is_own {
            is_hovered.set_value(true);
        }
    };
    let leave = move |_: MouseEvent| {
        if is_own {
            is_hovered.set_value(false);
            release();
        }
    };
    let transform = move || {
        let transform = transform_of(x.get(), y.get());
        format!("transform:{transform}")
    };

    view! {
        <div node_ref=element style=transform on:mouseenter=enter on:mouseleave=leave>
            {children()}
        </div>
    }
}
