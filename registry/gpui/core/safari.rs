use gpui::Role;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::icons::{
    ChevronLeftIcon, ChevronRightIcon, CopyIcon, PadlockIcon, PanelLeftIcon, PlayIcon, PlusIcon,
    RefreshCwIcon, ShareBoxIcon,
};
use ndekoui_gpui::look::Boxed;
use ndekoui_gpui::motion::{
    Carry, CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

#[allow(dead_code, reason = "an app uses only some of the modes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SafariMode {
    Simple,
    #[default]
    Full,
}

const DEFAULT_URL: &str = "example.com";

const DEFAULT_ASPECT_RATIO: f64 = 16.0 / 10.0;

const TRAFFIC_LIGHTS: [u32; 3] = [0xff5f57, 0xfebc2f, 0x28c840];

const NARROW: f32 = 448.0;

const MEDIUM: f32 = 576.0;

const MEDIA_FADE_SECONDS: f64 = 0.24;

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const MEDIA_MOTION: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: Transition::tween(MEDIA_FADE_SECONDS, CubicBezier::new(0.23, 1.0, 0.32, 1.0)),
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: MEDIA_FADE_SECONDS,
};

/// What a device shows on its screen. GPUI plays no video: a video is drawn as its image, or as
/// a dark screen with a play mark.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Media {
    image: Option<SharedString>,
    video: Option<SharedString>,
}

pub(crate) fn media_of(
    image_src: Option<SharedString>,
    video_src: Option<SharedString>,
) -> Option<Media> {
    let image = image_src.filter(|src| !src.is_empty());
    let video = video_src.filter(|src| !src.is_empty());
    let is_empty = image.is_none() && video.is_none();
    if is_empty {
        return None;
    }
    Some(Media { image, video })
}

fn key_of_media(media: &Media) -> SharedString {
    let source = media.video.clone().or_else(|| media.image.clone());
    source.unwrap_or_default()
}

/// The media of a screen: the last one fades out over the next one.
pub(crate) struct ScreenMedia {
    key: Key,
    media: Media,
    alt: SharedString,
    is_from_top: bool,
}

component!(ScreenMedia);

impl ScreenMedia {
    #[track_caller]
    pub(crate) fn new(media: Media, alt: SharedString) -> Self {
        Self {
            key: Key::here(),
            media,
            alt,
            is_from_top: false,
        }
    }

    /// What does not fit is cut at the bottom instead of on both sides.
    fn cut_at_bottom(mut self) -> Self {
        self.is_from_top = true;
        self
    }
}

impl RenderOnce for ScreenMedia {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let list = use_presence_list(window, cx, &[self.media], key_of_media, PresenceMode::Sync);
        let alt = self.alt;
        let is_from_top = self.is_from_top;
        let rows = list.rows().into_iter().map(move |row| MediaLayer {
            key: Key::here().named(row.key),
            presence: row.presence,
            media: row.item,
            alt: alt.clone(),
            is_from_top,
        });
        div().absolute().inset_0().children(rows)
    }
}

struct MediaLayer {
    key: Key,
    presence: PresenceRow,
    media: Media,
    alt: SharedString,
    is_from_top: bool,
}

component!(MediaLayer);

/// GPUI only follows the shape of a picture whose width is a number.
fn picture_of(src: SharedString, whole_width: Option<Pixels>) -> AnyElement {
    let image = img(src).object_fit(ObjectFit::Cover);
    match whole_width {
        Some(width) => image.w(width).min_h_full().into_any_element(),
        None => image.size_full().into_any_element(),
    }
}

fn dark_screen() -> AnyElement {
    let mark = PlayIcon::new().look(Look::new().size_8());
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(black())
        .text_color(white().opacity(0.8))
        .child(mark)
        .into_any_element()
}

