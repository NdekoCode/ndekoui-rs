use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

/// The colour of the phone's metal.
#[allow(dead_code, reason = "an app uses only some of the finishes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AndroidFinish {
    Natural,
    #[default]
    Black,
    White,
}

/// The colour of the clock, the glyphs and the gesture bar. `Auto` follows
/// the theme; `Light` and `Dark` stay readable over a picture.
#[allow(dead_code, reason = "an app uses only some of the status bars")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AndroidStatusBar {
    #[default]
    Auto,
    Light,
    Dark,
}

impl AndroidStatusBar {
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
    highlight: "hsl(210 8% 88%)",
    base: "hsl(210 5% 74%)",
    shade: "hsl(210 4% 58%)",
    edge: "hsl(210 4% 44%)",
};

const BLACK: Palette = Palette {
    highlight: "hsl(220 5% 34%)",
    base: "hsl(220 5% 21%)",
    shade: "hsl(220 6% 13%)",
    edge: "hsl(220 8% 7%)",
};

const WHITE: Palette = Palette {
    highlight: "hsl(45 30% 98%)",
    base: "hsl(42 18% 90%)",
    shade: "hsl(40 9% 77%)",
    edge: "hsl(40 6% 63%)",
};

impl AndroidFinish {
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

// Geometry in density-independent pixels of a 6.3 inch phone with a 412 by
// 915 screen and even bezels.
const DEVICE_WIDTH: f64 = 450.0;

const DEVICE_HEIGHT: f64 = 947.0;

const FRAME: Plate = Plate {
    x: 3.0,
    y: 0.0,
    width: 444.0,
    height: 947.0,
    radius: 62.0,
};

const GLASS: Plate = Plate {
    x: 9.0,
    y: 6.0,
    width: 432.0,
    height: 935.0,
    radius: 56.0,
};

const SCREEN: Plate = Plate {
    x: 19.0,
    y: 16.0,
    width: 412.0,
    height: 915.0,
    radius: 46.0,
};

const CAMERA_CENTER_Y: f64 = 22.0;

const CAMERA_DIAMETER: f64 = 22.0;

const CAMERA_LENS: f64 = 10.0;

const STATUS_BAR_HEIGHT: f64 = 44.0;

const STATUS_BAR_INSET: f64 = 26.0;

const SAFE_AREA_TOP: f64 = 44.0;

const SAFE_AREA_BOTTOM: f64 = 24.0;

const GESTURE_BAR_BOTTOM: f64 = 9.0;

const GESTURE_BAR_WIDTH: f64 = 108.0;

const GESTURE_BAR_HEIGHT: f64 = 4.5;

const BUTTON_DEPTH: f64 = 3.5;

/// The power and volume buttons: how far down each starts, and its height.
const SIDE_BUTTONS: [(f64, f64); 2] = [(206.0, 58.0), (296.0, 112.0)];

const GLASS_FILL: &str = "hsl(240 8% 3%)";

const BATTERY_LEVEL: f64 = 0.8;

const BATTERY_WIDTH: f64 = 23.0;

/// Where the script takes the mark of the video, and whether it holds.
const MARK_SLOT: &str = "__MARK__";

const PAUSED_SLOT: &str = "__PAUSED__";

/// Plays the video, or pauses it under reduced motion. The script runs in
/// the page, since Dioxus desktop and mobile run Rust outside the webview.
/// A browser plays by itself only a video whose property is muted, and it
/// may still refuse: the video then stays on its first frame.
const PLAY: &str = r#"
requestAnimationFrame(() => {
  const video = document.querySelector(`[data-ndekoui-android-video="__MARK__"]`);
  if (!video) {
    return;
  }
  const isPaused = __PAUSED__;
  if (isPaused) {
    video.pause();
    return;
  }
  video.muted = true;
  video.play().catch(() => undefined);
});
"#;

/// The number of the next video.
static NEXT_VIDEO: AtomicU64 = AtomicU64::new(0);

const ROOT_CLASS: &str = "@container relative w-full max-w-[450px]";

const STATUS_BAR_CLASS: &str = "pointer-events-none absolute inset-x-0 top-0 flex items-center justify-between transition-colors duration-200 select-none";

const GESTURE_BAR_CLASS: &str = "pointer-events-none absolute left-1/2 -translate-x-1/2 rounded-full bg-current opacity-80 transition-colors duration-200";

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

/// `value` device pixels, scaled with the phone.
fn unit(value: f64) -> String {
    format!("calc(var(--android-unit) * {value})")
}

fn root_style_of(caller_style: Option<String>) -> String {
    let own = format!(
        "--android-unit:calc(100cqw / {DEVICE_WIDTH});aspect-ratio:{DEVICE_WIDTH} / {DEVICE_HEIGHT}"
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
    let height = unit(STATUS_BAR_HEIGHT);
    let inset = unit(STATUS_BAR_INSET);
    format!("height:{height};padding-left:{inset};padding-right:{inset}")
}

fn camera_style() -> String {
    let top = unit(CAMERA_CENTER_Y - CAMERA_DIAMETER / 2.0);
    let diameter = unit(CAMERA_DIAMETER);
    let ring = unit(1.0);
    format!("top:{top};width:{diameter};height:{diameter};box-shadow:0 0 0 {ring} hsl(230 6% 12%)")
}

fn lens_style() -> String {
    let diameter = unit(CAMERA_LENS);
    let ring = unit(1.5);
    format!("width:{diameter};height:{diameter};box-shadow:inset 0 0 0 {ring} hsl(230 12% 15%)")
}

fn gesture_bar_style() -> String {
    let bottom = unit(GESTURE_BAR_BOTTOM);
    let size = size_style(GESTURE_BAR_WIDTH, GESTURE_BAR_HEIGHT);
    format!("bottom:{bottom};{size}")
}

/// Keeps the content clear of the status and gesture bars.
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

fn battery_level_path_of(level: f64) -> String {
    let right = BATTERY_WIDTH * level;
    format!("M3.5 0H{right}V12H3.5A3.5 3.5 0 0 1 0 8.5V3.5A3.5 3.5 0 0 1 3.5 0Z")
}

fn next_video_number() -> u64 {
    NEXT_VIDEO.fetch_add(1, Ordering::Relaxed)
}

fn play_or_pause(number: u64, is_paused: bool) {
    let mark = number.to_string();
    let paused = is_paused.to_string();
    let source = PLAY.replace(MARK_SLOT, &mark);
    let source = source.replace(PAUSED_SLOT, &paused);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&source);
}

/// An Android phone drawn in CSS and SVG around a picture, a muted looping
/// video or live content. It scales with its width, up to 450 pixels.
#[component]
pub fn Android(
    /// A picture that fills the screen. A new one fades in over it.
    #[props(into)]
    image_src: Option<String>,
    /// A video that fills the screen instead, muted and looping. Under
    /// reduced motion it stays paused, with its controls.
    #[props(into)]
    video_src: Option<String>,
    /// The text that stands for the picture or the video.
    #[props(into, default)]
    alt: String,
    /// The colour of the phone's metal.
    #[props(default)]
    finish: AndroidFinish,
    /// The colour of the clock, the glyphs and the gesture bar.
    #[props(default)]
    status_bar: AndroidStatusBar,
    /// The clock of the status bar.
    #[props(into, default = "9:41".to_string())]
    time: String,
    /// Keeps the content clear of the status and gesture bars.
    #[props(default = true)]
    safe_area: bool,
    /// What screen readers say of the phone.
    #[props(into, default = "Phone screen".to_string())]
    label: String,
    #[props(into)] class: Option<String>,
    /// Your own inline style, written after the phone's.
    #[props(into)]
    style: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// Live content, over the picture when there is one. It scrolls inside
    /// the screen.
    children: Option<Element>,
) -> Element {
    let media = media_of(image_src, video_src);
    let shown_media = media.filter(has_source);
    let tone_class = status_bar.class();
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);
    let content_style = content_style_of(safe_area);

