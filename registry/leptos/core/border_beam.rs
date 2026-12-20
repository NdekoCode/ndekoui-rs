use leptos::prelude::*;
use leptos::svg::{G, Svg};
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::motion::{PlayTiming, PlayedKeyframes, observe_screen, observe_size};
use ndekoui_leptos::use_prefers_reduced_motion;

const MS_PER_SECOND: f64 = 1000.0;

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

/// The beam stops once it has faded out.
const PAUSE_AFTER_FADE_MS: u64 = 200;

const BEAM_CLASS: &str = "text-primary pointer-events-none absolute inset-0 size-full overflow-visible transition-opacity duration-300 ease-(--ease-out-strong) data-[active=false]:duration-150";

/// The radius of the element's top left corner, 0 when it has none.
fn radius_of(element: Option<Element>) -> f64 {
    let Some(element) = element else {
        return 0.0;
    };
    let style = window().get_computed_style(&element);
    let Some(style) = style.ok().flatten() else {
        return 0.0;
    };
    let corner = style.get_property_value("border-top-left-radius");
    let corner = corner.unwrap_or_default();
    // An elliptic corner gives two lengths, and a share of the box a `%`.
    let first = corner.split_whitespace().next().unwrap_or_default();
    let number = first.trim_end_matches(|letter: char| !letter.is_ascii_digit());
    number.parse().unwrap_or(0.0)
}

fn frame_of(svg: &Element, radius: Option<f64>) -> Frame {
    let rect = svg.get_bounding_client_rect();
    let width = rect.width();
    let height = rect.height();
    let radius = radius.unwrap_or_else(|| radius_of(svg.parent_element()));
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

/// A beam of light that goes round the border of the box around it, which
/// must be positioned, with a tail that fades. It fades out and stops when
/// it is not active, stops off screen, and stays still under reduced
/// motion.
#[component]
pub fn BorderBeam(
    /// One turn, in seconds.
    #[prop(default = 6.0)]
    duration: f64,
    /// The beam's length, as a share of the border.
    #[prop(default = 0.3)]
    length: f64,
    /// The beam's width, in pixels.
    #[prop(default = 1.5)]
    width: f64,
    /// How many beams share the border, evenly spread.
    #[prop(default = 1)]
    count: u32,
    /// Where the beam starts, as a share of the border.
    #[prop(optional)]
    offset: f64,
    /// Sends the beam the other way round.
    #[prop(optional)]
    reverse: bool,
    /// Whether the beam shows and travels.
    #[prop(into, default = Signal::stored(true))]
    active: Signal<bool>,
    /// The radius of the corners, in pixels: by default, the one of the box
    /// around the beam.
    #[prop(optional)]
    radius: Option<f64>,
    /// Classes for the beam: `text-*` sets its colour.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let svg = NodeRef::<Svg>::new();
    let track = NodeRef::<G>::new();
    let frame = RwSignal::new(Frame::default());
    let is_on_screen = RwSignal::new(false);
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let playing = StoredValue::new_local(None::<PlayedKeyframes>);
    // Rises each time the beam starts again.
    let starts = RwSignal::new(0_u32);
    let perimeter = Memo::new(move |_| perimeter_of(&frame.get()));
    let beam_count = f64::from(count.max(1));
    let has_size = Memo::new(move |_| perimeter.get() > 0.0);
    let start_offset = move || 0.0 - offset * perimeter.get();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(svg) = svg.get() else {
            return;
        };
        let svg: Element = svg.unchecked_into();
        let measured = svg.clone();
        observe_size(&[&svg], move || frame.set(frame_of(&measured, radius)));
        observe_screen(&svg, 0.0, move |is_shown| is_on_screen.set(is_shown));
    });
    Effect::new(move |previous_time: Option<f64>| {
        let track = track.get();
        let start = start_offset();
        let is_still = prefers_reduced_motion.get();
        let stopped = playing.try_update_value(Option::take).flatten();
        // The new round goes on from where the last one was.
        let resume_time = match &stopped {
            Some(stopped) => stopped.time(),
            None => previous_time.unwrap_or_default(),
        };
        drop(stopped);
        let should_travel = has_size.get() && !is_still;
        let Some(track) = track else {
            return resume_time;
        };
        if !should_travel {
            return resume_time;
        }
        let end = start + travel_of(perimeter.get(), reverse);
        let keyframes =
            format!(r#"[{{"strokeDashoffset":"{start}"}},{{"strokeDashoffset":"{end}"}}]"#);
        let timing = PlayTiming {
            duration_ms: duration * MS_PER_SECOND,
            rounds: f64::INFINITY,
            easing: "linear".to_string(),
            alternates: false,
            holds: false,
        };
        let started = PlayedKeyframes::start(track.unchecked_ref(), &keyframes, &timing);
        if let Some(started) = &started {
            started.set_time(resume_time);
        }
        playing.set_value(started);
        starts.update(|starts| *starts += 1);
        resume_time
    });
    Effect::new(move |_| {
        starts.track();
        let is_active = active.get();
        let is_shown = is_on_screen.get();
        let should_run = is_active && is_shown;
        if should_run {
            playing.with_value(|playing| {
                if let Some(playing) = playing {
                    playing.play();
                }
            });
            return;
        }
        let pause = move || {
            let _ = playing.try_with_value(|playing| {
                if let Some(playing) = playing {
                    playing.pause();
                }
            });
        };
        let timer = start_timeout(pause, PAUSE_AFTER_FADE_MS);
        on_cleanup(move || timer.clear());
    });
    let beam_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[BEAM_CLASS, &caller_class])
    };
    let beam_style = move || {
        let opacity = opacity_of(active.get());
        format!("opacity:{opacity}")
    };
    let layers = move || {
        TAIL_LAYERS
            .iter()
            .map(|layer| {
                let dash = move || {
                    let perimeter = perimeter.get();
                    let period = perimeter / beam_count;
                    let full_beam = length * perimeter;
                    let beam_length = full_beam.min(period);
                    dash_of(layer.share, beam_length, period, reverse)
                };
                view! {
                    <rect
                        width=move || frame.get().width
                        height=move || frame.get().height
                        rx=move || frame.get().radius
                        ry=move || frame.get().radius
                        opacity=layer.opacity
                        stroke-dasharray=dash
                    />
                }
            })
            .collect_view()
    };

    view! {
        <svg
            node_ref=svg
            aria-hidden="true"
            data-active=move || active.get().to_string()
            class=beam_class
            style=beam_style
        >
            <Show when=move || has_size.get()>
                <g
                    node_ref=track
                    fill="none"
                    stroke="currentColor"
                    stroke-width=width
                    stroke-dashoffset=start_offset
                >
                    {layers}
                </g>
            </Show>
        </svg>
    }
}
