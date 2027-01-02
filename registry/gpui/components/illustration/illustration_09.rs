use gpui::{Bounds, PathBuilder, Role, canvas, point};
use ndekoui_gpui::look::Vars;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::lib::demonstration::prefixes_of;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::canvas::ellipse;
use super::parts::prompt_field::PromptField;
use super::parts::typing::key_hold_of;
use super::parts::use_scene_frames::{SceneFrame, use_scene_frames};
use super::parts::use_scene_play::use_scene_play;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyboardLayout {
    #[default]
    Qwerty,
    Azerty,
}

#[derive(Clone)]
struct LayoutPlan {
    rows: [&'static str; 3],
    indents: [usize; 3],
}

#[derive(Clone)]
struct KeyPlace {
    id: String,
    legend: String,
    start: usize,
    span: usize,
    row: usize,
    floor: (f64, f64),
}

#[derive(Clone, Debug, PartialEq)]
struct Beat {
    prompt_index: usize,
    typed: String,
    pressed: Option<String>,
    is_sent: bool,
    strike: usize,
}

const ENTER: &str = "enter";

const SPACE: &str = "space";

const COLUMN_COUNT: usize = 20;

/// The three rows of letters, and the row of the space bar.
const ROW_COUNT: usize = 4;

const LETTER_SPAN: usize = 2;

const SPACE_START: usize = 5;

const SPACE_SPAN: usize = 10;

const QWERTY: LayoutPlan = LayoutPlan {
    rows: ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
    indents: [0, 1, 2],
};

const AZERTY: LayoutPlan = LayoutPlan {
    rows: ["azertyuiop", "qsdfghjklm", "wxcvbn"],
    indents: [0, 0, 2],
};

const FLOOR_PAST_X: f64 = 0.06;

const FLOOR_PAST_Y: f64 = 0.12;

const REST_MS: u64 = 1800;

const ENTER_MS: u64 = 150;

const SENT_MS: u64 = 420;

const KEY_DOWN_MS: u64 = 90;

const KEY_UP_MS: f64 = 95.0;

const TYPING_SEED: f64 = 5.0;

/// The keyboard seen from the front, leaning back by `LEAN` and drawn flat.
#[derive(Clone, Copy)]
struct Board {
    width: f64,
}

const LEAN: f64 = 36.0;

/// The distance of the eye, in pixels.
const EYE: f64 = 900.0;

const KEY_GAP: f64 = 3.0;

const KEY_LIFT: f64 = 5.0;

/// How far down the screen a pressed key goes.
const PRESSED_DROP: Pixels = px(2.35);

struct Flat {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

impl Board {
    fn row_height(self) -> f64 {
        self.width / 10.0 - 2.7
    }

    fn height(self) -> f64 {
        let rows = ROW_COUNT as f64;
        let gaps = (rows - 1.0) * KEY_GAP;
        self.row_height() * rows + gaps
    }

    fn column_width(self) -> f64 {
        let columns = COLUMN_COUNT as f64;
        let gaps = (columns - 1.0) * KEY_GAP;
        (self.width - gaps) / columns
    }

    /// Rows further away are smaller, and every row is squashed by the lean.
    fn flat_key(self, place: &KeyPlace) -> Flat {
        let lean = LEAN.to_radians();
        let step = self.column_width() + KEY_GAP;
        let left = place.start as f64 * step;
        let width = place.span as f64 * step - KEY_GAP;
        let row_step = self.row_height() + KEY_GAP;
        let row_top = place.row as f64 * row_step;
        let row_middle = row_top + self.row_height() / 2.0;
        let from_middle = row_middle - self.height() / 2.0;
        let down = from_middle * lean.cos() - KEY_LIFT * lean.sin();
        let towards_eye = from_middle * lean.sin() + KEY_LIFT * lean.cos();
        let scale = EYE / (EYE - towards_eye);
        let height = self.row_height() * lean.cos() * scale;
        let middle = self.height() / 2.0 + down * scale;
        let half_board = self.width / 2.0;
        Flat {
            left: half_board + (left - half_board) * scale,
            top: middle - height / 2.0,
            width: width * scale,
            height,
        }
    }

