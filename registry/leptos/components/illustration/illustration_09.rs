use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::web_sys;
use ndekoui_leptos::cn;

use super::parts::geometry::percent_of;
use super::parts::prompt_field::PromptField;
use super::parts::typing::key_hold_of;
use super::parts::use_scene_animations::{animate, elements_in};
use super::parts::use_scene_frames::{SceneFrame, use_scene_frames};
use super::parts::use_scene_play::use_scene_play;
use crate::components::lib::demonstration::prefixes_of;
use crate::components::ui::segments::{Segment, Segments};

/// The keyboard the scene types on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyboardLayout {
    #[default]
    Qwerty,
    Azerty,
}

/// The letters of each row, left to right, and how many grid columns
/// each row starts in from the left. A letter key is two columns wide.
struct LayoutPlan {
    rows: [&'static str; 3],
    indents: [usize; 3],
}

/// A key of the keyboard: its place in the grid, and where a ripple
/// starts under it, on the floor.
#[derive(Clone, Debug, PartialEq)]
struct KeyPlace {
    id: String,
    legend: String,
    style: String,
    floor_left: String,
    floor_top: String,
}

/// One frame of the scene. `strike` counts the key presses of the round,
/// so each one starts its own ripple.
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

/// The floor reaches past the keyboard on every side, by these shares of
/// its width and of its height.
const FLOOR_PAST_X: f64 = 0.06;

const FLOOR_PAST_Y: f64 = 0.12;

/// A letter key is as tall as it is wide: a row is a tenth of the width,
/// less most of the 3px gap between two keys.
const KEY_GRID: &str = "grid-template-columns:repeat(20, minmax(0, 1fr));grid-auto-rows:calc(10cqw - 2.7px);gap:3px;transform-style:preserve-3d";

const TILT: &str = "transform:rotateX(36deg);transform-style:preserve-3d";

const REST_MS: u64 = 1800;

const ENTER_MS: u64 = 150;

const SENT_MS: u64 = 420;

const KEY_DOWN_MS: u64 = 90;

const KEY_UP_MS: f64 = 95.0;

const TYPING_SEED: f64 = 5.0;

/// Enough rings for a new one at every key while the earlier ones are
/// still spreading.
const RIPPLE_COUNT: usize = 6;

const RIPPLE_KEYFRAMES: &str =
    r#"[{"transform":"scale(0.08)","opacity":0.8},{"transform":"scale(1)","opacity":0}]"#;

const RIPPLE_TIMING: &str = r#"{"duration":950,"easing":"cubic-bezier(0.23, 1, 0.32, 1)"}"#;

const RIPPLE_CLASS: &str = "bg-primary/[0.06] ring-primary/40 absolute aspect-square w-[58%] -translate-x-1/2 -translate-y-1/2 rounded-full opacity-0 ring-[1.5px]";

const KEYCAP_CLASS: &str = "keycap-3d text-muted-foreground data-[pressed=true]:text-primary-foreground relative flex [transform:translateZ(5px)] items-center justify-center rounded-md text-[10px] leading-none font-medium transition-[transform,color] duration-100 ease-(--ease-out-strong) data-[pressed=true]:[transform:translateZ(1px)]";

const KEYCAP_FILL_CLASS: &str = "bg-primary absolute inset-0 rounded-[inherit] opacity-0 transition-opacity duration-150 ease-(--ease-out-strong) data-[pressed=true]:opacity-100";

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

/// Where a ripple starts under a key: the middle of the key, on the
/// floor that reaches past the keyboard.
fn floor_spot_of(start: usize, span: usize, row: usize, row_count: usize) -> (String, String) {
    let half_span = span as f64 / 2.0;
    let middle = start as f64 + half_span;
    let across = middle / COLUMN_COUNT as f64;
    let row_middle = row as f64 + 0.5;
    let down = row_middle / row_count as f64;
    let floor_width = 1.0 + FLOOR_PAST_X * 2.0;
    let floor_height = 1.0 + FLOOR_PAST_Y * 2.0;
    let left = (FLOOR_PAST_X + across) / floor_width;
    let top = (FLOOR_PAST_Y + down) / floor_height;
    (percent_of(left), percent_of(top))
}

fn key_place_of(
    id: &str,
    legend: &str,
    start: usize,
    span: usize,
    row: usize,
    row_count: usize,
) -> KeyPlace {
    let first_column = start + 1;
    let grid_row = row + 1;
    let (floor_left, floor_top) = floor_spot_of(start, span, row, row_count);
    KeyPlace {
        id: id.to_string(),
        legend: legend.to_string(),
        style: format!("grid-column:{first_column} / span {span};grid-row:{grid_row}"),
        floor_left,
        floor_top,
    }
}

/// The letter rows, an Enter key that fills the end of the last one, and
/// a space bar under them.
fn keys_of(layout: KeyboardLayout) -> Vec<KeyPlace> {
    let plan = plan_of(layout);
    let row_count = plan.rows.len() + 1;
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

/// The key a character is typed with. A character the keyboard does not
/// draw is typed without a key going down.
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

/// The book opens on the first prompt, typed. Each next prompt starts
/// with Enter going down and the line leaving, then its keys go down and
/// up one by one. The round ends just before the first prompt is whole
/// again, so the loop closes on its first frame.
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

/// The place under the key held down, as `left` and `top`, if a key the
/// keyboard draws is down.
fn ripple_spot_of(layout: KeyboardLayout, pressed: Option<&str>) -> Option<(String, String)> {
    let pressed = pressed?;
    let keys = keys_of(layout);
    let key = keys.into_iter().find(|key| key.id == pressed)?;
    Some((key.floor_left, key.floor_top))
}

fn floor_inset() -> String {
    let inline = percent_of(-FLOOR_PAST_X);
    let block = percent_of(-FLOOR_PAST_Y);
    format!("inset-inline:{inline};inset-block:{block}")
}

/// Starts ring `strike` of the floor at `spot`, as a ripple under a key.
fn ripple(floor: &web_sys::Element, strike: usize, spot: &(String, String)) {
    let rings = elements_in(floor, "[data-ripple]");
    let index = strike % RIPPLE_COUNT;
    let Some(ring) = rings.get(index) else {
        return;
    };
    let (left, top) = spot;
    let place = format!("left:{left};top:{top}");
    let _ = ring.set_attribute("style", &place);
    let _ = animate(ring, RIPPLE_KEYFRAMES, RIPPLE_TIMING, false);
}

#[component]
fn Keycap(place: KeyPlace, #[prop(into)] is_pressed: Signal<bool>) -> impl IntoView {
    let pressed = move || is_pressed.get().to_string();
    // The space bar has no legend: an empty text would print a blank.
    let has_legend = !place.legend.is_empty();
    let legend = has_legend.then_some(place.legend);
    view! {
        <span data-pressed=pressed style=place.style class=KEYCAP_CLASS>
            <span data-pressed=pressed class=KEYCAP_FILL_CLASS></span>
            <span class="relative">{legend}</span>
        </span>
    }
}

/// A prompt types itself on a tilted keyboard: each key goes down as its
/// letter lands in the field, and a ripple spreads on the floor under it.
/// Enter sends the line and the next prompt starts. It holds off screen
/// and in a hidden tab, and rests on the first prompt under reduced
/// motion.
#[component]
fn PromptKeyboard(
    /// The prompts the scene types in turn. Letters and spaces press their
    /// keys.
    prompts: &'static [&'static str],
    #[prop(into, optional)] layout: Signal<KeyboardLayout>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let play = use_scene_play::<Div>();
    let floor = NodeRef::<Span>::new();
    let beat = use_scene_frames(beats_of(prompts), play.is_playing, play.is_still);
    let pressed = Memo::new(move |_| beat.get().pressed);
    let ripple_at = Memo::new(move |_| {
        let shown = beat.get();
        let spot = ripple_spot_of(layout.get(), shown.pressed.as_deref());
        (shown.strike, spot)
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let (strike, spot) = ripple_at.get();
        let Some(floor) = floor.get() else {
            return;
        };
        let Some(spot) = spot else {
            return;
        };
        ripple(&floor, strike, &spot);
    });
    let typed = Signal::derive(move || beat.get().typed);
    let is_sent = Signal::derive(move || beat.get().is_sent);
    let is_typing = Signal::derive(move || !is_sent.get());
    let is_sending = Signal::derive(move || pressed.get().as_deref() == Some(ENTER));
    let line_key = Signal::derive(move || beat.get().prompt_index);
    let label = move || {
        let index = beat.get().prompt_index;
        let prompt = prompts.get(index).copied().unwrap_or_default();
        label_of(prompt, layout.get())
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["flex w-full max-w-[26rem] flex-col gap-2", &caller_class])
    };
    let rings = (0..RIPPLE_COUNT)
        .map(|_| view! { <span data-ripple="" class=RIPPLE_CLASS></span> })
        .collect_view();
    let keys = move || {
        keys_of(layout.get())
            .into_iter()
            .map(|place| {
                let id = place.id.clone();
                let is_pressed =
                    Signal::derive(move || pressed.get().as_deref() == Some(id.as_str()));
                view! { <Keycap place=place is_pressed=is_pressed /> }
            })
            .collect_view()
    };
    view! {
        <div node_ref=play.node_ref role="img" aria-label=label class=root_class>
            <PromptField
                typed=typed
                is_typing=is_typing
                is_sending=is_sending
                is_sent=is_sent
                line_key=line_key
            />
            <div style="perspective:900px" class="@container overflow-hidden px-[10%] py-3">
                <div style=TILT class="relative">
                    <span
                        node_ref=floor
                        style=floor_inset()
                        class="bg-primary/[0.06] absolute overflow-hidden rounded-2xl"
                    >
                        {rings}
                    </span>
                    <div style=KEY_GRID class="relative grid">
                        {keys}
                    </div>
                </div>
            </div>
        </div>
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

/// A prompt typing itself on a keyboard, with a choice of layout.
#[component]
pub fn Illustration09() -> impl IntoView {
    let layout = RwSignal::new(KeyboardLayout::Qwerty);
    let value = Signal::derive(move || value_of(layout.get()));
    let change_layout = Callback::new(move |value: String| layout.set(layout_of(&value)));
    view! {
        <div class="flex w-full max-w-[26rem] flex-col items-center gap-3">
            <PromptKeyboard prompts=&PROMPTS layout=layout />
            <Segments
                value=value
                segments=layouts()
                on_value_change=change_layout
                label="Keyboard layout"
                class="w-44"
            />
        </div>
    }
}
