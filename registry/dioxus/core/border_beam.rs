use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::use_page_script;
use ndekoui_dioxus::use_prefers_reduced_motion;

const MS_PER_SECOND: f64 = 1000.0;

/// Says the size of the beam's box, and the radius of its parent's corner,
/// each time the box changes.
const MEASURE: &str = r#"
function radiusOf(parent) {
  if (!parent) {
    return 0;
  }
  const corner = getComputedStyle(parent).borderTopLeftRadius;
  return Number.parseFloat(corner) || 0;
}
const observer = new ResizeObserver(() => {
  const rect = element.getBoundingClientRect();
  dioxus.send([rect.width, rect.height, radiusOf(element.parentElement)]);
});
observer.observe(element);
onClose(() => observer.disconnect());
"#;

/// Sends the beam round the border, from where it last was. It pauses off
/// screen, and once it has faded out when it is not active.
const TRAVEL: &str = r#"
const reducesMotion = __REDUCED__;
if (reducesMotion) {
  return;
}
const pauseAfterFadeMs = 200;
const keyframes = [
  { strokeDashoffset: '__START__' },
  { strokeDashoffset: '__END__' },
];
const animation = element.animate(keyframes, {
  duration: __DURATION__,
  iterations: Infinity,
});
animation.currentTime = element.ndekouiBeamTime ?? 0;
let isActive = false;
let isOnScreen = false;
let pausing = 0;
function update() {
  clearTimeout(pausing);
  if (isActive && isOnScreen) {
    animation.play();
    return;
  }
  pausing = setTimeout(() => animation.pause(), pauseAfterFadeMs);
}
onTold = (message) => {
  isActive = message === 'run';
  update();
};
const observer = new IntersectionObserver((entries) => {
  isOnScreen = entries.at(-1).isIntersecting;
  update();
});
observer.observe(element.ownerSVGElement);
onClose(() => {
  clearTimeout(pausing);
  observer.disconnect();
  element.ndekouiBeamTime = animation.currentTime;
  animation.cancel();
});
"#;

/// The box the beam goes round, and the radius of its corners.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Frame {
    width: f64,
    height: f64,
    radius: f64,
}

/// One layer of the tail: its share of the beam's length, and its opacity.
struct TailLayer {
    share: f64,
    opacity: f64,
}

const TAIL_LAYERS: [TailLayer; 5] = [
    TailLayer {
        share: 1.0,
        opacity: 0.14,
    },
    TailLayer {
        share: 0.72,
        opacity: 0.2,
    },
    TailLayer {
        share: 0.46,
        opacity: 0.3,
    },
    TailLayer {
        share: 0.24,
        opacity: 0.5,
    },
    TailLayer {
        share: 0.08,
        opacity: 1.0,
    },
];

const BEAM_CLASS: &str = "text-primary pointer-events-none absolute inset-0 size-full overflow-visible transition-opacity duration-300 ease-(--ease-out-strong) data-[active=false]:duration-150";

/// The box with its corners, which are at most half of its short side.
fn frame_of(size: (f64, f64, f64), radius: Option<f64>) -> Frame {
    let (width, height, parent_radius) = size;
    let radius = radius.unwrap_or(parent_radius);
    let short_side = width.min(height);
    let half_side = short_side / 2.0;
    Frame {
        width,
        height,
        radius: radius.min(half_side),
    }
}

fn perimeter_of(frame: &Frame) -> f64 {
    let straight_width = frame.width - frame.radius * 2.0;
    let straight_height = frame.height - frame.radius * 2.0;
    let corners = std::f64::consts::PI * 2.0 * frame.radius;
    straight_width * 2.0 + straight_height * 2.0 + corners
}

/// The dashes that draw a layer. Every layer of the tail shares the head, so
/// the stacked opacities fade towards the tail. The head leads the travel:
/// at the end of the pattern going forward, at its start in reverse.
fn dash_of(share: f64, beam_length: f64, period: f64, reverse: bool) -> String {
    let layer_length = beam_length * share;
    if reverse {
        let gap = period - layer_length;
        return format!("{layer_length} {gap}");
    }
    let leading_gap = beam_length - layer_length;
    let trailing_gap = period - beam_length;
    format!("0 {leading_gap} {layer_length} {trailing_gap}")
}

