#![allow(dead_code, reason = "a screen uses only some of the parts")]

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CheckIcon;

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

fn share_in(element: &Element, event: &ev::PointerEvent) -> (f64, f64) {
    let bounds = element.get_bounding_client_rect();
    let x = f64::from(event.client_x()) - bounds.left();
    let y = f64::from(event.client_y()) - bounds.top();
    (x / bounds.width(), y / bounds.height())
}

#[component]
pub fn ColorArea(
    #[prop(into)] value: Signal<Color>,
    #[prop(into)] on_value_change: Callback<Color>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let area = NodeRef::<Div>::new();
    let is_held = StoredValue::new(false);
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[AREA, &caller_classes])
    };
    let place = move |event: &ev::PointerEvent| {
        let Some(area) = area.get_untracked() else {
            return;
        };
        let element: &Element = area.unchecked_ref();
        let (x, y) = share_in(element, event);
        on_value_change.run(placed_at(value.get_untracked(), x, y));
    };
    let press = move |event: ev::PointerEvent| {
        let is_primary = event.button() == 0;
        if !is_primary {
            return;
        }
        if let Some(area) = area.get_untracked() {
            let _ = area.set_pointer_capture(event.pointer_id());
        }
        is_held.set_value(true);
        place(&event);
    };
    let follow = move |event: ev::PointerEvent| {
        if is_held.get_value() {
            place(&event);
        }
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let is_large = event.shift_key();
        let current = value.get_untracked();
        let Some(moved) = moved_by_key(current, &event.key(), is_large) else {
            return;
        };
        event.prevent_default();
        on_value_change.run(moved);
    };
    let saturation = move || percent_of(value.get().saturation).to_string();
    view! {
        <div
            node_ref=area
            data-slot="color-area"
            role="slider"
            tabindex="0"
            aria-label="Saturation and brightness"
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow=saturation
            aria-valuetext=move || area_text_of(value.get())
            class=classes
            style=move || area_style_of(value.get())
            on:pointerdown=press
            on:pointermove=follow
            on:pointerup=move |_| is_held.set_value(false)
            on:pointercancel=move |_| is_held.set_value(false)
            on:keydown=press_key
        >
            <span class=AREA_THUMB style=move || area_thumb_style_of(value.get())></span>
        </div>
    }
}

#[component]
pub fn HueSlider(
    #[prop(into)] value: Signal<Color>,
    #[prop(into)] on_value_change: Callback<Color>,
) -> impl IntoView {
    let hues = Signal::derive(move || vec![value.get().hue]);
    let change = move |next: Vec<f64>| {
        let Some(hue) = next.first() else {
            return;
        };
        on_value_change.run(value.get_untracked().with_hue(*hue));
    };
    view! {
        <div style=HUE_TRACK>
            <Slider
                class=TRACK
                value=hues
                max=359.0
                thumb_labels=vec!["Hue".to_string()]
                on_value_change=change
            />
        </div>
    }
}

#[component]
pub fn AlphaSlider(
    #[prop(into)] value: Signal<Color>,
    #[prop(into)] on_value_change: Callback<Color>,
) -> impl IntoView {
    let percents = Signal::derive(move || vec![percent_of(value.get().alpha)]);
    let change = move |next: Vec<f64>| {
        let Some(percent) = next.first() else {
            return;
        };
        on_value_change.run(value.get_untracked().with_alpha(percent / 100.0));
    };
    view! {
        <div style=move || alpha_track_of(value.get())>
            <Slider
                class=TRACK
                value=percents
                thumb_labels=vec!["Opacity".to_string()]
                on_value_change=change
            />
        </div>
    }
}

#[component]
fn DraftField(
    label: &'static str,
    #[prop(into)] text: Signal<String>,
    accept: Callback<String, bool>,
) -> impl IntoView {
    let draft = RwSignal::new(None::<String>);
    let is_refused = RwSignal::new(false);
    let shown = Signal::derive(move || draft.get().unwrap_or_else(|| text.get()));
    let settle = move || {
        draft.set(None);
        is_refused.set(false);
    };
    let change = move |next: String| {
        draft.set(Some(next.clone()));
        let is_accepted = accept.run(next);
        is_refused.set(!is_accepted);
    };
    let press_key = move |event: ev::KeyboardEvent| {
        if event.key() == "Enter" {
            event.prevent_default();
            settle();
        }
    };
    view! {
        <Field invalid=is_refused class="min-w-0 flex-1 gap-1">
            <FieldLabel class="text-muted-foreground truncate text-xs font-normal">{label}</FieldLabel>
            <Input
                class="tabular-nums"
                value=shown
                attr:autocomplete="off"
                attr:spellcheck="false"
                on_value_change=change
                on:blur=move |_| settle()
                on:keydown=press_key
            />
        </Field>
    }
}