    rsx! {
        figure {
            aria_label: label,
            class: root_class,
            style: root_style_of(style),
            ..attributes,
            div { aria_hidden: "true", class: "absolute", style: shadow_style() }
            Hardware { finish }
            div {
                class: "bg-background text-foreground absolute overflow-hidden",
                style: screen_style(),
                if let Some(media) = shown_media {
                    ScreenMedia { media, alt }
                }
                if let Some(content) = children {
                    div {
                        class: "absolute inset-0 flex [scrollbar-width:none] flex-col overflow-y-auto overscroll-contain [&::-webkit-scrollbar]:hidden",
                        style: content_style,
                        {content}
                    }
                }
                StatusBar { time, tone_class }
                PunchHoleCamera {}
                GestureBar { tone_class }
            }
        }
    }
}

/// The metal, the side buttons and the glass, as one drawing.
#[component]
fn Hardware(finish: AndroidFinish) -> Element {
    let id = use_id();
    let rail_id = format!("android-{id}-rail");
    let button_id = format!("android-{id}-button");
    let palette = finish.palette();
    let button_x = FRAME.x + FRAME.width - 1.0;

    rsx! {
        svg {
            "aria-hidden": "true",
            "viewBox": "0 0 {DEVICE_WIDTH} {DEVICE_HEIGHT}",
            "fill": "none",
            class: "absolute inset-0 size-full",
            defs {
                linearGradient {
                    id: "{rail_id}",
                    "x1": "0",
                    "y1": "0",
                    "x2": "0.35",
                    "y2": "1",
                    stop { "offset": "0", "stop-color": palette.highlight }
                    stop { "offset": "0.12", "stop-color": palette.base }
                    stop { "offset": "0.86", "stop-color": palette.base }
                    stop { "offset": "1", "stop-color": palette.shade }
                }
                linearGradient {
                    id: "{button_id}",
                    "x1": "1",
                    "y1": "0",
                    "x2": "0",
                    "y2": "0",
                    stop { "offset": "0", "stop-color": palette.shade }
                    stop { "offset": "0.5", "stop-color": palette.highlight }
                    stop { "offset": "1", "stop-color": palette.base }
                }
            }
            for (top , height) in SIDE_BUTTONS {
                rect {
                    key: "{top}",
                    "x": "{button_x}",
                    "y": "{top}",
                    "width": "{BUTTON_DEPTH}",
                    "height": "{height}",
                    "rx": "1.5",
                    "fill": "url(#{button_id})",
                    "stroke": palette.edge,
                    "stroke-opacity": "0.45",
                    "stroke-width": "0.5",
                }
            }
            rect {
                "x": "{FRAME.x}",
                "y": "{FRAME.y}",
                "width": "{FRAME.width}",
                "height": "{FRAME.height}",
                "rx": "{FRAME.radius}",
                "fill": "url(#{rail_id})",
            }
            rect {
                "x": "{FRAME.x + 0.25}",
                "y": "{FRAME.y + 0.25}",
                "width": "{FRAME.width - 0.5}",
                "height": "{FRAME.height - 0.5}",
                "rx": "{FRAME.radius - 0.25}",
                "stroke": palette.edge,
                "stroke-opacity": "0.7",
                "stroke-width": "0.5",
            }
            rect {
                "x": "{FRAME.x + 1.75}",
                "y": "{FRAME.y + 1.75}",
                "width": "{FRAME.width - 3.5}",
                "height": "{FRAME.height - 3.5}",
                "rx": "{FRAME.radius - 1.75}",
                "stroke": palette.highlight,
                "stroke-opacity": "0.35",
                "stroke-width": "0.75",
            }
            rect {
                "x": "{GLASS.x}",
                "y": "{GLASS.y}",
                "width": "{GLASS.width}",
                "height": "{GLASS.height}",
                "rx": "{GLASS.radius}",
                "fill": GLASS_FILL,
                "stroke": "black",
                "stroke-opacity": "0.6",
                "stroke-width": "0.75",
            }
            rect {
                "x": "{GLASS.x + 1.0}",
                "y": "{GLASS.y + 1.0}",
                "width": "{GLASS.width - 2.0}",
                "height": "{GLASS.height - 2.0}",
                "rx": "{GLASS.radius - 1.0}",
                "stroke": "white",
                "stroke-opacity": "0.06",
                "stroke-width": "0.75",
            }
        }
    }
}

