use leptos::html::Video;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::web_sys::js_sys::futures::JsFuture;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

/// The colour of the phone's metal.
#[allow(dead_code, reason = "an app uses only some of the finishes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IphoneFinish {
    Natural,
    #[default]
    Black,
    White,
}

/// The colour of the clock, the glyphs and the home indicator. `Auto` follows
/// the theme; `Light` and `Dark` stay readable over a picture.
#[allow(dead_code, reason = "an app uses only some of the status bars")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IphoneStatusBar {
    #[default]
    Auto,
    Light,
    Dark,
}

impl IphoneStatusBar {
    fn class(self) -> &'static str {
        match self {
            Self::Auto => "text-foreground",
            Self::Light => "text-white",
            Self::Dark => "text-black",
        }
    }
}

struct Palette {
    highlight: &'static str,
    base: &'static str,
    shade: &'static str,
    edge: &'static str,
}

const NATURAL: Palette = Palette {
    highlight: "hsl(40 10% 86%)",
    base: "hsl(36 6% 67%)",
    shade: "hsl(32 5% 47%)",
    edge: "hsl(30 5% 35%)",
};

const BLACK: Palette = Palette {
    highlight: "hsl(220 4% 46%)",
    base: "hsl(220 4% 27%)",
    shade: "hsl(220 5% 16%)",
    edge: "hsl(220 6% 9%)",
};

const WHITE: Palette = Palette {
    highlight: "hsl(40 16% 98%)",
    base: "hsl(40 9% 89%)",
    shade: "hsl(36 5% 73%)",
    edge: "hsl(36 4% 60%)",
};

impl IphoneFinish {
    fn palette(self) -> &'static Palette {
        match self {
            Self::Natural => &NATURAL,
            Self::Black => &BLACK,
            Self::White => &WHITE,
        }
    }
}

/// A rounded rectangle of the phone.
struct Plate {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    radius: f64,
}

// Geometry in points of a 6.3 inch iPhone with a Dynamic Island: a 402 by
// 874 screen.
const DEVICE_WIDTH: f64 = 438.0;

const DEVICE_HEIGHT: f64 = 904.0;

const FRAME: Plate = Plate {
    x: 3.0,
    y: 0.0,
    width: 432.0,
    height: 904.0,
    radius: 72.0,
};

const GLASS: Plate = Plate {
    x: 10.0,
    y: 7.0,
    width: 418.0,
    height: 890.0,
    radius: 65.0,
};

const SCREEN: Plate = Plate {
    x: 18.0,
    y: 15.0,
    width: 402.0,
    height: 874.0,
    radius: 57.0,
};

const ISLAND_TOP: f64 = 11.0;

const ISLAND_WIDTH: f64 = 124.0;

const ISLAND_HEIGHT: f64 = 36.0;

const ISLAND_LENS: f64 = 11.0;

const SAFE_AREA_TOP: f64 = 58.0;

const SAFE_AREA_BOTTOM: f64 = 34.0;

const HOME_INDICATOR_BOTTOM: f64 = 8.0;

const HOME_INDICATOR_WIDTH: f64 = 138.0;

const HOME_INDICATOR_HEIGHT: f64 = 5.0;

const BUTTON_DEPTH: f64 = 4.0;

/// The room on each side of the island.
const STATUS_ZONE_WIDTH: f64 = (SCREEN.width - ISLAND_WIDTH) / 2.0;

/// The action and volume buttons: how far down each starts, and its height.
const LEFT_BUTTONS: [(f64, f64); 3] = [(172.0, 36.0), (250.0, 62.0), (326.0, 62.0)];

const LEFT_BUTTON_X: f64 = FRAME.x - BUTTON_DEPTH + 1.0;

const SIDE_BUTTON_TOP: f64 = 254.0;

const SIDE_BUTTON_HEIGHT: f64 = 100.0;

const SIDE_BUTTON_X: f64 = FRAME.x + FRAME.width - 1.0;

/// How far down each antenna line crosses the frame.
const ANTENNA_LINES: [f64; 2] = [96.0, 808.0];

/// The metal on each side of the glass, which the antenna lines cross.
const RIM_WIDTH: f64 = GLASS.x - FRAME.x;

const GLASS_FILL: &str = "hsl(240 8% 3%)";

const BATTERY_LEVEL: f64 = 0.8;

const BATTERY_LEVEL_WIDTH: f64 = 18.5 * BATTERY_LEVEL;

const ROOT_CLASS: &str = "@container relative w-full max-w-[438px]";

const STATUS_BAR_CLASS: &str = "pointer-events-none absolute inset-x-0 flex items-center justify-between transition-colors duration-200 select-none";

