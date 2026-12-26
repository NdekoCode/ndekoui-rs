#![allow(dead_code, reason = "a screen uses only some of the parts")]

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CheckIcon;
use ndekoui_dioxus::motion::use_measured_size;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;

const PICKER: &str = "flex w-full flex-col gap-3";

const AREA: &str = "relative h-36 w-full cursor-crosshair touch-none rounded-lg outline-none select-none focus-visible:ring-[3px] focus-visible:ring-ring/30";

const AREA_THUMB: &str = "pointer-events-none absolute size-4 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-white shadow-[0_0_0_1px_rgb(0_0_0/0.25),0_1px_3px_rgb(0_0_0/0.3)]";

const TRACK: &str =
    "[&>*>*]:h-3! [&>*>*]:[background:var(--track)]! [&>*>*>:first-child]:opacity-0";

const HUE_TRACK: &str = "--track:linear-gradient(to right,hsl(0 100% 50%),hsl(60 100% 50%),hsl(120 100% 50%),hsl(180 100% 50%),hsl(240 100% 50%),hsl(300 100% 50%),hsl(360 100% 50%))";

const CHECKER: &str = "repeating-conic-gradient(color-mix(in oklab,var(--foreground) 18%,transparent) 0% 25%,transparent 0% 50%) 0 0/8px 8px";

const SWATCH: &str = "relative flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-md hairline-ring ring-foreground/15 outline-none transition-[scale,box-shadow] duration-150 ease-(--ease-out-strong) active:scale-[0.94] focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-card motion-reduce:transition-none [&_svg]:size-3.5";

const FINE_STEP: f64 = 0.01;

const LARGE_STEP: f64 = 0.1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub hue: f64,
    pub saturation: f64,
    pub value: f64,
    pub alpha: f64,
}

impl Color {
    pub const fn new(hue: f64, saturation: f64, value: f64) -> Self {
        Self {
            hue,
            saturation,
            value,
            alpha: 1.0,
        }
    }

    pub fn from_rgb(red: u8, green: u8, blue: u8) -> Self {
        let red = f64::from(red) / 255.0;
        let green = f64::from(green) / 255.0;
        let blue = f64::from(blue) / 255.0;
        let highest = red.max(green).max(blue);
        let lowest = red.min(green).min(blue);
        let spread = highest - lowest;
        let hue = hue_of([red, green, blue], highest, spread);
        let saturation = share_of(spread, highest);
        Self::new(hue, saturation, highest)
    }

    pub fn from_hsl(hue: f64, saturation: f64, lightness: f64) -> Self {
        let room = lightness.min(1.0 - lightness);
        let value = lightness + saturation * room;
        let rest = value - lightness;
        let share = share_of(rest, value);
        Self::new(hue.rem_euclid(360.0), 2.0 * share, value)
    }

    pub fn parse(text: &str) -> Option<Self> {
        let trimmed = text.trim();
        let digits = trimmed.strip_prefix('#').unwrap_or(trimmed);
        let is_hex = digits.chars().all(|digit| digit.is_ascii_hexdigit());
        if !is_hex {
            return None;
        }
        let full = full_digits_of(digits)?;
        let red = channel_at(&full, 0)?;
        let green = channel_at(&full, 2)?;
        let blue = channel_at(&full, 4)?;
        let alpha = channel_at(&full, 6)?;
        let color = Self::from_rgb(red, green, blue);
        Some(color.with_alpha(f64::from(alpha) / 255.0))
    }

    pub fn with_alpha(self, alpha: f64) -> Self {
        Self { alpha, ..self }
    }

    pub fn with_hue(self, hue: f64) -> Self {
        Self { hue, ..self }
    }

