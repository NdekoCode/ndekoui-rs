use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ChevronLeftIcon, ChevronRightIcon, CopyIcon, PadlockIcon, PanelLeftIcon, PlusIcon,
    RefreshCwIcon, ShareBoxIcon,
};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

/// How much of Safari's toolbar shows: the address alone, or the sidebar,
/// history and tab glyphs with it.
#[allow(dead_code, reason = "an app uses only some of the modes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SafariMode {
    Simple,
    #[default]
    Full,
}

impl SafariMode {
    fn toolbar_height(self) -> &'static str {
        match self {
            Self::Simple => "h-11",
            Self::Full => "h-[52px]",
        }
    }
}

const DEFAULT_URL: &str = "example.com";

const DEFAULT_ASPECT_RATIO: f64 = 16.0 / 10.0;

/// The colours of the close, minimize and zoom buttons.
const TRAFFIC_LIGHTS: [&str; 3] = ["hsl(3 100% 67%)", "hsl(41 99% 59%)", "hsl(129 67% 47%)"];

const ROOT_CLASS: &str = "bg-card text-card-foreground hairline-ring ring-foreground/10 @container relative w-full overflow-hidden rounded-xl shadow-xl shadow-black/8";

const TOOLBAR_CLASS: &str = "hairline-b border-border bg-foreground/[0.03] dark:bg-foreground/[0.05] grid grid-cols-[minmax(max-content,1fr)_minmax(0,30rem)_minmax(max-content,1fr)] items-center gap-3 pr-3 pl-5 select-none dark:shadow-[inset_0_1px_0_rgb(255_255_255/0.06)]";

const TOOLBAR_GLYPH_CLASS: &str = "flex size-7 shrink-0 items-center justify-center [&_svg]:size-4";

const CONTENT_CLASS: &str = "relative";

const SCROLLING_CONTENT_CLASS: &str =
    "absolute inset-0 [scrollbar-width:thin] overflow-y-auto overscroll-contain";

/// Where the script takes the mark of the video, and whether it holds.
const MARK_SLOT: &str = "__MARK__";

const PAUSED_SLOT: &str = "__PAUSED__";

/// Plays the video, or pauses it under reduced motion. The script runs in
/// the page, since Dioxus desktop and mobile run Rust outside the webview.
/// A browser plays by itself only a video whose property is muted, and it
/// may still refuse: the video then stays on its first frame.
const PLAY: &str = r#"
requestAnimationFrame(() => {
  const video = document.querySelector(`[data-ndekoui-safari-video="__MARK__"]`);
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

/// What fills the page: a picture, or a video.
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

/// Whether `text` is the scheme of an address, such as `https`.
fn is_scheme(text: &str) -> bool {
    let mut characters = text.chars();
    let first = characters.next();
    let starts_with_letter = first.is_some_and(|first| first.is_ascii_alphabetic());
    let has_scheme_characters = characters.all(is_scheme_character);
    starts_with_letter && has_scheme_characters
}

fn is_scheme_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '+' | '.' | '-')
}

fn without_protocol(url: &str) -> &str {
    let Some((scheme, address)) = url.split_once("://") else {
        return url;
    };
    if is_scheme(scheme) {
        return address;
    }
    url
}

/// The address as Safari shows it: without its protocol and its last slash.
fn display_url_of(url: &str) -> String {
    let address = without_protocol(url);
    let shown = address.strip_suffix('/').unwrap_or(address);
    shown.to_string()
}

/// The shape of the page: the caller's, else 16 by 10, unless live content
/// alone gives the window its height.
fn content_ratio_of(aspect_ratio: Option<f64>, has_media: bool, has_children: bool) -> Option<f64> {
    if aspect_ratio.is_some() {
        return aspect_ratio;
    }
    let follows_content = has_children && !has_media;
    if follows_content {
        return None;
    }
    Some(DEFAULT_ASPECT_RATIO)
}

fn ratio_style_of(content_ratio: Option<f64>) -> Option<String> {
    let ratio = content_ratio?;
    Some(format!("aspect-ratio:{ratio}"))
}

/// Content in a window of a fixed shape scrolls inside it.
fn content_class_of(has_fixed_height: bool) -> String {
    if has_fixed_height {
        return cn(&[CONTENT_CLASS, SCROLLING_CONTENT_CLASS]);
    }
    CONTENT_CLASS.to_string()
}

