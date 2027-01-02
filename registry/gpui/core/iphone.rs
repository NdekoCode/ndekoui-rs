use gpui::Role;
use ndekoui_gpui::icons::ink;
use ndekoui_gpui::paint::picture;
use ndekoui_gpui::prelude::*;

use crate::components::core::safari::{ScreenMedia, media_of};

#[allow(dead_code, reason = "an app uses only some of the finishes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IphoneFinish {
    Natural,
    #[default]
    Black,
    White,
}

#[allow(dead_code, reason = "an app uses only some of the status bars")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IphoneStatusBar {
    #[default]
    Auto,
    Light,
    Dark,
}

impl IphoneStatusBar {
    fn color(self) -> Hsla {
        match self {
            Self::Auto => theme().foreground,
            Self::Light => white(),
            Self::Dark => black(),
        }
    }
}

pub(crate) struct Palette {
    pub highlight: &'static str,
    pub base: &'static str,
    pub shade: &'static str,
    pub edge: &'static str,
}

const NATURAL: Palette = Palette {
    highlight: "#dfdcd8",
    base: "#b0aca6",
    shade: "#7e7872",
    edge: "#5e5955",
};

const BLACK: Palette = Palette {
    highlight: "#71747a",
    base: "#424448",
    shade: "#27282b",
    edge: "#161618",
};