    pub fn rgb(self) -> [u8; 3] {
        let chroma = self.value * self.saturation;
        let sector = self.hue.rem_euclid(360.0) / 60.0;
        let slope = (sector % 2.0 - 1.0).abs();
        let middle = chroma * (1.0 - slope);
        let base = self.value - chroma;
        let parts = match sector as u8 {
            0 => [chroma, middle, 0.0],
            1 => [middle, chroma, 0.0],
            2 => [0.0, chroma, middle],
            3 => [0.0, middle, chroma],
            4 => [middle, 0.0, chroma],
            _ => [chroma, 0.0, middle],
        };
        parts.map(|part| byte_of(part + base))
    }

    pub fn hsl(self) -> [f64; 3] {
        let lightness = self.value * (1.0 - self.saturation / 2.0);
        let room = lightness.min(1.0 - lightness);
        let saturation = share_of(self.value - lightness, room);
        [self.hue, saturation, lightness]
    }

    pub fn hex(self) -> String {
        let [red, green, blue] = self.rgb();
        let solid = format!("#{red:02X}{green:02X}{blue:02X}");
        if self.alpha >= 1.0 {
            return solid;
        }
        let alpha = byte_of(self.alpha);
        format!("{solid}{alpha:02X}")
    }

    pub fn css(self) -> String {
        let [red, green, blue] = self.rgb();
        let alpha = self.alpha;
        format!("rgb({red} {green} {blue} / {alpha:.3})")
    }

    pub fn luminance(self) -> f64 {
        let [red, green, blue] = self.rgb().map(linear_of);
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    }

    pub fn contrast_with(self, other: Self) -> f64 {
        let own = self.luminance();
        let theirs = other.luminance();
        let lighter = own.max(theirs) + 0.05;
        let darker = own.min(theirs) + 0.05;
        lighter / darker
    }

    pub fn ink(self) -> &'static str {
        if self.luminance() > 0.179 {
            return "#000000";
        }
        "#FFFFFF"
    }
}

fn hue_of(channels: [f64; 3], highest: f64, spread: f64) -> f64 {
    if spread == 0.0 {
        return 0.0;
    }
    let [red, green, blue] = channels;
    if highest == red {
        let turn = (green - blue) / spread;
        return 60.0 * turn.rem_euclid(6.0);
    }
    if highest == green {
        let turn = (blue - red) / spread;
        return 60.0 * (turn + 2.0);
    }
    let turn = (red - green) / spread;
    60.0 * (turn + 4.0)
}

fn share_of(part: f64, whole: f64) -> f64 {
    if whole <= 0.0 {
        return 0.0;
    }
    part / whole
}

fn byte_of(part: f64) -> u8 {
    let scaled = part * 255.0;
    scaled.round().clamp(0.0, 255.0) as u8
}

fn linear_of(channel: u8) -> f64 {
    let part = f64::from(channel) / 255.0;
    if part <= 0.04045 {
        return part / 12.92;
    }
    let lifted = (part + 0.055) / 1.055;
    lifted.powf(2.4)
}

fn full_digits_of(digits: &str) -> Option<String> {
    let doubled = || digits.chars().flat_map(|digit| [digit, digit]);
    match digits.len() {
        3 => Some(doubled().chain("FF".chars()).collect()),
        4 => Some(doubled().collect()),
        6 => Some(format!("{digits}FF")),
        8 => Some(digits.to_string()),
        _ => None,
    }
}

fn channel_at(digits: &str, start: usize) -> Option<u8> {
    let pair = digits.get(start..start + 2)?;
    u8::from_str_radix(pair, 16).ok()
}

fn percent_of(share: f64) -> f64 {
    (share * 100.0).round()
}

fn area_style_of(color: Color) -> String {
    let hue = color.hue;
    format!(
        "background:linear-gradient(to top,rgb(0 0 0),rgb(0 0 0 / 0)),linear-gradient(to right,rgb(255 255 255),hsl({hue:.1} 100% 50%))"
    )
}

fn area_thumb_style_of(color: Color) -> String {
    let left = color.saturation * 100.0;
    let top = 100.0 - color.value * 100.0;
    let fill = color.with_alpha(1.0).css();
    format!("left:{left:.2}%;top:{top:.2}%;background-color:{fill}")
}