impl RenderOnce for MediaLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_row_presence(window, cx, self.presence, MEDIA_MOTION);
        let layer = use_box(window, cx);
        let width = layer.get().map(|bounds| bounds.size.width);
        let whole_width = width.filter(|_| self.is_from_top);
        let picture = self.media.image.map(|src| picture_of(src, whole_width));
        let picture = picture.unwrap_or_else(dark_screen);
        let has_name = !self.alt.is_empty();
        let place = Look::new().absolute().inset_0().overflow_hidden();
        div()
            .id("media")
            .look(cn([place, presence.look()]))
            .when(has_name, |layer| {
                layer.role(Role::Image).aria_label(self.alt)
            })
            .child(picture)
            .child(layer.probe())
            .carried(presence)
    }
}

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

fn display_url_of(url: &str) -> String {
    let address = without_protocol(url);
    let shown = address.strip_suffix('/').unwrap_or(address);
    shown.to_string()
}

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

fn root_look() -> Look {
    let theme = theme();
    let shade = black().opacity(0.08);
    let far = BoxShadow::new(px(0.0), px(20.0), shade)
        .blur_radius(px(25.0))
        .spread_radius(px(-5.0));
    let near = BoxShadow::new(px(0.0), px(8.0), shade)
        .blur_radius(px(10.0))
        .spread_radius(px(-6.0));
    Look::new()
        .container()
        .relative()
        .w_full()
        .overflow_hidden()
        .rounded(theme.radius_xl)
        .bg(theme.card)
        .text_color(theme.card_foreground)
        .hairline_ring()
        .ring_color(theme.foreground.opacity(0.1))
        .shadow_css(&[far, near])
}

fn toolbar_look(mode: SafariMode) -> Look {
    let ink = theme().foreground;
    let mut height = px(52.0);
    if mode == SafariMode::Simple {
        height = px(44.0);
    }
    let edge = BoxShadow::new(px(0.0), px(1.0), white().opacity(0.06)).inset();
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .flex()
        .items_center()
        .gap_3()
        .h(height)
        .pr_3()
        .pl_5()
        .bg(ink.opacity(0.03))
        .dark(move |look| look.bg(ink.opacity(0.05)).shadow_css(&[edge]))
}

/// Shown from this width of the window up.
fn shown_from(width: f32) -> Look {
    Look::new().below_container(px(width), |look| look.hidden())
}

fn toolbar_glyph(icon: impl IntoElement, look: Look) -> Boxed {
    let glyph = Look::new()
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .svg_look(|look| look.size_4());
    div().look(cn([glyph, look])).child(icon)
}

fn traffic_lights() -> impl IntoElement {
    let edge = BoxShadow::new(px(0.0), px(0.0), black().opacity(0.14))
        .spread_radius(px(0.5))
        .inset();
    let light = Look::new().size_3().rounded_full().shadow_css(&[edge]);
    let lights = TRAFFIC_LIGHTS.map(|color| div().look(light.clone().bg(rgb(color))));
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .children(lights)
}

fn address_field(url: String) -> impl IntoElement {
    let theme = theme();
    let ink = theme.foreground;
    let field = Look::new()
        .flex()
        .h(px(30.0))
        .w_full()
        .max_w(rems(30.0))
        .min_w_0()
        .items_center()
        .gap_1p5()
        .rounded(theme.radius_lg)
        .bg(ink.opacity(0.05))
        .px_2p5()
        .dark(move |look| look.bg(ink.opacity(0.08)));
    let muted = Look::new()
        .flex_shrink_0()
        .text_color(theme.muted_foreground);
    let padlock = PadlockIcon::new().look(muted.clone().size_3());
    let reload = RefreshCwIcon::new().look(muted.size_3p5());
    let address = div()
        .truncate()
        .text_size(px(13.0))
        .line_height(px(18.0))
        .text_color(ink)
        .child(url);
    let middle = div()
        .flex()
        .min_w_0()
        .flex_1()
        .items_center()
        .justify_center()
        .gap_1()
        .child(padlock)
        .child(address);
    div()
        .look(field)
        .child(div().size_3p5().flex_shrink_0())
        .child(middle)
        .child(reload)
}