#[component]
fn WifiGlyph() -> Element {
    rsx! {
        svg {
            "aria-hidden": "true",
            "viewBox": "-0.5 0 17 12.6",
            "fill": "currentColor",
            "stroke": "currentColor",
            "stroke-width": "1",
            "stroke-linejoin": "round",
            style: size_style(15.0, 11.1),
            path { "d": "M8 12L0.01 4.01A11.3 11.3 0 0 1 15.99 4.01Z" }
        }
    }
}

#[component]
fn CellularGlyph() -> Element {
    rsx! {
        svg {
            "aria-hidden": "true",
            "viewBox": "0 0 16 13",
            "fill": "currentColor",
            "stroke": "currentColor",
            "stroke-width": "1",
            "stroke-linejoin": "round",
            style: size_style(13.5, 11.0),
            path { "d": "M1 12H15V1Z" }
        }
    }
}

#[component]
fn BatteryGlyph() -> Element {
    let level_path = battery_level_path_of(BATTERY_LEVEL);

    rsx! {
        svg {
            "aria-hidden": "true",
            "viewBox": "0 0 26 12",
            "fill": "currentColor",
            style: size_style(22.0, 10.2),
            rect {
                "x": "0",
                "y": "0",
                "width": "{BATTERY_WIDTH}",
                "height": "12",
                "rx": "3.5",
                "fill-opacity": "0.3",
            }
            path { "d": level_path }
            rect {
                "x": "24",
                "y": "4",
                "width": "2",
                "height": "4",
                "rx": "1",
                "fill-opacity": "0.3",
            }
        }
    }
}