fn area_text_of(color: Color) -> String {
    let saturation = percent_of(color.saturation);
    let brightness = percent_of(color.value);
    format!("Saturation {saturation} percent, brightness {brightness} percent")
}

fn alpha_track_of(color: Color) -> String {
    let solid = color.with_alpha(1.0).css();
    let clear = color.with_alpha(0.0).css();
    format!("--track:linear-gradient(to right,{clear},{solid}),{CHECKER}")
}

fn swatch_style_of(color: Color) -> String {
    let fill = color.css();
    let ink = color.ink();
    format!("background:linear-gradient({fill},{fill}),{CHECKER};color:{ink}")
}

fn step_of(is_large: bool) -> f64 {
    if is_large {
        return LARGE_STEP;
    }
    FINE_STEP
}

fn placed_at(color: Color, x: f64, y: f64) -> Color {
    Color {
        saturation: x.clamp(0.0, 1.0),
        value: 1.0 - y.clamp(0.0, 1.0),
        ..color
    }
}

fn moved_by_key(color: Color, key: &str, is_large: bool) -> Option<Color> {
    let step = step_of(is_large);
    let x = color.saturation;
    let y = 1.0 - color.value;
    match key {
        "ArrowRight" => Some(placed_at(color, x + step, y)),
        "ArrowLeft" => Some(placed_at(color, x - step, y)),
        "ArrowUp" => Some(placed_at(color, x, y - step)),
        "ArrowDown" => Some(placed_at(color, x, y + step)),
        "Home" => Some(placed_at(color, 0.0, y)),
        "End" => Some(placed_at(color, 1.0, y)),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
}

impl ColorFormat {
    fn id(self) -> &'static str {
        match self {
            Self::Hex => "hex",
            Self::Rgb => "rgb",
            Self::Hsl => "hsl",
        }
    }

    fn of(id: &str) -> Self {
        match id {
            "rgb" => Self::Rgb,
            "hsl" => Self::Hsl,
            _ => Self::Hex,
        }
    }

    fn labels(self) -> &'static [&'static str] {
        match self {
            Self::Hex => &["Hex"],
            Self::Rgb => &["Red", "Green", "Blue"],
            Self::Hsl => &["Hue", "Saturation", "Lightness"],
        }
    }

    pub fn texts(self, color: Color) -> Vec<String> {
        match self {
            Self::Hex => vec![color.hex()],
            Self::Rgb => color.rgb().iter().map(u8::to_string).collect(),
            Self::Hsl => {
                let [hue, saturation, lightness] = color.hsl();
                let hue = hue.round();
                let saturation = percent_of(saturation);
                let lightness = percent_of(lightness);
                vec![
                    hue.to_string(),
                    saturation.to_string(),
                    lightness.to_string(),
                ]
            }
        }
    }

    fn changed(self, color: Color, index: usize, text: &str) -> Option<Color> {
        match self {
            Self::Hex => Color::parse(text),
            Self::Rgb => {
                let channel = text.trim().parse::<u8>().ok()?;
                let mut channels = color.rgb();
                let place = channels.get_mut(index)?;
                *place = channel;
                let [red, green, blue] = channels;
                Some(Color::from_rgb(red, green, blue).with_alpha(color.alpha))
            }
            Self::Hsl => {
                let number = text.trim().parse::<f64>().ok()?;
                let is_hue = index == 0;
                let highest = highest_of(is_hue);
                let is_in_range = (0.0..=highest).contains(&number);
                if !is_in_range {
                    return None;
                }
                let mut parts = color.hsl();
                let place = parts.get_mut(index)?;
                *place = part_of(is_hue, number);
                let [hue, saturation, lightness] = parts;
                Some(Color::from_hsl(hue, saturation, lightness).with_alpha(color.alpha))
            }
        }
    }
}

fn highest_of(is_hue: bool) -> f64 {
    if is_hue {
        return 360.0;
    }
    100.0
}