    fn flat_floor(self) -> Flat {
        let width = self.width * (1.0 + FLOOR_PAST_X * 2.0);
        let whole_height = self.height() * (1.0 + FLOOR_PAST_Y * 2.0);
        let height = whole_height * LEAN.to_radians().cos();
        Flat {
            left: (self.width - width) / 2.0,
            top: (self.height() - height) / 2.0,
            width,
            height,
        }
    }
}

fn board_in(vars: &Vars) -> Board {
    let width = f64::from(vars.cqw(100.0));
    Board { width }
}

fn placed(look: Look, flat: Flat) -> Look {
    look.left(px(flat.left as f32))
        .top(px(flat.top as f32))
        .w(px(flat.width as f32))
        .h(px(flat.height as f32))
}

const RIPPLE_MS: f64 = 950.0;

/// The width of a whole ring, as a share of the floor.
const RIPPLE_WIDTH: f32 = 0.58;

const RIPPLE_START: f32 = 0.08;

/// A ring that leaves a key. `spot` is in shares of the floor.
#[derive(Clone, Copy, PartialEq)]
struct Ripple {
    spot: (f64, f64),
    started_at: f64,
}

fn paint_ripple(ripple: Ripple, now: f64, bounds: Bounds<Pixels>, window: &mut Window) {
    let passed = (now - ripple.started_at) / RIPPLE_MS;
    let eased = Curve::OutStrong.ease(passed.clamp(0.0, 1.0) as f32);
    let scale = RIPPLE_START + (1.0 - RIPPLE_START) * eased;
    let opacity = 0.8 * (1.0 - eased);
    let (left, top) = ripple.spot;
    let across = f32::from(bounds.size.width) * RIPPLE_WIDTH / 2.0 * scale;
    let down = across * LEAN.to_radians().cos() as f32;
    let center = point(
        bounds.left() + bounds.size.width * left as f32,
        bounds.top() + bounds.size.height * top as f32,
    );
    let primary = theme().primary;
    if let Some(disc) = ellipse(PathBuilder::fill(), center, across, down) {
        window.paint_path(disc, primary.opacity(0.06 * opacity));
    }
    if let Some(ring) = ellipse(PathBuilder::stroke(px(1.5)), center, across, down) {
        window.paint_path(ring, primary.opacity(0.4 * opacity));
    }
}

fn is_spreading(ripple: &Ripple, now: f64) -> bool {
    now - ripple.started_at < RIPPLE_MS
}

fn ripples_canvas(ripples: Vec<Ripple>) -> impl IntoElement {
    let paint = move |bounds, (), window: &mut Window, _: &mut App| {
        let now = now_ms();
        for ripple in &ripples {
            paint_ripple(*ripple, now, bounds, window);
        }
    };
    canvas(|_, _, _| (), paint).absolute().inset_0()
}

fn keycap_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .absolute()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_size(px(10.0))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::MOVE | Moves::COLORS, 100, Curve::OutStrong)
        .when_data("pressed=true", |look| {
            look.text_color(theme().primary_foreground)
                .translate_y(PRESSED_DROP)
        })
}

fn keycap_fill_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .inset_0()
        .rounded_inherit()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::OutStrong)
        .when_data("pressed=true", |look| look.opacity(1.0))
}

fn plan_of(layout: KeyboardLayout) -> &'static LayoutPlan {
    match layout {
        KeyboardLayout::Qwerty => &QWERTY,
        KeyboardLayout::Azerty => &AZERTY,
    }
}

fn name_of(layout: KeyboardLayout) -> &'static str {
    match layout {
        KeyboardLayout::Qwerty => "QWERTY",
        KeyboardLayout::Azerty => "AZERTY",
    }
}

fn value_of(layout: KeyboardLayout) -> String {
    let name = name_of(layout);
    name.to_lowercase()
}

fn layout_of(value: &str) -> KeyboardLayout {
    if value == "azerty" {
        return KeyboardLayout::Azerty;
    }
    KeyboardLayout::Qwerty
}

fn floor_spot_of(start: usize, span: usize, row: usize, row_count: usize) -> (f64, f64) {
    let half_span = span as f64 / 2.0;
    let middle = start as f64 + half_span;
    let across = middle / COLUMN_COUNT as f64;
    let row_middle = row as f64 + 0.5;
    let down = row_middle / row_count as f64;
    let floor_width = 1.0 + FLOOR_PAST_X * 2.0;
    let floor_height = 1.0 + FLOOR_PAST_Y * 2.0;
    let left = (FLOOR_PAST_X + across) / floor_width;
    let top = (FLOOR_PAST_Y + down) / floor_height;
    (left, top)
}

fn key_place_of(
    id: &str,
    legend: &str,
    start: usize,
    span: usize,
    row: usize,
    row_count: usize,
) -> KeyPlace {
    let floor = floor_spot_of(start, span, row, row_count);
    KeyPlace {
        id: id.to_string(),
        legend: legend.to_string(),
        start,
        span,
        row,
        floor,
    }
}