fn toolbar(url: String, mode: SafariMode) -> impl IntoElement {
    let is_full = mode == SafariMode::Full;
    let side = Look::new()
        .flex()
        .flex_1()
        .flex_basis(px(0.0))
        .items_center()
        .text_color(theme().muted_foreground);
    let leading = div()
        .look(side.clone().gap_5())
        .child(traffic_lights())
        .when(is_full, |side| {
            let next = shown_from(NARROW).opacity(0.4);
            let glyphs = div()
                .flex()
                .items_center()
                .child(toolbar_glyph(
                    PanelLeftIcon::new(),
                    shown_from(MEDIUM).mr_2(),
                ))
                .child(toolbar_glyph(ChevronLeftIcon::new(), Look::new()))
                .child(toolbar_glyph(ChevronRightIcon::new(), next));
            side.child(glyphs)
        });
    let trailing = div().look(side.justify_end()).when(is_full, |side| {
        side.child(toolbar_glyph(ShareBoxIcon::new(), shown_from(MEDIUM)))
            .child(toolbar_glyph(PlusIcon::new(), shown_from(NARROW)))
            .child(toolbar_glyph(CopyIcon::new(), shown_from(NARROW)))
    });
    div()
        .look(toolbar_look(mode))
        .child(leading)
        .child(address_field(url))
        .child(trailing)
}

pub struct Safari {
    key: Key,
    url: SharedString,
    image_src: Option<SharedString>,
    video_src: Option<SharedString>,
    alt: SharedString,
    mode: SafariMode,
    aspect_ratio: Option<f64>,
    label: Option<SharedString>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Safari);
ndekoui_gpui::default_new!(Safari);

impl Safari {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            url: SharedString::from(DEFAULT_URL),
            image_src: None,
            video_src: None,
            alt: SharedString::default(),
            mode: SafariMode::default(),
            aspect_ratio: None,
            label: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn url(mut self, url: impl Into<SharedString>) -> Self {
        self.url = url.into();
        self
    }

    pub fn image_src(mut self, image_src: impl Into<SharedString>) -> Self {
        self.image_src = Some(image_src.into());
        self
    }

    pub fn video_src(mut self, video_src: impl Into<SharedString>) -> Self {
        self.video_src = Some(video_src.into());
        self
    }

    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = alt.into();
        self
    }

    pub fn mode(mut self, mode: SafariMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn aspect_ratio(mut self, aspect_ratio: f64) -> Self {
        self.aspect_ratio = Some(aspect_ratio);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Safari {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Safari {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let theme = theme();
        let url = display_url_of(&self.url);
        let named = format!("Browser window at {url}");
        let label = self.label.unwrap_or_else(|| SharedString::from(named));
        let media = media_of(self.image_src, self.video_src);
        let has_children = !self.children.is_empty();
        let ratio = content_ratio_of(self.aspect_ratio, media.is_some(), has_children);
        let mut screen = Look::new()
            .relative()
            .w_full()
            .bg(theme.background)
            .text_color(theme.foreground);
        let mut content = Look::new().relative();
        if let Some(ratio) = ratio {
            screen = screen.aspect_ratio(ratio as f32);
            content = content.absolute().inset_0().overflow_y_scroll();
        }
        let media = media.map(|media| ScreenMedia::new(media, self.alt).cut_at_bottom());
        let screen = div()
            .look(screen)
            .children(media)
            .when(has_children, |screen| {
                let content = div().id("content").look(content);
                screen.child(content.children(self.children))
            });
        div()
            .id("safari")
            .role(Role::Figure)
            .aria_label(label)
            .look(cn([root_look(), self.look]))
            .child(toolbar(url, self.mode))
            .child(screen)
    }
}