fn field_view(
    format: ColorFormat,
    index: usize,
    label: &'static str,
    value: Signal<Color>,
    on_value_change: Callback<Color>,
) -> impl IntoView {
    let text = Signal::derive(move || {
        let texts = format.texts(value.get());
        texts.get(index).cloned().unwrap_or_default()
    });
    let accept = Callback::new(move |text: String| {
        let Some(next) = format.changed(value.get_untracked(), index, &text) else {
            return false;
        };
        on_value_change.run(next);
        true
    });
    view! { <DraftField label=label text=text accept=accept /> }
}

#[component]
pub fn ColorFields(
    #[prop(into)] value: Signal<Color>,
    #[prop(into)] on_value_change: Callback<Color>,
) -> impl IntoView {
    let format = RwSignal::new(ColorFormat::default());
    let format_id = Signal::derive(move || format.get().id().to_string());
    let change_format = move |id: String| format.set(ColorFormat::of(&id));
    let fields = move || {
        let current = format.get();
        let labels = current.labels().iter().enumerate();
        labels
            .map(move |(index, label)| field_view(current, index, label, value, on_value_change))
            .collect_view()
    };
    view! {
        <div class="flex flex-col gap-2">
            <Segments
                label="Color format"
                value=format_id
                segments=format_segments()
                on_value_change=change_format
            />
            <div class="flex gap-2">{fields}</div>
        </div>
    }
}

#[component]
pub fn ColorSwatch(
    #[prop(into)] color: String,
    #[prop(into)] is_selected: Signal<bool>,
    #[prop(into)] on_pick: Callback<Color>,
    #[prop(into, optional)] label: Option<String>,
    #[prop(into, optional)] class: Option<String>,
) -> impl IntoView {
    let Some(parsed) = Color::parse(&color) else {
        return ().into_any();
    };
    let caller_classes = class.unwrap_or_default();
    let accessible_label = label.unwrap_or(format!("Use {color}"));
    view! {
        <button
            type="button"
            aria-label=accessible_label
            aria-pressed=move || is_selected.get().to_string()
            class=cn(&[SWATCH, &caller_classes])
            style=swatch_style_of(parsed)
            on:click=move |_| on_pick.run(parsed)
        >
            <Show when=move || is_selected.get()>
                <CheckIcon class="transition-[opacity,scale] duration-150 starting:scale-60 starting:opacity-0 motion-reduce:transition-none" />
            </Show>
        </button>
    }
    .into_any()
}

#[component]
pub fn ColorSwatches(
    #[prop(into)] colors: Signal<Vec<String>>,
    #[prop(into)] value: Signal<Color>,
    #[prop(into)] on_pick: Callback<Color>,
    #[prop(into, default = "Swatches".to_string())] label: String,
) -> impl IntoView {
    view! {
        <div role="group" aria-label=label class="flex flex-wrap gap-2">
            <For each=move || colors.get() key=|color| color.clone() let:color>
                {
                    let compared = color.clone();
                    let is_selected = Signal::derive(move || is_same_paint(value.get(), &compared));
                    view! { <ColorSwatch color=color is_selected=is_selected on_pick=on_pick /> }
                }
            </For>
        </div>
    }
}

#[component]
pub fn ColorPicker(
    #[prop(into)] value: Signal<Color>,
    #[prop(into)] on_value_change: Callback<Color>,
    #[prop(into, optional)] swatches: Signal<Vec<String>>,
    #[prop(into, default = Signal::stored(true))] show_alpha: Signal<bool>,
    #[prop(into, default = Signal::stored(true))] show_fields: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[PICKER, &caller_classes])
    };
    let has_swatches = move || swatches.with(|swatches| !swatches.is_empty());
    view! {
        <div data-slot="color-picker" class=classes>
            <ColorArea value=value on_value_change=on_value_change />
            <div class="px-2">
                <HueSlider value=value on_value_change=on_value_change />
                <Show when=move || show_alpha.get()>
                    <AlphaSlider value=value on_value_change=on_value_change />
                </Show>
            </div>
            <Show when=move || show_fields.get()>
                <ColorFields value=value on_value_change=on_value_change />
            </Show>
            <Show when=has_swatches>
                <ColorSwatches colors=swatches value=value on_pick=on_value_change />
            </Show>
        </div>
    }
}
