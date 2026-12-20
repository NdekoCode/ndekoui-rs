//! A report in the dark and the light theme, split by a slider that follows the pointer on a spring,
//! as `app/docs/image-comparison/image-comparison-spring.tsx` draws it.

use std::sync::LazyLock;

use leptos::prelude::*;
use ndekoui_leptos::motion::SpringOptions;

use crate::components::core::image_comparison::{
    ImageComparison, ImageComparisonImage, ImageComparisonPosition, ImageComparisonSlider,
};

/// The colours the report is drawn in.
struct Palette {
    background: &'static str,
    card: &'static str,
    foreground: &'static str,
    muted_foreground: &'static str,
    border: &'static str,
    primary: &'static str,
    primary_foreground: &'static str,
}

const LIGHT_TOKENS: Palette = Palette {
    background: "hsl(240 11% 98%)",
    card: "hsl(0 0% 100%)",
    foreground: "hsl(240 6% 10%)",
    muted_foreground: "hsl(240 4% 42%)",
    border: "hsl(240 3% 89%)",
    primary: "hsl(239 84% 67%)",
    primary_foreground: "hsl(0 0% 100%)",
};

const DARK_TOKENS: Palette = Palette {
    background: "hsl(240 5% 7%)",
    card: "hsl(240 5% 10%)",
    foreground: "hsl(240 5% 90%)",
    muted_foreground: "hsl(240 5% 62%)",
    border: "hsl(240 4% 16%)",
    primary: "hsl(239 84% 67%)",
    primary_foreground: "hsl(0 0% 100%)",
};

const NAV_ITEMS: [&str; 4] = ["Inbox", "Boards", "Reports", "Members"];

/// Each figure of the report: its label and its value.
const STATS: [(&str, &str); 3] = [
    ("Tasks done", "132"),
    ("Hours logged", "318"),
    ("On time", "94%"),
];

const BAR_HEIGHTS: [usize; 7] = [180, 240, 150, 280, 220, 300, 200];

const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// The characters `encodeURIComponent` keeps, with letters and digits.
const KEPT_MARKS: &[u8] = b"-_.!~*'()";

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

fn draw_chart(palette: &Palette) -> String {
    let Palette {
        card,
        muted_foreground,
        border,
        primary,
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

/// `encodeURIComponent`, which also runs on the server.
fn encoded(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.bytes() {
        let is_kept = byte.is_ascii_alphanumeric() || KEPT_MARKS.contains(&byte);
        if is_kept {
            encoded.push(char::from(byte));
            continue;
        }
        let escaped = format!("%{byte:02X}");
        encoded.push_str(&escaped);
    }
    encoded
}

fn draw_workspace(palette: &Palette) -> String {
    let Palette {
        background,
        card,
        foreground,
        muted_foreground,
        border,
        primary,
        primary_foreground,
    } = palette;
    let nav = draw_nav(palette);
    let stats = draw_stats(palette);
    let chart = draw_chart(palette);
    let parts = [
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1600 1000' font-family='system-ui, sans-serif'>".to_string(),
        format!("<rect width='1600' height='1000' fill='{background}'/>"),
        format!("<rect width='320' height='1000' fill='{card}'/>"),
        format!("<rect x='320' width='2' height='1000' fill='{border}'/>"),
        format!("<circle cx='76' cy='92' r='18' fill='{foreground}'/>"),
        format!("<text x='108' y='102' font-size='30' font-weight='600' fill='{foreground}'>Tidewell</text>"),
        nav,
        format!("<text x='400' y='130' font-size='46' font-weight='600' fill='{foreground}'>Weekly report</text>"),
        format!("<text x='400' y='178' font-size='26' fill='{muted_foreground}'>12 to 18 May</text>"),
        format!("<rect x='1280' y='88' width='220' height='64' rx='32' fill='{primary}'/>"),
        format!("<text x='1390' y='129' font-size='24' font-weight='500' text-anchor='middle' fill='{primary_foreground}'>Share report</text>"),
        stats,
        chart,
        "</svg>".to_string(),
    ];
    let svg = parts.concat();
    let image = encoded(&svg);
    format!("data:image/svg+xml;charset=utf-8,{image}")
}

static DARK_WORKSPACE: LazyLock<String> = LazyLock::new(|| draw_workspace(&DARK_TOKENS));

static LIGHT_WORKSPACE: LazyLock<String> = LazyLock::new(|| draw_workspace(&LIGHT_TOKENS));

const SLIDER_SPRING: SpringOptions = SpringOptions {
    bounce: Some(0.3),
    ..SpringOptions::NONE
};

#[component]
pub fn ImageComparisonSpring() -> impl IntoView {
    view! {
        <ImageComparison
            class="hairline-ring ring-border aspect-16/10 w-full rounded-xl"
            enable_hover=true
            spring_options=SLIDER_SPRING
        >
            <ImageComparisonImage
                src=DARK_WORKSPACE.as_str()
                alt="Tidewell weekly report in the dark theme"
                position=ImageComparisonPosition::Left
            />
            <ImageComparisonImage
                src=LIGHT_WORKSPACE.as_str()
                alt="Tidewell weekly report in the light theme"
                position=ImageComparisonPosition::Right
            />
            <ImageComparisonSlider class="bg-primary/60 w-0.5 backdrop-blur-xs" />
        </ImageComparison>
    }
}
