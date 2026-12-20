use dioxus::prelude::*;
use ndekoui_dioxus::motion::{SpringOptions, use_page_script, use_spring_follow};
use ndekoui_dioxus::use_prefers_reduced_motion;

const PULL_SPRING: SpringOptions = SpringOptions::physical(26.7, 4.1, 0.2);

/// Says how far the pointer is from the element's centre while it is in the
/// action area, and nothing once it is out of it.
const ATTRACT: &str = r#"
const area = '__AREA__';
const owners = { itself: element, parent: element.parentElement };
const owner = owners[area];
let isAttracting = area === 'global';
let wasAttracting = false;
function release() {
  wasAttracting = false;
  dioxus.send(null);
}
function follow(event) {
  if (!isAttracting) {
    if (wasAttracting) {
      release();
    }
    return;
  }
  wasAttracting = true;
  const rect = element.getBoundingClientRect();
  const centreX = rect.left + rect.width / 2;
  const centreY = rect.top + rect.height / 2;
  dioxus.send([event.clientX - centreX, event.clientY - centreY]);
}
listen(document, 'mousemove', follow);
if (owner) {
  listen(owner, 'mouseenter', () => {
    isAttracting = true;
  });
  listen(owner, 'mouseleave', () => {
    isAttracting = false;
    if (area === 'itself') {
      release();
    }
  });
}
"#;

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

impl MagneticActionArea {
    /// The area's name in the script.
    fn name(self) -> &'static str {
        match self {
            Self::Itself => "itself",
            Self::Parent => "parent",
            Self::Global => "global",
        }
    }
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

/// An element the pointer pulls towards itself, on a spring, once it comes
/// within range. Under reduced motion it stays in place.
#[component]
pub fn Magnetic(
    children: Element,
    /// How much of the pointer's distance the element covers.
    #[props(default = 0.6)]
    intensity: f64,
    /// How far the pull reaches, in pixels from the element's centre.
    #[props(default = 100.0)]
    range: f64,
    /// Where the pointer must be for the element to feel it.
    #[props(default)]
    action_area: MagneticActionArea,
    /// The spring the element moves on.
    #[props(default = PULL_SPRING)]
    spring_options: SpringOptions,
) -> Element {
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let x = use_spring_follow(0.0, spring_options);
    let y = use_spring_follow(0.0, spring_options);
    let source = ATTRACT.replace("__AREA__", action_area.name());
    let page = use_page_script(&source, move |distance: Option<(f64, f64)>| {
        let is_still = *prefers_reduced_motion.peek();
        let felt = distance.filter(|_| !is_still);
        let Some(distance) = felt else {
            x.aim(0.0);
            y.aim(0.0);
            return;
        };
        let (pull_x, pull_y) = pull_of(distance, intensity, range);
        x.aim(pull_x);
        y.aim(pull_y);
    });
    let transform = transform_of(x.get(), y.get());

    rsx! {
        div {
            style: "transform:{transform}",
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            {children}
        }
    }
}
