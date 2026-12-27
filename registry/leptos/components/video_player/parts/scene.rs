use std::time::Duration;

use crate::components::lib::speech_envelope::speech_level_at;
use crate::components::ui::audio_player::TICK_MS;
use leptos::html::Video;
use leptos::prelude::*;
use leptos::web_sys::HtmlVideoElement;
use ndekoui_leptos::cn;

const FRAME: &str = "block size-full";

const FOOTAGE: &str = "object-cover";

const PART: &str = "transition-transform duration-100 ease-linear motion-reduce:transition-none";

const VOICE_SEED: f64 = 3.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SceneKind {
    #[default]
    Coast,
    City,
    Balloon,
    Lesson,
    Harbour,
    Person,
}

impl SceneKind {
    fn footage(self) -> &'static str {
        match self {
            Self::Coast => "/videos/coast.mp4",
            Self::City => "/videos/city.mp4",
            Self::Balloon => "/videos/balloon.mp4",
            Self::Lesson => "/videos/lesson.mp4",
            Self::Harbour => "/videos/harbour.mp4",
            Self::Person => "/videos/person.mp4",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Layer {
    d: &'static str,
    fill: &'static str,
    x: f64,
    y: f64,
}

impl Layer {
    const fn still(d: &'static str, fill: &'static str) -> Self {
        Self::moved(d, fill, 0.0, 0.0)
    }

    const fn moved(d: &'static str, fill: &'static str, x: f64, y: f64) -> Self {
        Self { d, fill, x, y }
    }

    fn style(self) -> String {
        let Self { fill, x, y, .. } = self;
        format!("fill:{fill};transform:translate({x:.2}px,{y:.2}px)")
    }
}

const FULL: &str = "M0 0H320V180H0Z";

const DISC: &str = "M-20 0a20 20 0 1 0 40 0a20 20 0 1 0 -40 0Z";

fn swing(seconds: f64, period: f64, reach: f64) -> f64 {
    let turn = seconds / period * std::f64::consts::TAU;
    turn.sin() * reach
}

fn coast_layers(seconds: f64) -> Vec<Layer> {
    let sun_x = 160.0 + swing(seconds, 90.0, 90.0);
    let sun_y = 62.0 + swing(seconds, 60.0, 22.0);
    let boat_x = 150.0 + swing(seconds, 48.0, 100.0);
    let boat_y = 118.0 + swing(seconds, 3.2, 2.0);
    let swell = swing(seconds, 5.0, 14.0);
    vec![
        Layer::still(FULL, "color-mix(in oklab,var(--series-1) 35%,white)"),
        Layer::moved(DISC, "var(--series-4)", sun_x, sun_y),
        Layer::still(
            "M0 108L46 78 88 100 132 70 186 104 244 82 320 108Z",
            "color-mix(in oklab,var(--series-1) 60%,white)",
        ),
        Layer::still("M0 106H320V180H0Z", "var(--series-1)"),
        Layer::moved("M-2 -34V-6H-20ZM2 -28L18 -6H2Z", "white", boat_x, boat_y),
        Layer::moved(
            "M-26 -2H24L16 8H-18Z",
            "color-mix(in oklab,var(--series-5) 80%,black)",
            boat_x,
            boat_y,
        ),
        Layer::moved(
            "M-40 132Q-20 124 0 132T40 132T80 132T120 132T160 132T200 132T240 132T280 132T320 132T360 132V180H-40Z",
            "color-mix(in oklab,var(--series-1) 85%,black)",
            swell,
            0.0,
        ),
        Layer::moved(
            "M-40 152Q-20 145 0 152T40 152T80 152T120 152T160 152T200 152T240 152T280 152T320 152T360 152V180H-40Z",
            "color-mix(in oklab,var(--series-1) 65%,black)",
            -swell,
            0.0,
        ),
    ]
}

fn city_layers(seconds: f64) -> Vec<Layer> {
    let far = swing(seconds, 80.0, 20.0);
    let near = swing(seconds, 80.0, 44.0);
    let tram = 160.0 + swing(seconds, 26.0, 190.0);
    vec![
        Layer::still(FULL, "color-mix(in oklab,var(--series-3) 45%,black)"),
        Layer::moved(
            DISC,
            "color-mix(in oklab,var(--series-4) 45%,white)",
            236.0,
            44.0,
        ),
        Layer::moved(
            "M-60 180V86H-24V66H4V96H38V56H70V104H104V72H136V92H170V60H200V100H236V78H270V94H300V64H336V90H380V180Z",
            "color-mix(in oklab,var(--series-3) 70%,black)",
            far,
            0.0,
        ),
        Layer::moved(
            "M-60 180V120H-30V98H10V132H52V108H92V138H130V104H168V126H210V96H246V134H290V112H330V128H380V180Z",
            "color-mix(in oklab,var(--series-3) 28%,black)",
            near,
            0.0,
        ),
        Layer::moved(
            "M-20 106H-14V114H-20ZM20 140H26V146H20ZM64 116H70V124H64ZM78 116H84V124H78ZM142 112H148V120H142ZM222 104H228V112H222ZM222 120H228V128H222ZM304 120H310V128H304Z",
            "var(--series-4)",
            near,
            0.0,
        ),
        Layer::still(
            "M0 158H320V180H0Z",
            "color-mix(in oklab,var(--series-3) 14%,black)",
        ),
        Layer::moved("M-34 -16H34V6H-34Z", "var(--series-5)", tram, 156.0),
        Layer::moved(
            "M-28 -11H-14V-2H-28ZM-9 -11H5V-2H-9ZM10 -11H24V-2H10Z",
            "color-mix(in oklab,var(--series-4) 40%,white)",
            tram,
            156.0,
        ),
    ]
}

fn balloon_layers(seconds: f64) -> Vec<Layer> {
    let balloon_x = 160.0 + swing(seconds, 70.0, 84.0);
    let balloon_y = 66.0 + swing(seconds, 14.0, 14.0);
    let cloud = swing(seconds, 100.0, 60.0);
    let ridge = swing(seconds, 120.0, 18.0);
    vec![
        Layer::still(FULL, "color-mix(in oklab,var(--series-2) 25%,white)"),
        Layer::moved(
            "M40 44H104A10 10 0 0 0 96 28A16 16 0 0 0 66 24A12 12 0 0 0 46 32A7 7 0 0 0 40 44ZM214 66H270A8 8 0 0 0 262 54A13 13 0 0 0 238 50A10 10 0 0 0 214 66Z",
            "white",
            cloud,
            0.0,
        ),
        Layer::moved(
            "M-40 180V126Q30 92 100 122T230 116T360 120V180Z",
            "color-mix(in oklab,var(--series-2) 60%,white)",
            ridge,
            0.0,
        ),
        Layer::moved(
            "M0 -34A26 26 0 0 1 26 -8Q24 10 8 24H-8Q-24 10 -26 -8A26 26 0 0 1 0 -34Z",
            "var(--series-5)",
            balloon_x,
            balloon_y,
        ),
        Layer::moved(
            "M0 -34Q12 -10 4 24H-4Q-12 -10 0 -34ZM-6 30H6V38H-6Z",
            "color-mix(in oklab,var(--series-4) 80%,white)",
            balloon_x,
            balloon_y,
        ),
        Layer::still("M0 180V152Q70 122 150 148T320 142V180Z", "var(--series-2)"),
    ]
}

fn lesson_layers(seconds: f64) -> Vec<Layer> {
    let first = 14.0 + swing(seconds, 11.0, 14.0);
    let second = 18.0 + swing(seconds, 8.0, 18.0);
    let third = 12.0 + swing(seconds, 14.0, 12.0);
    let pointer_x = 196.0 + swing(seconds, 9.0, 54.0);
    let pointer_y = 84.0 + swing(seconds, 6.0, 26.0);
    vec![
        Layer::still(FULL, "color-mix(in oklab,var(--series-1) 18%,white)"),
        Layer::still("M36 24H284V156H36Z", "white"),
        Layer::still(
            "M52 40H128V47H52ZM52 58H112V62H52ZM52 70H120V74H52ZM52 82H104V86H52Z",
            "color-mix(in oklab,var(--series-1) 45%,white)",
        ),
        Layer::moved("M152 70H176V200H152Z", "var(--series-1)", 0.0, first),
        Layer::moved("M190 60H214V200H190Z", "var(--series-2)", 0.0, second),
        Layer::moved("M228 78H252V200H228Z", "var(--series-4)", 0.0, third),
        Layer::still("M36 142H284V156H36Z", "white"),
        Layer::still(
            "M0 156H320V180H0Z",
            "color-mix(in oklab,var(--series-1) 40%,white)",
        ),
        Layer::still(
            "M144 140H262V142H144Z",
            "color-mix(in oklab,var(--series-1) 50%,black)",
        ),
        Layer::moved(
            "M0 0L0 20 5 15 9 23 12 21 8 14 15 13Z",
            "color-mix(in oklab,var(--series-1) 30%,black)",
            pointer_x,
            pointer_y,
        ),
    ]
}

fn person_layers(seconds: f64) -> Vec<Layer> {
    let sway_x = swing(seconds, 5.0, 3.0);
    let sway_y = swing(seconds, 3.4, 1.6);
    let voice = speech_level_at(seconds * 1000.0, VOICE_SEED);
    let jaw = sway_y + voice * 5.0;
    vec![
        Layer::still(FULL, "color-mix(in oklab,var(--series-2) 45%,white)"),
        Layer::still(
            "M24 0H104V92H24Z",
            "color-mix(in oklab,var(--series-2) 18%,white)",
        ),
        Layer::still(
            "M262 180V120H300V180ZM281 120Q250 104 256 74Q280 84 281 120Q284 82 310 78Q312 108 281 120Z",
            "color-mix(in oklab,var(--series-2) 70%,black)",
        ),
        Layer::moved(
            "M92 190Q94 138 142 130H178Q226 138 228 190Z",
            "var(--series-5)",
            sway_x * 0.5,
            0.0,
        ),
        Layer::moved(
            "M148 108H172V136Q160 146 148 136Z",
            "oklch(0.62 0.07 55)",
            sway_x * 0.7,
            0.0,
        ),
        Layer::moved(
            "M130 72A30 32 0 0 1 190 72V88A30 32 0 0 1 130 88Z",
            "oklch(0.7 0.08 58)",
            sway_x,
            sway_y,
        ),
        Layer::moved(
            "M126 82Q120 36 160 34T194 82Q190 60 170 56Q146 64 134 58Q128 66 126 82Z",
            "oklch(0.3 0.04 50)",
            sway_x,
            sway_y,
        ),
        Layer::moved(
            "M150 98H170Q168 108 160 108T150 98Z",
            "oklch(0.4 0.1 25)",
            sway_x,
            jaw,
        ),
        Layer::moved("M148 92H172V99H148Z", "oklch(0.7 0.08 58)", sway_x, sway_y),
        Layer::moved(
            "M145 78a3 3 0 1 0 6 0a3 3 0 1 0 -6 0ZM169 78a3 3 0 1 0 6 0a3 3 0 1 0 -6 0Z",
            "oklch(0.25 0.03 50)",
            sway_x,
            sway_y,
        ),
    ]
}

fn layers_of(kind: SceneKind, time: f64) -> Vec<Layer> {
    let seconds = time / 1000.0;
    match kind {
        SceneKind::Coast => coast_layers(seconds),
        SceneKind::City | SceneKind::Harbour => city_layers(seconds),
        SceneKind::Balloon => balloon_layers(seconds),
        SceneKind::Lesson => lesson_layers(seconds),
        SceneKind::Person => person_layers(seconds),
    }
}

const FURTHEST_DRIFT: f64 = 0.4;

const FASTEST: f64 = 4.0;

const REST_AFTER: Duration = Duration::from_millis(400);

// The clips are shorter than the films they stand for, so they start over.
fn footage_time_of(time: f64, length: f64) -> f64 {
    let seconds = time / 1000.0;
    seconds % length
}

fn drift_between(first: f64, second: f64, length: f64) -> f64 {
    let gap = (first - second).abs();
    gap.min(length - gap)
}

fn speed_between(earlier: Option<f64>, time: f64) -> Option<f64> {
    let step = time - earlier?;
    let speed = step / TICK_MS as f64;
    let is_moving = speed > 0.0;
    let is_steady = speed <= FASTEST;
    let is_playing = is_moving && is_steady;
    is_playing.then_some(speed)
}

fn follow(video: &HtmlVideoElement, time: f64, speed: Option<f64>) {
    let length = video.duration();
    if !length.is_finite() {
        return;
    }
    let target = footage_time_of(time, length);
    let drift = drift_between(video.current_time(), target, length);
    let Some(speed) = speed else {
        let _ = video.pause();
        video.set_current_time(target);
        return;
    };
    if drift > FURTHEST_DRIFT {
        video.set_current_time(target);
    }
    video.set_playback_rate(speed);
    if video.paused() {
        let _ = video.play();
    }
}

#[component]
pub fn Scene(
    #[prop(into)] kind: Signal<SceneKind>,
    #[prop(into)] time: Signal<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let video_ref = NodeRef::<Video>::new();
    let has_failed = RwSignal::new(false);
    let rest_timer = StoredValue::new(None::<TimeoutHandle>);
    let stop_timer = move || {
        let timer = rest_timer.try_update_value(Option::take).flatten();
        if let Some(timer) = timer {
            timer.clear();
        }
    };
    let rest = move || {
        if let Some(video) = video_ref.try_get_untracked().flatten() {
            let _ = video.pause();
        }
    };
    let place = move || {
        if let Some(video) = video_ref.get_untracked() {
            follow(&video, time.get_untracked(), None);
        }
    };
    Effect::new(move |earlier: Option<f64>| {
        let time = time.get();
        let Some(video) = video_ref.get() else {
            return time;
        };
        let speed = speed_between(earlier, time);
        follow(&video, time, speed);
        stop_timer();
        if speed.is_some() {
            let timer = set_timeout_with_handle(rest, REST_AFTER).ok();
            rest_timer.set_value(timer);
        }
        time
    });
    on_cleanup(stop_timer);

    let classes = move |own: &str| {
        let extra = class.get().unwrap_or_default();
        cn(&[FRAME, own, &extra])
    };
    let layer = |layer: Layer| view! { <path class=PART d=layer.d style=layer.style()></path> };
    let layers = move || {
        let layers = layers_of(kind.get(), time.get());
        layers.into_iter().map(layer).collect_view()
    };
    let drawing = move || {
        view! {
            <svg
                class=move || classes("")
                viewBox="0 0 320 180"
                preserveAspectRatio="xMidYMid slice"
                aria-hidden="true"
            >
                {layers}
            </svg>
        }
    };
    view! {
        <Show when=move || !has_failed.get() fallback=drawing>
            <video
                node_ref=video_ref
                data-scene=""
                src=move || kind.get().footage()
                prop:muted=true
                loop=true
                playsinline=true
                preload="auto"
                aria-hidden="true"
                class=move || classes(FOOTAGE)
                on:loadedmetadata=move |_| place()
                on:error=move |_| has_failed.set(true)
            ></video>
        </Show>
    }
}