fn travel_of(perimeter: f64, reverse: bool) -> f64 {
    if reverse {
        return perimeter;
    }
    -perimeter
}

fn opacity_of(is_active: bool) -> u8 {
    u8::from(is_active)
}

/// What the script is told: whether the beam should travel.
fn order_of(is_active: bool) -> &'static str {
    if is_active {
        return "run";
    }
    "rest"
}

/// A beam of light that goes round the border of the box around it, which
/// must be positioned, with a tail that fades. It fades out and stops when
/// it is not active, stops off screen, and stays still under reduced
/// motion.
#[component]
pub fn BorderBeam(
    /// One turn, in seconds.
    #[props(default = 6.0)]
    duration: f64,
    /// The beam's length, as a share of the border.
    #[props(default = 0.3)]
    length: f64,
    /// The beam's width, in pixels.
    #[props(default = 1.5)]
    width: f64,
    /// How many beams share the border, evenly spread.
    #[props(default = 1)]
    count: u32,
    /// Where the beam starts, as a share of the border.
    #[props(default)]
    offset: f64,
    /// Sends the beam the other way round.
    #[props(default)]
    reverse: bool,
    /// Whether the beam shows and travels.
    #[props(default = true)]
    active: bool,
    /// The radius of the corners, in pixels: by default, the one of the box
    /// around the beam.
    radius: Option<f64>,
    /// Classes for the beam: `text-*` sets its colour.
    #[props(into)]
    class: Option<String>,
) -> Element {
    let mut size = use_signal(|| (0.0_f64, 0.0_f64, 0.0_f64));
    let page = use_page_script(MEASURE, move |measured: (f64, f64, f64)| {
        size.set(measured);
    });
    let frame = frame_of(size(), radius);
    let has_size = perimeter_of(&frame) > 0.0;
    let opacity = opacity_of(active);
    let caller_class = class.unwrap_or_default();
    let beam_class = cn(&[BEAM_CLASS, &caller_class]);

    rsx! {
        svg {
            "aria-hidden": "true",
            "data-active": "{active}",
            class: beam_class,
            style: "opacity:{opacity}",
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            if has_size {
                BeamTrack {
                    frame,
                    duration,
                    length,
                    width,
                    count,
                    offset,
                    reverse,
                    active,
                }
            }
        }
    }
}

/// The dashes of the beam on the border, which the script moves.
#[component]
fn BeamTrack(
    frame: Frame,
    duration: f64,
    length: f64,
    width: f64,
    count: u32,
    offset: f64,
    reverse: bool,
    active: bool,
) -> Element {
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let perimeter = perimeter_of(&frame);
    let start = 0.0 - offset * perimeter;
    let end = start + travel_of(perimeter, reverse);
    let duration_ms = duration * MS_PER_SECOND;
    let reduces_motion = prefers_reduced_motion();
    let source = TRAVEL.replace("__REDUCED__", &reduces_motion.to_string());
    let source = source.replace("__START__", &start.to_string());
    let source = source.replace("__END__", &end.to_string());
    let source = source.replace("__DURATION__", &duration_ms.to_string());
    let page = use_page_script(&source, |_: bool| {});
    page.tell(order_of(active));
    let beam_count = f64::from(count.max(1));
    let period = perimeter / beam_count;
    let full_beam = length * perimeter;
    let beam_length = full_beam.min(period);

    rsx! {
        g {
            fill: "none",
            stroke: "currentColor",
            stroke_width: "{width}",
            stroke_dashoffset: "{start}",
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
            for layer in &TAIL_LAYERS {
                rect {
                    key: "{layer.share}",
                    width: "{frame.width}",
                    height: "{frame.height}",
                    rx: "{frame.radius}",
                    ry: "{frame.radius}",
                    opacity: "{layer.opacity}",
                    stroke_dasharray: dash_of(layer.share, beam_length, period, reverse),
                }
            }
        }
    }
}
