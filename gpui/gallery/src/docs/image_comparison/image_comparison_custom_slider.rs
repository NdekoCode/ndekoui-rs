use std::sync::Arc;

use gpui::{Image, ImageFormat};
use ndekoui_gpui::paint::hex;
use ndekoui_gpui::prelude::*;

use crate::components::core::image_comparison::{
    ImageComparison, ImageComparisonImage, ImageComparisonPosition, ImageComparisonSlider,
};

struct Palette {
    background: &'static str,
    card: &'static str,
    foreground: &'static str,
    muted_foreground: &'static str,
    border: &'static str,
    primary_foreground: &'static str,
}

const LIGHT_TOKENS: Palette = Palette {
    background: "#f9f9fa",
    card: "#ffffff",
    foreground: "#18181b",
    muted_foreground: "#67676f",
    border: "#e2e2e4",
    primary_foreground: "#ffffff",
};

const DARK_TOKENS: Palette = Palette {
    background: "#111113",
    card: "#18181b",
    foreground: "#e4e4e7",
    muted_foreground: "#9999a3",
    border: "#27272a",
    primary_foreground: "#ffffff",
};

const NAV_ITEMS: [&str; 4] = ["Inbox", "Boards", "Reports", "Members"];

const STATS: [(&str, &str); 3] = [
    ("Tasks done", "132"),
    ("Hours logged", "318"),
    ("On time", "94%"),
];

const BAR_HEIGHTS: [usize; 7] = [180, 240, 150, 280, 220, 300, 200];

const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

fn draw_nav(palette: &Palette) -> String {
    let fill = palette.muted_foreground;
    let mut nav = String::new();
    for (index, item) in NAV_ITEMS.iter().enumerate() {
        let y = 200 + index * 64;
        let label = format!("<text x='64' y='{y}' font-size='26' fill='{fill}'>{item}</text>");
        nav.push_str(&label);
    }
    nav
}

fn draw_stats(palette: &Palette) -> String {
    let Palette {
        card,
        foreground,
        muted_foreground,
        border,
        ..
    } = palette;
    let mut stats = String::new();
    for (index, (label, value)) in STATS.iter().enumerate() {
        let x = 400 + index * 380;
        let text_x = x + 36;
        let frame = format!(
            "<rect x='{x}' y='230' width='340' height='200' rx='24' fill='{card}' stroke='{border}' stroke-width='2'/>"
        );
        let caption = format!(
            "<text x='{text_x}' y='296' font-size='24' fill='{muted_foreground}'>{label}</text>"
        );
        let figure = format!(
            "<text x='{text_x}' y='380' font-size='64' font-weight='600' fill='{foreground}'>{value}</text>"
        );
        stats.push_str(&frame);
        stats.push_str(&caption);
        stats.push_str(&figure);
    }
    stats
}

fn draw_chart(palette: &Palette, primary: &str) -> String {
    let Palette {
        card,
        muted_foreground,
        border,
        ..
    } = palette;
    let mut chart = format!(
        "<rect x='400' y='470' width='1100' height='460' rx='24' fill='{card}' stroke='{border}' stroke-width='2'/>"
    );
    for (index, height) in BAR_HEIGHTS.iter().enumerate() {
        let x = 470 + index * 150;
        let y = 850 - height;
        let bar = format!(
            "<rect x='{x}' y='{y}' width='64' height='{height}' rx='14' fill='{primary}'/>"
        );
        chart.push_str(&bar);
    }
    for (index, day) in DAYS.iter().enumerate() {
        let x = 502 + index * 150;
        let label = format!(
            "<text x='{x}' y='892' font-size='22' text-anchor='middle' fill='{muted_foreground}'>{day}</text>"
        );
        chart.push_str(&label);
    }
    chart
}

fn draw_workspace(palette: &Palette) -> Arc<Image> {
    let primary = hex(theme().primary);
    let Palette {
        background,
        card,
        foreground,
        muted_foreground,
        border,
        primary_foreground,
    } = palette;
    let nav = draw_nav(palette);
    let stats = draw_stats(palette);
    let chart = draw_chart(palette, &primary);
    let parts = [
        "<svg xmlns='http://www.w3.org/2000/svg' width='1600' height='1000' font-family='Helvetica, Arial, sans-serif'>"
            .to_string(),
        format!("<rect width='1600' height='1000' fill='{background}'/>"),
        format!("<rect width='320' height='1000' fill='{card}'/>"),
        format!("<rect x='320' width='2' height='1000' fill='{border}'/>"),
        format!("<circle cx='76' cy='92' r='18' fill='{foreground}'/>"),
        format!(
            "<text x='108' y='102' font-size='30' font-weight='600' fill='{foreground}'>Tidewell</text>"
        ),
        nav,
        format!(
            "<text x='400' y='130' font-size='46' font-weight='600' fill='{foreground}'>Weekly report</text>"
        ),
        format!(
            "<text x='400' y='178' font-size='26' fill='{muted_foreground}'>12 to 18 May</text>"
        ),
        format!(
            "<rect x='1280' y='88' width='220' height='64' rx='32' fill='{primary}'/>"
        ),
        format!(
            "<text x='1390' y='129' font-size='24' font-weight='500' text-anchor='middle' fill='{primary_foreground}'>Share report</text>"
        ),
        stats,
        chart,
        "</svg>".to_string(),
    ];
    let svg = parts.concat();
    let image = Image::from_bytes(ImageFormat::Svg, svg.into_bytes());
    Arc::new(image)
}

pub struct ImageComparisonCustomSlider {
    key: Key,
}

component!(ImageComparisonCustomSlider);
ndekoui_gpui::default_new!(ImageComparisonCustomSlider);

#[allow(dead_code)]
impl ImageComparisonCustomSlider {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ImageComparisonCustomSlider {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ImageComparison::new()
            .look(
                Look::new()
                    .ring(theme().hairline, theme().border)
                    .aspect_ratio(16.0 / 10.0)
                    .w_full()
                    .rounded(theme().radius_xl),
            )
            .child(
                ImageComparisonImage::new()
                    .drawn(draw_workspace(&DARK_TOKENS))
                    .alt("Tidewell weekly report in the dark theme")
                    .position(ImageComparisonPosition::Left),
            )
            .child(
                ImageComparisonImage::new()
                    .drawn(draw_workspace(&LIGHT_TOKENS))
                    .alt("Tidewell weekly report in the light theme")
                    .position(ImageComparisonPosition::Right),
            )
            .child(
                ImageComparisonSlider::new()
                    .look(
                        Look::new()
                            .bg(theme().primary.opacity(0.4))
                            .w_2()
                            .backdrop_blur(px(4.0))
                            .transition(Moves::COLORS, 150, Curve::Default)
                            .hover(|look| look.bg(theme().primary.opacity(0.7))),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().primary)
                                .absolute()
                                .top_1_2()
                                .left_1_2()
                                .h_8()
                                .w_6()
                                .translate(relative(-0.5), relative(-0.5))
                                .rounded(theme().radius_md),
                        ),
                    ),
            )
    }
}
