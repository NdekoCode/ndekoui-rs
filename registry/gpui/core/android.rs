use gpui::Role;
use ndekoui_gpui::paint::picture;
use ndekoui_gpui::prelude::*;

use crate::components::core::iphone::{
    GLASS_PAINT, Palette, Plate, Unit, cast_shadow, drawing, glyph, scaled, screen_content, stops,
};
use crate::components::core::safari::{ScreenMedia, media_of};

#[allow(dead_code, reason = "an app uses only some of the finishes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AndroidFinish {
    Natural,
    #[default]
    Black,
    White,
}

#[allow(dead_code, reason = "an app uses only some of the status bars")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AndroidStatusBar {
    #[default]
    Auto,
    Light,
    Dark,
}

impl AndroidStatusBar {
    fn color(self) -> Hsla {
        match self {
            Self::Auto => theme().foreground,
            Self::Light => white(),
            Self::Dark => black(),
        }
    }
}

const NATURAL: Palette = Palette {
    highlight: "#dee0e3",
    base: "#b9bdc0",
    shade: "#909498",
    edge: "#6c7075",
};

const BLACK: Palette = Palette {
    highlight: "#52555b",
    base: "#333538",
    shade: "#1f2023",
    edge: "#101113",
};

const WHITE: Palette = Palette {
    highlight: "#fbfbf8",
    base: "#eae7e1",
    shade: "#cac6bf",
    edge: "#a6a39b",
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

const BUTTON_X: f64 = FRAME.x + FRAME.width - 1.0;

const SIDE_BUTTONS: [(f64, f64); 2] = [(206.0, 58.0), (296.0, 112.0)];

const WIFI: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-0.5 0 17 12.6" stroke="#000" stroke-width="1" stroke-linejoin="round"><path d="M8 12L0.01 4.01A11.3 11.3 0 0 1 15.99 4.01Z"/></svg>"##;

const CELLULAR: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 13" stroke="#000" stroke-width="1" stroke-linejoin="round"><path d="M1 12H15V1Z"/></svg>"##;

/// Four fifths full.
const BATTERY: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 26 12"><rect width="23" height="12" rx="3.5" fill-opacity="0.3"/><path d="M3.5 0H18.4V12H3.5A3.5 3.5 0 0 1 0 8.5V3.5A3.5 3.5 0 0 1 3.5 0Z"/><rect x="24" y="4" width="2" height="4" rx="1" fill-opacity="0.3"/></svg>"#;

fn hardware_drawing(palette: &Palette) -> String {
    let Palette {
        highlight,
        base,
        shade,
        edge,
    } = palette;
    let rail = stops(&[(0.0, highlight), (0.12, base), (0.86, base), (1.0, shade)]);
    let button = stops(&[(0.0, shade), (0.5, highlight), (1.0, base)]);
    let mut body = format!(
        r#"<defs><linearGradient id="rail" x1="0" y1="0" x2="0.35" y2="1">{rail}</linearGradient><linearGradient id="button" x1="1" y1="0" x2="0" y2="0">{button}</linearGradient></defs>"#
    );
    let button_paint =
        format!(r#"fill="url(#button)" stroke="{edge}" stroke-opacity="0.45" stroke-width="0.5""#);
    for (top, height) in SIDE_BUTTONS {
        let button = Plate {
            x: BUTTON_X,
            y: top,
            width: BUTTON_DEPTH,
            height,
            radius: 1.5,
        };
        body.push_str(&button.drawn(&button_paint));
    }
    body.push_str(&FRAME.drawn(r#"fill="url(#rail)""#));
    body.push_str(&FRAME.edge(0.25, edge, 0.7, 0.5));
    body.push_str(&FRAME.edge(1.75, highlight, 0.35, 0.75));
    body.push_str(&GLASS.drawn(GLASS_PAINT));
    body.push_str(&GLASS.edge(1.0, "#fff", 0.06, 0.75));
    drawing(DEVICE_WIDTH, DEVICE_HEIGHT, &body)
}

fn unit_look(build: impl Fn(Look, Unit) -> Look + 'static) -> Look {
    scaled(DEVICE_WIDTH, build)
}

fn status_bar(time: SharedString, color: Hsla) -> impl IntoElement {
    let bar = Look::new()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .flex()
        .items_center()
        .justify_between()
        .select_none()
        .text_color(color)
        .transition(Moves::COLORS, 200, Curve::Default);
    let bar_size = unit_look(|look, unit| {
        look.h(unit.px(STATUS_BAR_HEIGHT))
            .px(unit.px(STATUS_BAR_INSET))
    });
    let clock = unit_look(|look, unit| look.text_size(unit.px(14.0)));
    let clock = clock
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular();
    let glyphs = unit_look(|look, unit| look.gap(unit.px(6.0)));
    let glyphs = div()
        .look(glyphs.flex().items_center())
        .child(glyph(DEVICE_WIDTH, 15.0, 11.1, WIFI))
        .child(glyph(DEVICE_WIDTH, 13.5, 11.0, CELLULAR))
        .child(glyph(DEVICE_WIDTH, 22.0, 10.2, BATTERY));
    div()
        .look(cn([bar, bar_size]))
        .child(div().look(clock).child(time))
        .child(glyphs)
}

fn punch_hole_camera() -> impl IntoElement {
    let camera = unit_look(|look, unit| {
        let radius = CAMERA_DIAMETER / 2.0;
        look.top(unit.px(CAMERA_CENTER_Y - radius))
            .left(unit.px(SCREEN.width / 2.0 - radius))
            .size(unit.px(CAMERA_DIAMETER))
            .ring(unit.px(1.0), rgb(0x1d1d20))
    });
    let camera = camera
        .absolute()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(black());
    let lens = unit_look(|look, unit| {
        look.size(unit.px(CAMERA_LENS))
            .inset_ring(unit.px(1.5), rgb(0x22232b))
    });
    let lens = lens.rounded_full().bg(rgb(0x111218));
    div().look(camera).child(div().look(lens))
}

fn gesture_bar(color: Hsla) -> impl IntoElement {
    let place = unit_look(|look, unit| {
        look.bottom(unit.px(GESTURE_BAR_BOTTOM))
            .left(unit.px((SCREEN.width - GESTURE_BAR_WIDTH) / 2.0))
            .w(unit.px(GESTURE_BAR_WIDTH))
            .h(unit.px(GESTURE_BAR_HEIGHT))
    });
    let bar = place
        .absolute()
        .rounded_full()
        .bg(color)
        .opacity(0.8)
        .transition(Moves::COLORS, 200, Curve::Default);
    div().look(bar)
}

pub struct Android {
    key: Key,
    image_src: Option<SharedString>,
    video_src: Option<SharedString>,
    alt: SharedString,
    finish: AndroidFinish,
    status_bar: AndroidStatusBar,
    time: SharedString,
    safe_area: bool,
    label: SharedString,
    look: Look,
    style: Look,
    children: Vec<AnyElement>,
}

component!(Android);
ndekoui_gpui::default_new!(Android);

impl Android {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            image_src: None,
            video_src: None,
            alt: SharedString::default(),
            finish: AndroidFinish::default(),
            status_bar: AndroidStatusBar::default(),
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

    pub fn finish(mut self, finish: AndroidFinish) -> Self {
        self.finish = finish;
        self
    }

    pub fn status_bar(mut self, status_bar: AndroidStatusBar) -> Self {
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

impl ParentElement for Android {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Android {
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
            .child(punch_hole_camera())
            .child(gesture_bar(color));
        div()
            .id("android")
            .role(Role::Figure)
            .aria_label(self.label)
            .look(cn([root, self.look, self.style]))
            .child(div().look(cast_shadow(FRAME, DEVICE_WIDTH)))
            .child(hardware.absolute().inset_0())
            .child(screen)
    }
}
