use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, use_keyframe_loop};

use super::session::LoadStatus;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlateTone {
    Ok,
    Error,
    Running,
}

const PLATE_TOPS: [i32; 3] = [14, 50, 86];

const MIDDLE_PLATE: usize = 1;

const FIRST_LIGHT_X: i32 = 46;

const LIGHT_XS: [i32; 3] = [FIRST_LIGHT_X, 56, 66];

const OTHER_LIGHT_XS: [i32; 2] = [56, 66];

const VENT_XS: [i32; 3] = [140, 146, 152];

const FILL_MOTION: &str = "transition-[fill] duration-300";

/// A running light before its first blink, as its `initial`.
const LIGHT_FIRST_STYLE: &str = "opacity:0.25";

const BLINK_SECONDS: f64 = 0.9;

const BLINK_STAGGER_SECONDS: f64 = 0.15;

const fn first_light_fill_of(tone: PlateTone) -> &'static str {
    match tone {
        PlateTone::Ok => "fill-success",
        PlateTone::Error => "fill-destructive",
        PlateTone::Running => "fill-info",
    }
}

const fn plate_tint_of(tone: PlateTone) -> &'static str {
    match tone {
        PlateTone::Ok => "fill-transparent",
        PlateTone::Error => "fill-destructive/[0.07]",
        PlateTone::Running => "fill-info/[0.06]",
    }
}

fn blink_of(index: usize) -> KeyframeLoop {
    let values = [LoopValue::Opacity(vec![0.25, 1.0, 0.25])];
    let position = index as f64;
    let delay = position * BLINK_STAGGER_SECONDS;
    let timing = LoopTiming {
        duration: BLINK_SECONDS,
        ease: EASE_IN_OUT,
        delay,
    };
    KeyframeLoop::new(&values, timing)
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

/// A light that blinks while a retry is really on its way.
#[component]
fn RunningLight(x: i32, y: i32, index: usize) -> impl IntoView {
    let looped = use_keyframe_loop(Signal::stored(blink_of(index)));
    view! {
        <circle
            cx=x
            cy=y
            r="3"
            class="fill-info"
            style=LIGHT_FIRST_STYLE
            node_ref=looped
        ></circle>
    }
}

fn running_lights_of(y: i32) -> AnyView {
    let lights = LIGHT_XS
        .iter()
        .enumerate()
        .map(|(index, x)| view! { <RunningLight x=*x y=y index=index /> });
    lights.collect_view().into_any()
}

fn still_lights_of(y: i32, tone: Signal<PlateTone>) -> AnyView {
    let first_class = move || {
        let fill = first_light_fill_of(tone.get());
        cn(&[FILL_MOTION, fill])
    };
    let others = OTHER_LIGHT_XS
        .iter()
        .map(|x| view! { <circle cx=*x cy=y r="3" class="fill-foreground/15"></circle> })
        .collect_view();
    view! {
        <circle cx=FIRST_LIGHT_X cy=y r="3" class=first_class></circle>
        {others}
    }
    .into_any()
}

fn vent_of(x: i32, top: i32, bottom: i32) -> impl IntoView {
    view! {
        <line
            x1=x
            x2=x
            y1=top
            y2=bottom
            stroke-width="1.5"
            stroke-linecap="round"
            class="stroke-foreground/15"
        ></line>
    }
}

#[component]
fn Plate(top: i32, tone: Signal<PlateTone>) -> impl IntoView {
    let light_y = top + 14;
    let vent_top = top + 9;
    let vent_bottom = top + 19;
    let bar_y = light_y - 2;
    let is_running = Memo::new(move |_| tone.get() == PlateTone::Running);
    let tint_class = move || {
        let tint = plate_tint_of(tone.get());
        cn(&[FILL_MOTION, tint])
    };
    let lights = move || {
        if is_running.get() {
            return running_lights_of(light_y);
        }
        still_lights_of(light_y, tone)
    };
    let vents = VENT_XS
        .iter()
        .map(|x| vent_of(*x, vent_top, vent_bottom))
        .collect_view();
    view! {
        <g>
            <rect
                x="30"
                y=top
                width="140"
                height="28"
                rx="7"
                stroke-width="1"
                vector-effect="non-scaling-stroke"
                class="fill-card stroke-border"
            ></rect>
            <rect x="30" y=top width="140" height="28" rx="7" class=tint_class></rect>
            {lights}
            <rect x="82" y=bar_y width="40" height="4" rx="2" class="fill-foreground/10"></rect>
            {vents}
        </g>
    }
}

/// Three servers, the middle one failing: its lights run while a retry is on its way and turn
/// green once the page is back.
#[component]
pub fn ServerStack(#[prop(into)] status: Signal<LoadStatus>) -> impl IntoView {
    let plates = PLATE_TOPS
        .iter()
        .enumerate()
        .map(|(index, top)| {
            let tone = Signal::derive(move || tone_of(index, status.get()));
            view! { <Plate top=*top tone=tone /> }
        })
        .collect_view();
    view! {
        <svg viewBox="0 0 200 128" aria-hidden="true" class="w-full max-w-[12rem] overflow-visible">
            <ellipse cx="100" cy="122" rx="76" ry="4" class="fill-foreground/[0.05]"></ellipse>
            {plates}
        </svg>
    }
}