fn part_of(is_hue: bool, number: f64) -> f64 {
    if is_hue {
        return number;
    }
    number / 100.0
}

fn format_segments() -> Vec<Segment> {
    vec![
        Segment::new("hex", "Hex"),
        Segment::new("rgb", "RGB"),
        Segment::new("hsl", "HSL"),
    ]
}

fn is_same_paint(color: Color, text: &str) -> bool {
    Color::parse(text).is_some_and(|other| other.hex() == color.hex())
}

const CAPTURE: &str = r#"
const point = document.elementFromPoint(__X__, __Y__);
try {
  point?.closest('[data-slot="color-area"]')?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let with_x = CAPTURE.replace("__X__", &point.x.to_string());
    let with_y = with_x.replace("__Y__", &point.y.to_string());
    let script = with_y.replace("__POINTER__", &event.pointer_id().to_string());
    let _ = document::eval(&script);
}

#[component]
pub fn ColorArea(
    value: Color,
    on_value_change: EventHandler<Color>,
    #[props(into)] class: Option<String>,
) -> Element {
    let measured = use_measured_size();
    let mut is_held = use_signal(|| false);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[AREA, &caller_classes]);
    let place = move |event: &PointerEvent| {
        let Some(size) = measured.size() else {
            return;
        };
        let offset = event.element_coordinates();
        let x = offset.x / size.width;
        let y = offset.y / size.height;
        on_value_change.call(placed_at(value, x, y));
    };
    let press = move |event: PointerEvent| {
        let is_primary = event.trigger_button() == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        capture_pointer(&event);
        is_held.set(true);
        place(&event);
    };
    let follow = move |event: PointerEvent| {
        if is_held() {
            place(&event);
        }
    };
    let press_key = move |event: KeyboardEvent| {
        let is_large = event.modifiers().shift();
        let key = event.key().to_string();
        let Some(moved) = moved_by_key(value, &key, is_large) else {
            return;
        };
        event.prevent_default();
        on_value_change.call(moved);
    };
    let saturation = percent_of(value.saturation);
    rsx! {
        div {
            "data-slot": "color-area",
            role: "slider",
            tabindex: "0",
            aria_label: "Saturation and brightness",
            aria_valuemin: "0",
            aria_valuemax: "100",
            aria_valuenow: "{saturation}",
            aria_valuetext: area_text_of(value),
            class: classes,
            style: area_style_of(value),
            onresize: move |event| measured.measure(event),
            onpointerdown: press,
            onpointermove: follow,
            onpointerup: move |_| is_held.set(false),
            onpointercancel: move |_| is_held.set(false),
            onkeydown: press_key,
            span { class: AREA_THUMB, style: area_thumb_style_of(value) }
        }
    }
}

#[component]
pub fn HueSlider(value: Color, on_value_change: EventHandler<Color>) -> Element {
    let change = move |next: Vec<f64>| {
        let Some(hue) = next.first() else {
            return;
        };
        on_value_change.call(value.with_hue(*hue));
    };
    rsx! {
        div { style: HUE_TRACK,
            Slider {
                class: TRACK,
                value: vec![value.hue],
                max: 359.0,
                thumb_labels: vec!["Hue".to_string()],
                on_value_change: change,
            }
        }
    }
}

#[component]
pub fn AlphaSlider(value: Color, on_value_change: EventHandler<Color>) -> Element {
    let change = move |next: Vec<f64>| {
        let Some(percent) = next.first() else {
            return;
        };
        on_value_change.call(value.with_alpha(percent / 100.0));
    };
    rsx! {
        div { style: alpha_track_of(value),
            Slider {
                class: TRACK,
                value: vec![percent_of(value.alpha)],
                thumb_labels: vec!["Opacity".to_string()],
                on_value_change: change,
            }
        }
    }
}