#[component]
fn StatusBar(time: String, tone_class: &'static str) -> Element {
    let font_size = unit(14.0);
    let gap = unit(6.0);

    rsx! {
        div {
            aria_hidden: "true",
            class: cn(&[STATUS_BAR_CLASS, tone_class]),
            style: status_bar_style(),
            span {
                class: "leading-none font-medium tabular-nums",
                style: "font-size:{font_size}",
                "{time}"
            }
            span { class: "flex items-center", style: "gap:{gap}",
                WifiGlyph {}
                CellularGlyph {}
                BatteryGlyph {}
            }
        }
    }
}

#[component]
fn PunchHoleCamera() -> Element {
    rsx! {
        div {
            aria_hidden: "true",
            class: "pointer-events-none absolute left-1/2 flex -translate-x-1/2 items-center justify-center rounded-full bg-black",
            style: camera_style(),
            span { class: "rounded-full bg-[hsl(230_18%_8%)]", style: lens_style() }
        }
    }
}

#[component]
fn GestureBar(tone_class: &'static str) -> Element {
    rsx! {
        div {
            aria_hidden: "true",
            class: cn(&[GESTURE_BAR_CLASS, tone_class]),
            style: gesture_bar_style(),
        }
    }
}

/// The picture or the video of the screen, and the one it replaces while
/// it fades in.
#[component]
fn ScreenMedia(media: Media, alt: String) -> Element {
    let list = use_presence_list(&[media], key_of_media, PresenceMode::Sync);
    let rows = list.rows();

    rsx! {
        for row in rows {
            MediaLayer {
                key: "{row.key}",
                presence: row.presence,
                media: row.item,
                alt: alt.clone(),
            }
        }
    }
}

#[component]
fn MediaLayer(presence: PresenceRow, media: Media, alt: String) -> Element {
    let presence = use_row_presence(presence, MEDIA_MOTION);
    let Media { src, is_video } = media;

    rsx! {
        div {
            class: "absolute inset-0",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if is_video {
                ScreenVideo { src, alt }
            } else {
                img {
                    src,
                    alt,
                    draggable: "false",
                    class: "size-full object-cover",
                }
            }
        }
    }
}

/// A muted looping video that plays by itself, or stays paused with its
/// controls under reduced motion.
#[component]
fn ScreenVideo(src: String, alt: String) -> Element {
    let number = use_hook(next_video_number);
    let mut is_mounted = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let is_paused = should_reduce_motion();
        let has_mounted = is_mounted();
        if has_mounted {
            play_or_pause(number, is_paused);
        }
    });
    let shows_controls = should_reduce_motion();
    let is_decorative = alt.is_empty();
    let is_hidden = is_decorative && !shows_controls;
    let hidden_mark = is_hidden.then_some("true");
    let spoken = (!is_decorative).then_some(alt);
    let mark = is_mounted().then(|| number.to_string());

    rsx! {
        video {
            src,
            muted: true,
            r#loop: true,
            playsinline: true,
            preload: "metadata",
            controls: shows_controls,
            aria_label: spoken,
            aria_hidden: hidden_mark,
            class: "size-full object-cover",
            "data-ndekoui-android-video": mark,
            onmounted: move |_| is_mounted.set(true),
        }
    }
}