fn keys_of(layout: KeyboardLayout) -> Vec<KeyPlace> {
    let plan = plan_of(layout);
    let row_count = ROW_COUNT;
    let last_row = plan.rows.len() - 1;
    let mut keys = Vec::new();
    for (row, letters) in plan.rows.iter().enumerate() {
        let indent = plan.indents[row];
        for (index, letter) in letters.chars().enumerate() {
            let start = indent + index * LETTER_SPAN;
            let id = letter.to_string();
            let legend = letter.to_ascii_uppercase().to_string();
            keys.push(key_place_of(
                &id,
                &legend,
                start,
                LETTER_SPAN,
                row,
                row_count,
            ));
        }
    }
    let last_letters = plan.rows[last_row].len();
    let enter_start = plan.indents[last_row] + last_letters * LETTER_SPAN;
    let enter_span = COLUMN_COUNT - enter_start;
    keys.push(key_place_of(
        ENTER,
        "Enter",
        enter_start,
        enter_span,
        last_row,
        row_count,
    ));
    let space_row = plan.rows.len();
    keys.push(key_place_of(
        SPACE,
        "",
        SPACE_START,
        SPACE_SPAN,
        space_row,
        row_count,
    ));
    keys
}

fn key_of(character: char) -> Option<String> {
    if character == ' ' {
        return Some(SPACE.to_string());
    }
    let lowered = character.to_ascii_lowercase();
    let is_letter = lowered.is_ascii_lowercase();
    if is_letter {
        return Some(lowered.to_string());
    }
    None
}

fn beats_of(prompts: &[&str]) -> Vec<SceneFrame<Beat>> {
    let first = prompts.first().copied().unwrap_or_default();
    let mut strike = 0;
    let mut leaving = Beat {
        prompt_index: 0,
        typed: first.to_string(),
        pressed: None,
        is_sent: false,
        strike,
    };
    let mut beats = vec![SceneFrame {
        state: leaving.clone(),
        hold_ms: REST_MS,
    }];
    for offset in 1..=prompts.len() {
        let prompt_index = offset % prompts.len();
        let prompt = prompts[prompt_index];
        let characters: Vec<char> = prompt.chars().collect();
        strike += 1;
        let entering = Beat {
            pressed: Some(ENTER.to_string()),
            strike,
            ..leaving.clone()
        };
        beats.push(SceneFrame {
            state: entering,
            hold_ms: ENTER_MS,
        });
        let sent = Beat {
            is_sent: true,
            strike,
            ..leaving
        };
        beats.push(SceneFrame {
            state: sent,
            hold_ms: SENT_MS,
        });
        for (index, typed) in prefixes_of(prompt).into_iter().enumerate() {
            let pressed = key_of(characters[index]);
            strike += 1;
            let up = Beat {
                prompt_index,
                typed,
                pressed: None,
                is_sent: false,
                strike,
            };
            let up_hold_ms = key_hold_of(index, KEY_UP_MS, TYPING_SEED);
            let down = Beat {
                pressed,
                ..up.clone()
            };
            beats.push(SceneFrame {
                state: down,
                hold_ms: KEY_DOWN_MS,
            });
            beats.push(SceneFrame {
                state: up,
                hold_ms: up_hold_ms,
            });
        }
        leaving = Beat {
            prompt_index,
            typed: prompt.to_string(),
            pressed: None,
            is_sent: false,
            strike,
        };
        beats.push(SceneFrame {
            state: leaving.clone(),
            hold_ms: REST_MS,
        });
    }
    if beats.len() > 1 {
        beats.pop();
    }
    beats
}

fn label_of(prompt: &str, layout: KeyboardLayout) -> String {
    let name = name_of(layout);
    format!("A prompt types itself on a {name} keyboard: {prompt}")
}

fn ripple_spot_of(layout: KeyboardLayout, pressed: Option<&str>) -> Option<(f64, f64)> {
    let pressed = pressed?;
    let keys = keys_of(layout);
    let key = keys.into_iter().find(|key| key.id == pressed)?;
    Some(key.floor)
}

fn floor_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.06))
        .absolute()
        .overflow_hidden()
        .rounded(theme().radius_2xl)
        .using(|look, vars| placed(look, board_in(vars).flat_floor()))
}

struct Keycap {
    key: Key,
    place: KeyPlace,
    is_pressed: bool,
}

component!(Keycap);

impl Keycap {
    #[track_caller]
    pub fn new(place: KeyPlace) -> Self {
        Self {
            key: Key::here(),
            place,
            is_pressed: false,
        }
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }
}