#[component]
fn DraftField(label: &'static str, text: String, accept: Callback<String, bool>) -> Element {
    let mut draft = use_signal(|| None::<String>);
    let mut is_refused = use_signal(|| false);
    let shown = draft().unwrap_or(text);
    let mut settle = move || {
        draft.set(None);
        is_refused.set(false);
    };
    rsx! {
        Field { invalid: is_refused(), class: "min-w-0 flex-1 gap-1",
            FieldLabel { class: "text-muted-foreground truncate text-xs font-normal", "{label}" }
            Input {
                class: "tabular-nums",
                value: shown,
                autocomplete: "off",
                "spellcheck": "false",
                on_value_change: move |next: String| {
                    draft.set(Some(next.clone()));
                    let is_accepted = accept.call(next);
                    is_refused.set(!is_accepted);
                },
                onblur: move |_| settle(),
                onkeydown: move |event: KeyboardEvent| {
                    if event.key() == Key::Enter {
                        event.prevent_default();
                        settle();
                    }
                },
            }
        }
    }
}

#[component]
pub fn ColorFields(value: Color, on_value_change: EventHandler<Color>) -> Element {
    let mut format = use_signal(ColorFormat::default);
    let current = format();
    let texts = current.texts(value);
    let accept_at = move |index: usize| {
        Callback::new(move |text: String| {
            let Some(next) = current.changed(value, index, &text) else {
                return false;
            };
            on_value_change.call(next);
            true
        })
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            Segments {
                label: "Color format",
                value: current.id(),
                segments: format_segments(),
                on_value_change: move |id: String| format.set(ColorFormat::of(&id)),
            }
            div { class: "flex gap-2",
                for (index, (label, text)) in current.labels().iter().zip(texts).enumerate() {
                    DraftField {
                        key: "{label}",
                        label: *label,
                        text,
                        accept: accept_at(index),
                    }
                }
            }
        }
    }
}

#[component]
pub fn ColorSwatch(
    #[props(into)] color: String,
    is_selected: bool,
    on_pick: EventHandler<Color>,
    #[props(into)] label: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let Some(parsed) = Color::parse(&color) else {
        return rsx! {};
    };
    let caller_classes = class.unwrap_or_default();
    let accessible_label = label.unwrap_or(format!("Use {color}"));
    rsx! {
        button {
            r#type: "button",
            aria_label: accessible_label,
            aria_pressed: "{is_selected}",
            class: cn(&[SWATCH, &caller_classes]),
            style: swatch_style_of(parsed),
            onclick: move |_| on_pick.call(parsed),
            if is_selected {
                CheckIcon { class: "transition-[opacity,scale] duration-150 starting:scale-60 starting:opacity-0 motion-reduce:transition-none" }
            }
        }
    }
}

#[component]
pub fn ColorSwatches(
    colors: Vec<String>,
    value: Color,
    on_pick: EventHandler<Color>,
    #[props(into, default = "Swatches".to_string())] label: String,
) -> Element {
    rsx! {
        div { role: "group", aria_label: label, class: "flex flex-wrap gap-2",
            for color in colors {
                ColorSwatch {
                    key: "{color}",
                    is_selected: is_same_paint(value, &color),
                    color: color.clone(),
                    on_pick,
                }
            }
        }
    }
}

#[component]
pub fn ColorPicker(
    value: Color,
    on_value_change: EventHandler<Color>,
    #[props(default)] swatches: Vec<String>,
    #[props(default = true)] show_alpha: bool,
    #[props(default = true)] show_fields: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let has_swatches = !swatches.is_empty();
    let pick = move |picked: Color| on_value_change.call(picked);
    rsx! {
        div { "data-slot": "color-picker", class: cn(&[PICKER, &caller_classes]),
            ColorArea { value, on_value_change }
            div { class: "px-2",
                HueSlider { value, on_value_change }
                if show_alpha {
                    AlphaSlider { value, on_value_change }
                }
            }
            if show_fields {
                ColorFields { value, on_value_change }
            }
            if has_swatches {
                ColorSwatches { colors: swatches, value, on_pick: pick }
            }
        }
    }
}