const HOME_INDICATOR_CLASS: &str = "pointer-events-none absolute left-1/2 -translate-x-1/2 rounded-full bg-current opacity-90 transition-colors duration-200";

const MEDIA_FADE_SECONDS: f64 = 0.24;

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// The next picture fades in over the last one, which goes once it is
/// covered.
const MEDIA_MOTION: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: Transition::tween(MEDIA_FADE_SECONDS, CubicBezier::new(0.23, 1.0, 0.32, 1.0)),
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: MEDIA_FADE_SECONDS,
};

/// What fills the screen: a picture, or a video.
#[derive(Clone, Debug, PartialEq)]
struct Media {
    src: String,
    is_video: bool,
}

/// The video when there is one, else the picture.
fn media_of(image_src: Option<String>, video_src: Option<String>) -> Option<Media> {
    if let Some(src) = video_src {
        return Some(Media {
            src,
            is_video: true,
        });
    }
    let src = image_src?;
    Some(Media {
        src,
        is_video: false,
    })
}

fn key_of_media(media: &Media) -> String {
    media.src.clone()
}

fn has_source(media: &Media) -> bool {
    !media.src.is_empty()
}

/// A text as a text only when it has one: Leptos writes an empty text as a
/// space on the server.
fn shown_text_of(text: String) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

/// `value` device pixels, scaled with the phone.
fn unit(value: f64) -> String {
    format!("calc(var(--iphone-unit) * {value})")
}

fn root_style_of(caller_style: Option<String>) -> String {
    let own = format!(
        "--iphone-unit:calc(100cqw / {DEVICE_WIDTH});aspect-ratio:{DEVICE_WIDTH} / {DEVICE_HEIGHT}"
    );
    let Some(caller) = caller_style else {
        return own;
    };
    format!("{own};{caller}")
}

/// The place, the size and the corners of a plate.
fn plate_style(plate: &Plate) -> String {
    let left = unit(plate.x);
    let top = unit(plate.y);
    let width = unit(plate.width);
    let height = unit(plate.height);
    let radius = unit(plate.radius);
    format!("left:{left};top:{top};width:{width};height:{height};border-radius:{radius}")
}

fn shadow_style() -> String {
    let plate = plate_style(&FRAME);
    let near_offset = unit(1.0);
    let near_blur = unit(2.0);
    let far_offset = unit(28.0);
    let far_blur = unit(56.0);
    let far_spread = unit(-20.0);
    let near = format!("0 {near_offset} {near_blur} rgb(0 0 0 / 0.12)");
    let far = format!("0 {far_offset} {far_blur} {far_spread} rgb(0 0 0 / 0.3)");
    format!("{plate};box-shadow:{near}, {far}")
}

fn screen_style() -> String {
    let plate = plate_style(&SCREEN);
    let radius = unit(SCREEN.radius);
    format!("{plate};clip-path:inset(0 round {radius})")
}

fn status_bar_style() -> String {
    let top = unit(ISLAND_TOP);
    let height = unit(ISLAND_HEIGHT);
    format!("top:{top};height:{height}")
}

fn island_style() -> String {
    let top = unit(ISLAND_TOP);
    let size = size_style(ISLAND_WIDTH, ISLAND_HEIGHT);
    format!("top:{top};{size}")
}

fn lens_style() -> String {
    let right = unit(ISLAND_HEIGHT / 2.0 - ISLAND_LENS / 2.0);
    let size = size_style(ISLAND_LENS, ISLAND_LENS);
    let ring = unit(1.5);
    format!("right:{right};{size};box-shadow:inset 0 0 0 {ring} hsl(230 12% 14%)")
}

fn home_indicator_style() -> String {
    let bottom = unit(HOME_INDICATOR_BOTTOM);
    let size = size_style(HOME_INDICATOR_WIDTH, HOME_INDICATOR_HEIGHT);
    format!("bottom:{bottom};{size}")
}

fn clock_zone_style() -> String {
    let width = unit(STATUS_ZONE_WIDTH);
    let padding = unit(8.0);
    format!("width:{width};padding-right:{padding}")
}

fn glyph_zone_style() -> String {
    let width = unit(STATUS_ZONE_WIDTH);
    let padding = unit(8.0);
    let gap = unit(5.0);
    format!("width:{width};padding-left:{padding};gap:{gap}")
}

/// Keeps the content clear of the status bar and the home indicator.
fn content_style_of(safe_area: bool) -> Option<String> {
    if !safe_area {
        return None;
    }
    let top = unit(SAFE_AREA_TOP);
    let bottom = unit(SAFE_AREA_BOTTOM);
    Some(format!("padding-top:{top};padding-bottom:{bottom}"))
}