impl RenderOnce for Keycap {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            place, is_pressed, ..
        } = self;

        let legend = place.legend.clone();
        let look =
            keycap_look().using(move |look, vars| placed(look, board_in(vars).flat_key(&place)));
        div()
            .look(look)
            .data("pressed=true", is_pressed)
            .child(
                div()
                    .look(keycap_fill_look())
                    .data("pressed=true", is_pressed),
            )
            .child(div().look(Look::new().relative()).child(legend))
    }
}

struct PromptKeyboard {
    key: Key,
    prompts: &'static [&'static str],
    layout: KeyboardLayout,
    look: Option<Look>,
}

component!(PromptKeyboard);

#[allow(dead_code)]
impl PromptKeyboard {
    #[track_caller]
    pub fn new(prompts: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            prompts,
            layout: Default::default(),
            look: None,
        }
    }

    pub fn layout(mut self, layout: KeyboardLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for PromptKeyboard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            prompts,
            layout,
            look,
            ..
        } = self;

        let play = use_scene_play(window, cx);
        let frames = use_hook(window, cx, || beats_of(prompts));
        let beat = use_scene_frames(window, cx, &frames, play.is_playing, play.is_still);
        let rippled = use_hook(window, cx, || {
            CopyValue::new(None::<(usize, Option<(f64, f64)>)>)
        });
        let spot = ripple_spot_of(layout, beat.pressed.as_deref());
        let ripple_at = Some((beat.strike, spot));
        let ripples = use_hook(window, cx, || CopyValue::new(Vec::<Ripple>::new()));
        let now = now_ms();
        let is_new_ripple = *rippled.peek() != ripple_at;
        if is_new_ripple {
            rippled.set(ripple_at);
        }
        let mut spreading = ripples.cloned();
        spreading.retain(|ripple| is_spreading(ripple, now));
        let struck = spot.filter(|_| is_new_ripple);
        if let Some(spot) = struck {
            spreading.push(Ripple {
                spot,
                started_at: now,
            });
        }
        let has_ripples = !spreading.is_empty();
        if has_ripples {
            window.request_animation_frame();
        }
        ripples.set(spreading.clone());
        let is_sending = beat.pressed.as_deref() == Some(ENTER);
        let is_typing = !beat.is_sent;
        let prompt = prompts.get(beat.prompt_index).copied().unwrap_or_default();
        let keys = keys_of(layout);
        let caller_look = look.unwrap_or_default();
        let root_look = cn([
            Look::new()
                .flex()
                .w_full()
                .max_w(rems(26.0))
                .flex_col()
                .gap_2(),
            caller_look,
        ]);
        div()
            .look(root_look)
            .role(Role::Image)
            .aria_label(label_of(prompt, layout))
            .child(
                PromptField::new()
                    .typed(beat.typed.clone())
                    .is_typing(is_typing)
                    .is_sending(is_sending)
                    .is_sent(beat.is_sent)
                    .line_key(beat.prompt_index),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .container()
                            .overflow_hidden()
                            .px(relative(0.1))
                            .py_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().using(|look, vars| {
                                let height = board_in(vars).height();
                                look.h(px(height as f32))
                            }))
                            .child(div().look(floor_look()).child(ripples_canvas(spreading)))
                            .children(keys.into_iter().map(|place| {
                                let is_pressed = beat.pressed.as_deref() == Some(place.id.as_str());
                                Keycap::new(place.clone())
                                    .key(place.id.clone())
                                    .is_pressed(is_pressed)
                            })),
                    ),
            )
            .child(play.probe())
    }
}

const PROMPTS: [&str; 3] = [
    "Draft the launch notes",
    "Plan the data migration",
    "Summarise this thread",
];

fn layouts() -> Vec<Segment> {
    vec![
        Segment::new("qwerty", "QWERTY"),
        Segment::new("azerty", "AZERTY"),
    ]
}

pub struct Illustration09 {
    key: Key,
}

component!(Illustration09);
ndekoui_gpui::default_new!(Illustration09);

#[allow(dead_code)]
impl Illustration09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Illustration09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layout = use_signal(window, cx, || KeyboardLayout::Qwerty);
        let current = layout();
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(26.0))
                    .flex_col()
                    .items_center()
                    .gap_3(),
            )
            .child(PromptKeyboard::new(&PROMPTS).layout(current))
            .child(
                Segments::new()
                    .look(Look::new().w(rems(11.0)))
                    .value(value_of(current))
                    .segments(layouts())
                    .on_value_change(move |value: String| layout.set(layout_of(&value)))
                    .label("Keyboard layout"),
            )
    }
}
