use leptos::html::Video;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::web_sys::js_sys::futures::JsFuture;
use ndekoui_leptos::icons::{
    ChevronLeftIcon, ChevronRightIcon, CopyIcon, PadlockIcon, PanelLeftIcon, PlusIcon,
    RefreshCwIcon, ShareBoxIcon,
};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

/// A text as a text only when it has one: Leptos writes an empty text as a
/// space on the server.
fn shown_text_of(text: String) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text)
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

/// A Safari window drawn around a picture, a muted looping video or live
/// content. Its other attributes reach the `<figure>` through `attr:`.
#[component]
pub fn Safari(
    /// The address in the toolbar, shown without its protocol.
    #[prop(into, default = DEFAULT_URL.into())]
    url: Signal<String>,
    /// A picture that fills the page. A new one fades in over it.
    #[prop(into, optional)]
    image_src: MaybeProp<String>,
    /// A video that fills the page instead, muted and looping. Under
    /// reduced motion it stays paused, with its controls.
    #[prop(into, optional)]
    video_src: MaybeProp<String>,
    /// The text that stands for the picture or the video.
    #[prop(into, optional)]
    alt: Signal<String>,
    /// How much of the toolbar shows.
    #[prop(into, optional)]
    mode: Signal<SafariMode>,
    /// The page's width over its height. Without it, a picture or a video
    /// takes 16 by 10, and live content its own height.
    #[prop(into, optional)]
    aspect_ratio: MaybeProp<f64>,
    /// What screen readers say of the window, its address without it.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Live content, over the picture when there is one.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let display_url = Signal::derive(move || url.with(|url| display_url_of(url)));
    let figure_label = move || display_url.with(|url| figure_label_of(label.get(), url));
    let media = Memo::new(move |_| media_of(image_src.get(), video_src.get()));
    let has_media = Memo::new(move |_| media.with(|media| media.as_ref().is_some_and(has_source)));
    let has_children = children.is_some();
    let content_ratio = Memo::new(move |_| {
        let ratio = aspect_ratio.get();
        content_ratio_of(ratio, has_media.get(), has_children)
    });
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };
    let content = children.map(|children| {
        let content_class = move || {
            let has_fixed_height = content_ratio.with(Option::is_some);
            content_class_of(has_fixed_height)
        };
        view! { <div class=content_class>{children()}</div> }
    });

    view! {
        <figure aria-label=figure_label class=root_class>
            <Toolbar url=display_url mode=mode />
            <div
                class="bg-background text-foreground relative"
                style=move || ratio_style_of(content_ratio.get())
            >
                <Show when=move || has_media.get()>
                    <WindowMedia media=media alt=alt />
                </Show>
                {content}
            </div>
        </figure>
    }
}

#[component]
fn TrafficLights() -> impl IntoView {
    let lights = TRAFFIC_LIGHTS.map(|color| {
        view! {
            <span
                class="size-3 rounded-full shadow-[inset_0_0_0_0.5px_rgb(0_0_0/0.14)]"
                style=format!("background-color:{color}")
            ></span>
        }
    });

    view! { <span class="flex shrink-0 items-center gap-2">{lights.collect_view()}</span> }
}

#[component]
fn ToolbarGlyph(#[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    view! { <span class=cn(&[TOOLBAR_GLYPH_CLASS, class])>{children()}</span> }
}

/// The address, centred: an empty glyph on the left balances the reload one.
#[component]
fn AddressField(url: Signal<String>) -> impl IntoView {
    view! {
        <span class="bg-foreground/[0.05] dark:bg-foreground/[0.08] flex h-[30px] min-w-0 items-center gap-1.5 rounded-lg px-2.5">
            <span class="size-3.5 shrink-0"></span>
            <span class="flex min-w-0 flex-1 items-center justify-center gap-1">
                <PadlockIcon class="text-muted-foreground size-3 shrink-0" />
                <span class="text-foreground truncate text-[13px] leading-none">
                    {move || shown_text_of(url.get())}
                </span>
            </span>
            <RefreshCwIcon class="text-muted-foreground size-3.5 shrink-0" />
        </span>
    }
}

#[component]
fn Toolbar(url: Signal<String>, mode: Signal<SafariMode>) -> impl IntoView {
    let is_full = move || mode.get() == SafariMode::Full;
    let toolbar_class = move || {
        let height = mode.get().toolbar_height();
        cn(&[TOOLBAR_CLASS, height])
    };

    view! {
        <div aria-hidden="true" class=toolbar_class>
            <span class="text-muted-foreground flex items-center gap-5">
                <TrafficLights />
                <Show when=is_full>
                    <span class="flex items-center">
                        <ToolbarGlyph class="mr-2 @max-xl:hidden">
                            <PanelLeftIcon />
                        </ToolbarGlyph>
                        <ToolbarGlyph>
                            <ChevronLeftIcon />
                        </ToolbarGlyph>
                        <ToolbarGlyph class="opacity-40 @max-md:hidden">
                            <ChevronRightIcon />
                        </ToolbarGlyph>
                    </span>
                </Show>
            </span>
            <AddressField url=url />
            <span class="text-muted-foreground flex items-center justify-end">
                <Show when=is_full>
                    <ToolbarGlyph class="@max-xl:hidden">
                        <ShareBoxIcon />
                    </ToolbarGlyph>
                    <ToolbarGlyph class="@max-md:hidden">
                        <PlusIcon />
                    </ToolbarGlyph>
                    <ToolbarGlyph class="@max-md:hidden">
                        <CopyIcon />
                    </ToolbarGlyph>
                </Show>
            </span>
        </div>
    }
}

/// The picture or the video of the page, and the one it replaces while
/// it fades in.
#[component]
fn WindowMedia(media: Memo<Option<Media>>, alt: Signal<String>) -> impl IntoView {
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
        return view! { <WindowVideo src=src alt=alt /> }.into_any();
    }
    view! {
        <img src=src alt=move || alt.get() draggable="false" class="size-full object-cover object-top" />
    }
    .into_any()
}

/// A muted looping video that plays by itself, or stays paused with its
/// controls under reduced motion.
#[component]
fn WindowVideo(src: String, alt: Signal<String>) -> impl IntoView {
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
            class="size-full object-cover object-top"
        ></video>
    }
}