fn size_style(width: f64, height: f64) -> String {
    let width = unit(width);
    let height = unit(height);
    format!("width:{width};height:{height}")
}

/// An iPhone drawn in CSS and SVG around a picture, a muted looping
/// video or live content. It scales with its width, up to 438 pixels. Its
/// other attributes reach the `<figure>` through `attr:`.
#[component]
pub fn Iphone(
    /// A picture that fills the screen. A new one fades in over it.
    #[prop(into, optional)]
    image_src: MaybeProp<String>,
    /// A video that fills the screen instead, muted and looping. Under
    /// reduced motion it stays paused, with its controls.
    #[prop(into, optional)]
    video_src: MaybeProp<String>,
    /// The text that stands for the picture or the video.
    #[prop(into, optional)]
    alt: Signal<String>,
    /// The colour of the phone's metal.
    #[prop(into, optional)]
    finish: Signal<IphoneFinish>,
    /// The colour of the clock, the glyphs and the home indicator.
    #[prop(into, optional)]
    status_bar: Signal<IphoneStatusBar>,
    /// The clock of the status bar.
    #[prop(into, default = "9:41".into())]
    time: Signal<String>,
    /// Keeps the content clear of the status bar and the home indicator.
    #[prop(into, default = Signal::stored(true))]
    safe_area: Signal<bool>,
    /// What screen readers say of the phone.
    #[prop(into, default = "Phone screen".into())]
    label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Your own inline style, written after the phone's.
    #[prop(into, optional)]
    style: MaybeProp<String>,
    /// Live content, over the picture when there is one. It scrolls inside
    /// the screen.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let media = Memo::new(move |_| media_of(image_src.get(), video_src.get()));
    let has_media = Memo::new(move |_| media.with(|media| media.as_ref().is_some_and(has_source)));
    let tone_class = Signal::derive(move || {
        let current = status_bar.get();
        current.class()
    });
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };
    let content = children.map(|children| {
        view! {
            <div
                class="absolute inset-0 flex [scrollbar-width:none] flex-col overflow-y-auto overscroll-contain [&::-webkit-scrollbar]:hidden"
                style=move || content_style_of(safe_area.get())
            >
                {children()}
            </div>
        }
    });

    view! {
        <figure
            aria-label=move || label.get()
            class=root_class
            style=move || root_style_of(style.get())
        >
            <div aria-hidden="true" class="absolute" style=shadow_style()></div>
            <Hardware finish=finish />
            <div
                class="bg-background text-foreground absolute overflow-hidden"
                style=screen_style()
            >
                <Show when=move || has_media.get()>
                    <ScreenMedia media=media alt=alt />
                </Show>
                {content}
                <StatusBar time=time tone_class=tone_class />
                <DynamicIsland />
                <HomeIndicator tone_class=tone_class />
            </div>
        </figure>
    }
}