fn figure_label_of(label: Option<String>, display_url: &str) -> String {
    label.unwrap_or_else(|| format!("Browser window at {display_url}"))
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

/// A Safari window drawn around a picture, a muted looping video or live
/// content.
#[component]
pub fn Safari(
    /// The address in the toolbar, shown without its protocol.
    #[props(into, default = DEFAULT_URL.to_string())]
    url: String,
    /// A picture that fills the page. A new one fades in over it.
    #[props(into)]
    image_src: Option<String>,
    /// A video that fills the page instead, muted and looping. Under
    /// reduced motion it stays paused, with its controls.
    #[props(into)]
    video_src: Option<String>,
    /// The text that stands for the picture or the video.
    #[props(into, default)]
    alt: String,
    /// How much of the toolbar shows.
    #[props(default)]
    mode: SafariMode,
    /// The page's width over its height. Without it, a picture or a video
    /// takes 16 by 10, and live content its own height.
    aspect_ratio: Option<f64>,
    /// What screen readers say of the window, its address without it.
    #[props(into)]
    label: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// Live content, over the picture when there is one.
    children: Option<Element>,
) -> Element {
    let display_url = display_url_of(&url);
    let figure_label = figure_label_of(label, &display_url);
    let media = media_of(image_src, video_src);
    let shown_media = media.filter(has_source);
    let has_media = shown_media.is_some();
    let content_ratio = content_ratio_of(aspect_ratio, has_media, children.is_some());
    let content_class = content_class_of(content_ratio.is_some());
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);

    rsx! {
        figure { aria_label: figure_label, class: root_class, ..attributes,
            Toolbar { url: display_url, mode }
            div {
                class: "bg-background text-foreground relative",
                style: ratio_style_of(content_ratio),
                if let Some(media) = shown_media {
                    WindowMedia { media, alt }
                }
                if let Some(content) = children {
                    div { class: content_class, {content} }
                }
            }
        }
    }
}

#[component]
fn TrafficLights() -> Element {
    rsx! {
        span { class: "flex shrink-0 items-center gap-2",
            for color in TRAFFIC_LIGHTS {
                span {
                    key: "{color}",
                    class: "size-3 rounded-full shadow-[inset_0_0_0_0.5px_rgb(0_0_0/0.14)]",
                    style: "background-color:{color}",
                }
            }
        }
    }
}

#[component]
fn ToolbarGlyph(#[props(default)] class: &'static str, children: Element) -> Element {
    rsx! {
        span { class: cn(&[TOOLBAR_GLYPH_CLASS, class]), {children} }
    }
}

/// The address, centred: an empty glyph on the left balances the reload one.
#[component]
fn AddressField(url: String) -> Element {
    rsx! {
        span { class: "bg-foreground/[0.05] dark:bg-foreground/[0.08] flex h-[30px] min-w-0 items-center gap-1.5 rounded-lg px-2.5",
            span { class: "size-3.5 shrink-0" }
            span { class: "flex min-w-0 flex-1 items-center justify-center gap-1",
                PadlockIcon { class: "text-muted-foreground size-3 shrink-0" }
                span { class: "text-foreground truncate text-[13px] leading-none", "{url}" }
            }
            RefreshCwIcon { class: "text-muted-foreground size-3.5 shrink-0" }
        }
    }
}

#[component]
fn Toolbar(url: String, mode: SafariMode) -> Element {
    let is_full = mode == SafariMode::Full;
    let toolbar_class = cn(&[TOOLBAR_CLASS, mode.toolbar_height()]);

    rsx! {
        div { aria_hidden: "true", class: toolbar_class,
            span { class: "text-muted-foreground flex items-center gap-5",
                TrafficLights {}
                if is_full {
                    span { class: "flex items-center",
                        ToolbarGlyph { class: "mr-2 @max-xl:hidden", PanelLeftIcon {} }
                        ToolbarGlyph { ChevronLeftIcon {} }
                        ToolbarGlyph { class: "opacity-40 @max-md:hidden", ChevronRightIcon {} }
                    }
                }
            }
            AddressField { url }
            span { class: "text-muted-foreground flex items-center justify-end",
                if is_full {
                    ToolbarGlyph { class: "@max-xl:hidden", ShareBoxIcon {} }
                    ToolbarGlyph { class: "@max-md:hidden", PlusIcon {} }
                    ToolbarGlyph { class: "@max-md:hidden", CopyIcon {} }
                }
            }
        }
    }
}

/// The picture or the video of the page, and the one it replaces while
/// it fades in.
#[component]
fn WindowMedia(media: Media, alt: String) -> Element {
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
                WindowVideo { src, alt }
            } else {
                img {
                    src,
                    alt,
                    draggable: "false",
                    class: "size-full object-cover object-top",
                }
            }
        }
    }
}

/// A muted looping video that plays by itself, or stays paused with its
/// controls under reduced motion.
#[component]
fn WindowVideo(src: String, alt: String) -> Element {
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
            class: "size-full object-cover object-top",
            "data-ndekoui-safari-video": mark,
            onmounted: move |_| is_mounted.set(true),
        }
    }
}