const WHITE: Palette = Palette {
    highlight: "#fbfaf9",
    base: "#e5e4e0",
    shade: "#bebbb7",
    edge: "#9d9a95",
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

/// A part of a phone, in the units of its drawing.
#[derive(Clone, Copy)]
pub(crate) struct Plate {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub radius: f64,
}

impl Plate {
    fn inset(self, by: f64) -> Self {
        Self {
            x: self.x + by,
            y: self.y + by,
            width: self.width - by * 2.0,
            height: self.height - by * 2.0,
            radius: self.radius - by,
        }
    }

    pub(crate) fn drawn(self, paint: &str) -> String {
        let Self {
            x,
            y,
            width,
            height,
            radius,
        } = self;
        format!(
            r#"<rect x="{x}" y="{y}" width="{width}" height="{height}" rx="{radius}" {paint}/>"#
        )
    }

    /// The edge line `by` inside the plate.
    pub(crate) fn edge(self, by: f64, color: &str, opacity: f64, width: f64) -> String {
        let paint =
            format!(r#"stroke="{color}" stroke-opacity="{opacity}" stroke-width="{width}""#);
        self.inset(by).drawn(&paint)
    }

    /// The place of the plate on the phone, whose whole width is `device_width` units.
    pub(crate) fn look(self, device_width: f64) -> Look {
        scaled(device_width, move |look, unit| {
            look.absolute()
                .left(unit.px(self.x))
                .top(unit.px(self.y))
                .w(unit.px(self.width))
                .h(unit.px(self.height))
                .rounded(unit.px(self.radius))
        })
    }
}

/// The size on screen of one unit of the drawing.
#[derive(Clone, Copy)]
pub(crate) struct Unit(gpui::Pixels);

impl Unit {
    pub(crate) fn px(self, value: f64) -> gpui::Pixels {
        self.0 * value as f32
    }
}

/// A look written in units of the drawing: it follows the width of the phone.
pub(crate) fn scaled(device_width: f64, build: impl Fn(Look, Unit) -> Look + 'static) -> Look {
    let percent = 100.0 / device_width as f32;
    Look::new().using(move |look, vars| {
        let unit = Unit(vars.cqw(percent));
        build(look, unit)
    })
}

pub(crate) fn cast_shadow(frame: Plate, device_width: f64) -> Look {
    let shadow = scaled(device_width, |look, unit| {
        let near = BoxShadow::new(px(0.0), unit.px(1.0), black().opacity(0.12));
        let far = BoxShadow::new(px(0.0), unit.px(28.0), black().opacity(0.3));
        look.shadow_css(&[
            near.blur_radius(unit.px(2.0)),
            far.blur_radius(unit.px(56.0)).spread_radius(unit.px(-20.0)),
        ])
    });
    cn([frame.look(device_width), shadow])
}

/// The content of a screen, which scrolls between the bars of the phone.
pub(crate) fn screen_content(
    children: Vec<AnyElement>,
    device_width: f64,
    safe_area: Option<(f64, f64)>,
) -> Option<impl IntoElement> {
    if children.is_empty() {
        return None;
    }
    let mut look = Look::new()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .overflow_y_scroll();
    if let Some((top, bottom)) = safe_area {
        let padding = scaled(device_width, move |look, unit| {
            look.pt(unit.px(top)).pb(unit.px(bottom))
        });
        look = cn([look, padding]);
    }
    Some(div().id("content").look(look).children(children))
}

/// A drawing of the status bar, in its colour.
pub(crate) fn glyph(
    device_width: f64,
    width: f64,
    height: f64,
    drawing: impl Into<SharedString>,
) -> impl IntoElement {
    let size = scaled(device_width, move |look, unit| {
        look.w(unit.px(width)).h(unit.px(height))
    });
    div().look(size.flex_shrink_0()).child(ink(drawing))
}

pub(crate) fn stops(stops: &[(f64, &str)]) -> String {
    let stops = stops.iter();
    let stops =
        stops.map(|(offset, color)| format!(r#"<stop offset="{offset}" stop-color="{color}"/>"#));
    stops.collect()
}

pub(crate) fn drawing(width: f64, height: f64, body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" fill="none">{body}</svg>"#
    )
}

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

const STATUS_ZONE_WIDTH: f64 = (SCREEN.width - ISLAND_WIDTH) / 2.0;

const LEFT_BUTTONS: [(f64, f64); 3] = [(172.0, 36.0), (250.0, 62.0), (326.0, 62.0)];

const LEFT_BUTTON_X: f64 = FRAME.x - BUTTON_DEPTH + 1.0;

const SIDE_BUTTON_TOP: f64 = 254.0;

const SIDE_BUTTON_HEIGHT: f64 = 100.0;

const SIDE_BUTTON_X: f64 = FRAME.x + FRAME.width - 1.0;

const ANTENNA_LINES: [f64; 2] = [96.0, 808.0];

const ANTENNA_HEIGHT: f64 = 2.5;

const RIM_WIDTH: f64 = GLASS.x - FRAME.x;

pub(crate) const GLASS_PAINT: &str =
    r##"fill="#070708" stroke="#000" stroke-opacity="0.6" stroke-width="0.75""##;

const CELLULAR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 17 11"><rect y="7" width="3" height="4" rx="0.9"/><rect x="4.6" y="4.7" width="3" height="6.3" rx="0.9"/><rect x="9.2" y="2.4" width="3" height="8.6" rx="0.9"/><rect x="13.8" width="3" height="11" rx="0.9"/></svg>"#;

const WIFI: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 15.5 11" stroke="#000" stroke-width="0.5" stroke-linejoin="round"><path d="M0.962 3.612A9.6 9.6 0 0 1 14.538 3.612L12.629 5.521A6.9 6.9 0 0 0 2.871 5.521Z"/><path d="M3.79 6.44A5.6 5.6 0 0 1 11.71 6.44L10.013 8.137A3.2 3.2 0 0 0 5.487 8.137Z"/><path d="M7.75 10.4L6.406 9.056A1.9 1.9 0 0 1 9.094 9.056Z"/></svg>"##;

/// Four fifths full.
const BATTERY: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 25 12"><rect x="0.5" y="0.5" width="21.5" height="11" rx="3.4" fill="none" stroke="#000" stroke-opacity="0.38"/><rect x="2" y="2" width="14.8" height="8" rx="2"/><path d="M23.2 4.1V7.9C24 7.6 24.5 6.85 24.5 6S24 4.4 23.2 4.1Z" fill-opacity="0.4"/></svg>"##;

fn button_drawing(x: f64, top: f64, height: f64, gradient: &str, edge: &str) -> String {
    let button = Plate {
        x,
        y: top,
        width: BUTTON_DEPTH,
        height,
        radius: 1.75,
    };
    let paint = format!(
        r#"fill="url(#{gradient})" stroke="{edge}" stroke-opacity="0.45" stroke-width="0.5""#
    );
    button.drawn(&paint)
}

fn antenna_drawing(x: f64, top: f64, shade: &str) -> String {
    let line = Plate {
        x,
        y: top,
        width: RIM_WIDTH,
        height: ANTENNA_HEIGHT,
        radius: 0.0,
    };
    line.drawn(&format!(r#"fill="{shade}" fill-opacity="0.55""#))
}

fn hardware_drawing(palette: &Palette) -> String {
    let Palette {
        highlight,
        base,
        shade,
        edge,
    } = palette;
    let rim = stops(&[
        (0.0, highlight),
        (0.14, base),
        (0.4, shade),
        (0.55, base),
        (0.78, highlight),
        (1.0, shade),
    ]);
    let button = stops(&[(0.0, shade), (0.45, highlight), (1.0, base)]);
    let mut body = format!(
        r#"<defs><linearGradient id="rim" x1="0" y1="0" x2="1" y2="1">{rim}</linearGradient><linearGradient id="left" x1="0" y1="0" x2="1" y2="0">{button}</linearGradient><linearGradient id="right" x1="1" y1="0" x2="0" y2="0">{button}</linearGradient></defs>"#
    );
    for (top, height) in LEFT_BUTTONS {
        let button = button_drawing(LEFT_BUTTON_X, top, height, "left", edge);
        body.push_str(&button);
    }
    let side = button_drawing(
        SIDE_BUTTON_X,
        SIDE_BUTTON_TOP,
        SIDE_BUTTON_HEIGHT,
        "right",
        edge,
    );
    body.push_str(&side);
    body.push_str(&FRAME.drawn(r#"fill="url(#rim)""#));
    body.push_str(&FRAME.edge(0.25, edge, 0.7, 0.5));
    body.push_str(&FRAME.edge(2.0, highlight, 0.55, 0.75));
    for top in ANTENNA_LINES {
        body.push_str(&antenna_drawing(FRAME.x, top, shade));
        body.push_str(&antenna_drawing(GLASS.x + GLASS.width, top, shade));
    }
    body.push_str(&GLASS.drawn(GLASS_PAINT));
    body.push_str(&GLASS.edge(1.0, "#fff", 0.07, 0.75));
    drawing(DEVICE_WIDTH, DEVICE_HEIGHT, &body)
}

fn unit_look(build: impl Fn(Look, Unit) -> Look + 'static) -> Look {
    scaled(DEVICE_WIDTH, build)
}

fn status_bar(time: SharedString, color: Hsla) -> impl IntoElement {
    let bar = Look::new()
        .absolute()
        .left_0()
        .right_0()
        .flex()
        .items_center()
        .justify_between()
        .select_none()
        .text_color(color)
        .transition(Moves::COLORS, 200, Curve::Default);
    let bar_place = unit_look(|look, unit| look.top(unit.px(ISLAND_TOP)).h(unit.px(ISLAND_HEIGHT)));
    let clock_zone = unit_look(|look, unit| look.w(unit.px(STATUS_ZONE_WIDTH)).pr(unit.px(8.0)));
    let glyph_zone = unit_look(|look, unit| {
        look.w(unit.px(STATUS_ZONE_WIDTH))
            .pl(unit.px(8.0))
            .gap(unit.px(5.0))
    });
    let clock = unit_look(|look, unit| look.text_size(unit.px(17.0)));
    let clock = clock
        .line_height(relative(1.0))
        .font_weight(FontWeight::SEMIBOLD)
        .tabular();
    let clock_zone = clock_zone.flex().justify_center();
    let glyph_zone = glyph_zone.flex().items_center().justify_center();
    let glyphs = div()
        .look(glyph_zone)
        .child(glyph(DEVICE_WIDTH, 17.0, 11.0, CELLULAR))
        .child(glyph(DEVICE_WIDTH, 15.5, 11.0, WIFI))
        .child(glyph(DEVICE_WIDTH, 25.0, 12.0, BATTERY));
    div()
        .look(cn([bar, bar_place]))
        .child(div().look(clock_zone).child(div().look(clock).child(time)))
        .child(glyphs)
}

fn dynamic_island() -> impl IntoElement {
    let island = unit_look(|look, unit| {
        look.top(unit.px(ISLAND_TOP))
            .left(unit.px((SCREEN.width - ISLAND_WIDTH) / 2.0))
            .w(unit.px(ISLAND_WIDTH))
            .h(unit.px(ISLAND_HEIGHT))
    });
    let lens = unit_look(|look, unit| {
        let inset = unit.px((ISLAND_HEIGHT - ISLAND_LENS) / 2.0);
        look.right(inset)
            .top(inset)
            .size(unit.px(ISLAND_LENS))
            .inset_ring(unit.px(1.5), rgb(0x1f2128))
    });
    let lens = lens.absolute().rounded_full().bg(rgb(0x111218));
    div()
        .look(island.absolute().rounded_full().bg(black()))
        .child(div().look(lens))
}

fn home_indicator(color: Hsla) -> impl IntoElement {
    let place = unit_look(|look, unit| {
        look.bottom(unit.px(HOME_INDICATOR_BOTTOM))
            .left(unit.px((SCREEN.width - HOME_INDICATOR_WIDTH) / 2.0))
            .w(unit.px(HOME_INDICATOR_WIDTH))
            .h(unit.px(HOME_INDICATOR_HEIGHT))
    });
    let bar = place
        .absolute()
        .rounded_full()
        .bg(color)
        .opacity(0.9)
        .transition(Moves::COLORS, 200, Curve::Default);
    div().look(bar)
}

pub struct Iphone {
    key: Key,
    image_src: Option<SharedString>,
    video_src: Option<SharedString>,
    alt: SharedString,
    finish: IphoneFinish,
    status_bar: IphoneStatusBar,
    time: SharedString,
    safe_area: bool,
    label: SharedString,
    look: Look,
    style: Look,
    children: Vec<AnyElement>,
}

component!(Iphone);
ndekoui_gpui::default_new!(Iphone);

impl Iphone {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            image_src: None,
            video_src: None,
            alt: SharedString::default(),
            finish: IphoneFinish::default(),
            status_bar: IphoneStatusBar::default(),
            time: SharedString::from("9:41"),
            safe_area: true,
            label: SharedString::from("Phone screen"),
            look: Look::new(),
            style: Look::new(),
            children: Vec::new(),
        }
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

    pub fn finish(mut self, finish: IphoneFinish) -> Self {
        self.finish = finish;
        self
    }

    pub fn status_bar(mut self, status_bar: IphoneStatusBar) -> Self {
        self.status_bar = status_bar;
        self
    }

    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = time.into();
        self
    }

    pub fn safe_area(mut self, safe_area: bool) -> Self {
        self.safe_area = safe_area;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn style(mut self, style: Look) -> Self {
        self.style = style;
        self
    }
}

impl ParentElement for Iphone {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Iphone {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let color = self.status_bar.color();
        let palette = self.finish.palette();
        let root = Look::new()
            .container()
            .relative()
            .w_full()
            .max_w(px(DEVICE_WIDTH as f32))
            .aspect_ratio((DEVICE_WIDTH / DEVICE_HEIGHT) as f32);
        let hardware = picture(move |_, _| hardware_drawing(palette));
        let media = media_of(self.image_src, self.video_src);
        let media = media.map(|media| ScreenMedia::new(media, self.alt));
        let safe_area = self.safe_area.then_some((SAFE_AREA_TOP, SAFE_AREA_BOTTOM));
        let content = screen_content(self.children, DEVICE_WIDTH, safe_area);
        let screen = SCREEN
            .look(DEVICE_WIDTH)
            .overflow_hidden()
            .bg(theme().background)
            .text_color(theme().foreground);
        let screen = div()
            .look(screen)
            .children(media)
            .children(content)
            .child(status_bar(self.time, color))
            .child(dynamic_island())
            .child(home_indicator(color));
        div()
            .id("iphone")
            .role(Role::Figure)
            .aria_label(self.label)
            .look(cn([root, self.look, self.style]))
            .child(div().look(cast_shadow(FRAME, DEVICE_WIDTH)))
            .child(hardware.absolute().inset_0())
            .child(screen)
    }
}