/// The metal, the side buttons, the antenna lines and the glass, as one
/// drawing.
#[component]
fn Hardware(finish: Signal<IphoneFinish>) -> impl IntoView {
    let id = use_id();
    let rim_id = format!("iphone-{id}-rim");
    let left_button_id = format!("iphone-{id}-left-button");
    let right_button_id = format!("iphone-{id}-right-button");
    let rim_fill = format!("url(#{rim_id})");
    let left_button_fill = format!("url(#{left_button_id})");
    let right_button_fill = format!("url(#{right_button_id})");
    let palette = move || {
        let current = finish.get();
        current.palette()
    };
    let highlight = move || palette().highlight;
    let base = move || palette().base;
    let shade = move || palette().shade;
    let edge = move || palette().edge;
    let left_buttons = LEFT_BUTTONS.map(|(top, height)| {
        let fill = left_button_fill.clone();
        view! { <SideButton x=LEFT_BUTTON_X top=top height=height fill=fill finish=finish /> }
    });
    let antenna_lines = ANTENNA_LINES.map(|top| {
        view! {
            <g fill=shade fill-opacity="0.55">
                <rect x=FRAME.x y=top width=RIM_WIDTH height="2.5" />
                <rect x=GLASS.x + GLASS.width y=top width=RIM_WIDTH height="2.5" />
            </g>
        }
    });

    view! {
        <svg
            aria-hidden="true"
            viewBox=format!("0 0 {DEVICE_WIDTH} {DEVICE_HEIGHT}")
            fill="none"
            class="absolute inset-0 size-full"
        >
            <defs>
                <linearGradient id=rim_id x1="0" y1="0" x2="1" y2="1">
                    <stop offset="0" stop-color=highlight />
                    <stop offset="0.14" stop-color=base />
                    <stop offset="0.4" stop-color=shade />
                    <stop offset="0.55" stop-color=base />
                    <stop offset="0.78" stop-color=highlight />
                    <stop offset="1" stop-color=shade />
                </linearGradient>
                <linearGradient id=left_button_id x1="0" y1="0" x2="1" y2="0">
                    <stop offset="0" stop-color=shade />
                    <stop offset="0.45" stop-color=highlight />
                    <stop offset="1" stop-color=base />
                </linearGradient>
                <linearGradient id=right_button_id x1="1" y1="0" x2="0" y2="0">
                    <stop offset="0" stop-color=shade />
                    <stop offset="0.45" stop-color=highlight />
                    <stop offset="1" stop-color=base />
                </linearGradient>
            </defs>
            {left_buttons.collect_view()}
            <SideButton
                x=SIDE_BUTTON_X
                top=SIDE_BUTTON_TOP
                height=SIDE_BUTTON_HEIGHT
                fill=right_button_fill
                finish=finish
            />
            <rect
                x=FRAME.x
                y=FRAME.y
                width=FRAME.width
                height=FRAME.height
                rx=FRAME.radius
                fill=rim_fill
            />
            <rect
                x=FRAME.x + 0.25
                y=FRAME.y + 0.25
                width=FRAME.width - 0.5
                height=FRAME.height - 0.5
                rx=FRAME.radius - 0.25
                stroke=edge
                stroke-opacity="0.7"
                stroke-width="0.5"
            />
            <rect
                x=FRAME.x + 2.0
                y=FRAME.y + 2.0
                width=FRAME.width - 4.0
                height=FRAME.height - 4.0
                rx=FRAME.radius - 2.0
                stroke=highlight
                stroke-opacity="0.55"
                stroke-width="0.75"
            />
            {antenna_lines.collect_view()}
            <rect
                x=GLASS.x
                y=GLASS.y
                width=GLASS.width
                height=GLASS.height
                rx=GLASS.radius
                fill=GLASS_FILL
                stroke="black"
                stroke-opacity="0.6"
                stroke-width="0.75"
            />
            <rect
                x=GLASS.x + 1.0
                y=GLASS.y + 1.0
                width=GLASS.width - 2.0
                height=GLASS.height - 2.0
                rx=GLASS.radius - 1.0
                stroke="white"
                stroke-opacity="0.07"
                stroke-width="0.75"
            />
        </svg>
    }
}

/// One button on the side of the frame.
#[component]
fn SideButton(
    x: f64,
    top: f64,
    height: f64,
    fill: String,
    finish: Signal<IphoneFinish>,
) -> impl IntoView {
    let edge = move || {
        let current = finish.get();
        current.palette().edge
    };

    view! {
        <rect
            x=x
            y=top
            width=BUTTON_DEPTH
            height=height
            rx="1.75"
            fill=fill
            stroke=edge
            stroke-opacity="0.45"
            stroke-width="0.5"
        />
    }
}

#[component]
fn CellularGlyph() -> impl IntoView {
    view! {
        <svg
            aria-hidden="true"
            viewBox="0 0 17 11"
            fill="currentColor"
            style=size_style(17.0, 11.0)
        >
            <rect x="0" y="7" width="3" height="4" rx="0.9" />
            <rect x="4.6" y="4.7" width="3" height="6.3" rx="0.9" />
            <rect x="9.2" y="2.4" width="3" height="8.6" rx="0.9" />
            <rect x="13.8" y="0" width="3" height="11" rx="0.9" />
        </svg>
    }
}

#[component]
fn WifiGlyph() -> impl IntoView {
    view! {
        <svg
            aria-hidden="true"
            viewBox="0 0 15.5 11"
            fill="currentColor"
            stroke="currentColor"
            stroke-width="0.5"
            stroke-linejoin="round"
            style=size_style(15.5, 11.0)
        >
            <path d="M0.962 3.612A9.6 9.6 0 0 1 14.538 3.612L12.629 5.521A6.9 6.9 0 0 0 2.871 5.521Z" />
            <path d="M3.79 6.44A5.6 5.6 0 0 1 11.71 6.44L10.013 8.137A3.2 3.2 0 0 0 5.487 8.137Z" />
            <path d="M7.75 10.4L6.406 9.056A1.9 1.9 0 0 1 9.094 9.056Z" />
        </svg>
    }
}

#[component]
fn BatteryGlyph() -> impl IntoView {
    view! {
        <svg aria-hidden="true" viewBox="0 0 25 12" fill="none" style=size_style(25.0, 12.0)>
            <rect
                x="0.5"
                y="0.5"
                width="21.5"
                height="11"
                rx="3.4"
                stroke="currentColor"
                stroke-opacity="0.38"
            />
            <rect x="2" y="2" width=BATTERY_LEVEL_WIDTH height="8" rx="2" fill="currentColor" />
            <path d="M23.2 4.1V7.9C24 7.6 24.5 6.85 24.5 6S24 4.4 23.2 4.1Z" fill="currentColor" fill-opacity="0.4" />
        </svg>
    }
}

#[component]
fn StatusBar(time: Signal<String>, tone_class: Signal<&'static str>) -> impl IntoView {
    let font_size = unit(17.0);

    view! {
        <div
            aria-hidden="true"
            class=move || cn(&[STATUS_BAR_CLASS, tone_class.get()])
            style=status_bar_style()
        >
            <span class="flex justify-center" style=clock_zone_style()>
                <span
                    class="leading-none font-semibold tabular-nums"
                    style=format!("font-size:{font_size}")
                >
                    {move || shown_text_of(time.get())}
                </span>
            </span>
            <span class="flex items-center justify-center" style=glyph_zone_style()>
                <CellularGlyph />
                <WifiGlyph />
                <BatteryGlyph />
            </span>
        </div>
    }
}

#[component]
fn DynamicIsland() -> impl IntoView {
    view! {
        <div
            aria-hidden="true"
            class="pointer-events-none absolute left-1/2 flex -translate-x-1/2 items-center rounded-full bg-black"
            style=island_style()
        >
            <span
                class="absolute top-1/2 -translate-y-1/2 rounded-full bg-[hsl(230_18%_8%)]"
                style=lens_style()
            ></span>
        </div>
    }
}

#[component]
fn HomeIndicator(tone_class: Signal<&'static str>) -> impl IntoView {
    view! {
        <div
            aria-hidden="true"
            class=move || cn(&[HOME_INDICATOR_CLASS, tone_class.get()])
            style=home_indicator_style()
        ></div>
    }
}

/// The picture or the video of the screen, and the one it replaces while
/// it fades in.
#[component]
fn ScreenMedia(media: Memo<Option<Media>>, alt: Signal<String>) -> impl IntoView {
    let items = Signal::derive(move || {
        let current = media.get();
        Vec::from_iter(current)
    });
    let list = use_presence_list(items, key_of_media, PresenceMode::Sync);

    view! {
        <For each=move || list.rows() key=|row| row.key.clone() let:row>
            <MediaLayer presence=row.presence media=row.item alt=alt />
        </For>
    }
}

#[component]
fn MediaLayer(presence: PresenceRow, media: Media, alt: Signal<String>) -> impl IntoView {
    let presence = use_row_presence(presence, Signal::stored(MEDIA_MOTION));

    view! {
        <div class="absolute inset-0" style=move || presence.style() node_ref=presence.node()>
            {media_view(media, alt)}
        </div>
    }
}

fn media_view(media: Media, alt: Signal<String>) -> AnyView {
    let src = media.src;
    if media.is_video {
        return view! { <ScreenVideo src=src alt=alt /> }.into_any();
    }
    view! {
        <img src=src alt=move || alt.get() draggable="false" class="size-full object-cover" />
    }
    .into_any()
}

/// A muted looping video that plays by itself, or stays paused with its
/// controls under reduced motion.
#[component]
fn ScreenVideo(src: String, alt: Signal<String>) -> impl IntoView {
    let video = NodeRef::<Video>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let spoken = move || shown_text_of(alt.get());
    let hidden_mark = move || {
        let is_decorative = alt.with(String::is_empty);
        let shows_controls = should_reduce_motion.get();
        let is_hidden = is_decorative && !shows_controls;
        is_hidden.then_some("true")
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = video.get() else {
            return;
        };
        if should_reduce_motion.get() {
            let _ = element.pause();
            return;
        }
        // A browser plays by itself only a video whose property is muted,
        // which the attribute does not set after the page has loaded.
        element.set_muted(true);
        let Ok(playback) = element.play() else {
            return;
        };
        // A browser may refuse to play: the video then stays on its first
        // frame.
        spawn_local(async move {
            let _ = JsFuture::from(playback).await;
        });
    });

    view! {
        <video
            node_ref=video
            src=src
            muted=true
            loop=true
            playsinline=true
            preload="metadata"
            controls=move || should_reduce_motion.get()
            aria-label=spoken
            aria-hidden=hidden_mark
            class="size-full object-cover"
        ></video>
    }
}
