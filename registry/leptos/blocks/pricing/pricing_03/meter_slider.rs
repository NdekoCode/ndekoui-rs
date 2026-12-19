use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_leptos::number_field::{NumberField, NumberFieldChangeReason, NumberFieldInput};
use ndekoui_leptos::number_format::{NumberFormatOptions, NumberLocale};

use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::slider::{Slider, SliderThumbValue};

use super::data::Range;
use super::pricing_model::{Tick, format_count};

/// Below this share of the track between two ticks their names would
/// touch: the marks stay, the names go.
const MIN_NAME_GAP: f64 = 0.16;

/// Two names written towards each other need the room of both.
const MIN_FACING_GAP: f64 = 0.34;

/// A tick past this share of the track writes its name on its left, so the
/// name never leaves the block.
const NAME_ON_LEFT_FROM: f64 = 0.78;

/// Seats and hours are whole: a typed 12.5 rounds to 13 instead of reaching
/// the estimate.
const WHOLE_NUMBERS: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const INPUT_LOOK: &str = "h-8 w-16 px-2.5 text-end tabular-nums";

const ANCHOR: &str =
    "absolute top-0 left-0 w-0 transition-transform duration-300 ease-(--ease-out-strong)";

const NAME: &str = "text-muted-foreground absolute top-2 text-xs whitespace-nowrap";

/// A tick as the row draws it: where it stands and whether its name fits.
#[derive(Clone, Debug, PartialEq)]
struct TickMark {
    key: String,
    name: &'static str,
    share: f64,
    shows_name: bool,
}

fn amount_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn share_of(value: f64, range: Range) -> f64 {
    let span = range.max - range.min;
    let offset = value - range.min;
    offset / span
}

/// The anchor has no width and moves by a share of the row, so it glides
/// with a transform and never widens the page.
fn anchor_style_of(share: f64) -> String {
    let percent = share * 100.0;
    format!("transform:translateX({percent}cqw)")
}

fn is_name_on_left(share: f64) -> bool {
    share >= NAME_ON_LEFT_FROM
}

fn name_side_of(share: f64) -> &'static str {
    if is_name_on_left(share) {
        return "end-1.5";
    }
    "start-1.5"
}

/// True when two neighbouring ticks have room for both names, wherever each
/// name is written.
fn is_clear_between(first: Option<&Tick>, second: Option<&Tick>, range: Range) -> bool {
    let (Some(first), Some(second)) = (first, second) else {
        return true;
    };
    let first_share = share_of(first.value, range);
    let second_share = share_of(second.value, range);
    let gap = second_share - first_share;
    let is_first_on_right = !is_name_on_left(first_share);
    let is_second_on_left = is_name_on_left(second_share);
    let is_facing = is_first_on_right && is_second_on_left;
    if is_facing {
        return gap >= MIN_FACING_GAP;
    }
    gap >= MIN_NAME_GAP
}

fn tick_before(ticks: &[Tick], index: usize) -> Option<&Tick> {
    let previous = index.checked_sub(1)?;
    ticks.get(previous)
}

fn has_room_for_name(ticks: &[Tick], index: usize, range: Range) -> bool {
    let tick = ticks.get(index);
    let before = tick_before(ticks, index);
    let after = ticks.get(index + 1);
    let is_clear_before = is_clear_between(before, tick, range);
    let is_clear_after = is_clear_between(tick, after, range);
    is_clear_before && is_clear_after
}

fn marks_of(ticks: &[Tick], range: Range) -> Vec<TickMark> {
    let mut marks = Vec::new();
    for (index, tick) in ticks.iter().enumerate() {
        let share = share_of(tick.value, range);
        let shows_name = has_room_for_name(ticks, index, range);
        let mark = TickMark {
            key: tick.key.clone(),
            name: tick.plan.name,
            share,
            shows_name,
        };
        marks.push(mark);
    }
    marks
}

/// The mark a row draws: the latest while its key is on the track, the last
/// one while it leaves.
fn shown_mark_of(
    marks: &[TickMark],
    key: &str,
    last: Option<&TickMark>,
    first: &TickMark,
) -> TickMark {
    let current = marks.iter().find(|mark| mark.key == key);
    if let Some(current) = current {
        return current.clone();
    }
    let kept = last.unwrap_or(first);
    kept.clone()
}

/// One tick: its anchor glides along the row, and the mark inside fades in
/// and out.
#[component]
fn TickAnchor(
    mark_key: String,
    first: TickMark,
    presence: PresenceRow,
    marks: Signal<Vec<TickMark>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let shown = Memo::new(move |last: Option<&TickMark>| {
        marks.with(|marks| shown_mark_of(marks, &mark_key, last, &first))
    });
    let style = move || shown.with(|mark| anchor_style_of(mark.share));
    let name = move || {
        let mark = shown.get();
        let side = name_side_of(mark.share);
        let classes = cn(&[NAME, side]);
        let plan_name = mark.name;
        mark.shows_name
            .then(|| view! { <span class=classes>{plan_name}</span> })
    };
    view! {
        <span style=style class=ANCHOR>
            <span
                class="absolute top-0 left-0"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <span class="bg-foreground/30 absolute top-0 left-0 h-2 w-px -translate-x-1/2"></span>
                {name}
            </span>
        </span>
    }
}

/// Marks under the track where the plan that fits changes, named with the
/// plan they lead to.
#[component]
fn TickRow(ticks: Signal<Vec<Tick>>, range: Range) -> impl IntoView {
    let marks = Signal::derive(move || ticks.with(|ticks| marks_of(ticks, range)));
    let list = use_presence_list(
        marks,
        |mark: &TickMark| mark.key.clone(),
        PresenceMode::Sync,
    );
    view! {
        <div aria-hidden="true" class="@container relative -mt-1 h-6">
            <For each=move || list.rows() key=|row| row.key.clone() let:row>
                <TickAnchor
                    mark_key=row.key
                    first=row.item
                    presence=row.presence
                    marks=marks
                />
            </For>
        </div>
    }
}

/// One number set three ways: dragged or keyed on the slider, or typed in
/// the field beside its label.
#[component]
pub fn MeterSlider(
    /// The id of the typed field, so its label names it.
    id: String,
    label: &'static str,
    /// What the typed number counts, written after the field.
    unit: &'static str,
    range: Range,
    #[prop(into)] value: Signal<f64>,
    #[prop(into)] ticks: Signal<Vec<Tick>>,
    /// What the thumb says to a screen reader, for example "14 seats, Team
    /// fits".
    value_text_of: Callback<f64, String>,
    on_value_change: Callback<f64>,
) -> impl IntoView {
    let label_for = id.clone();
    let slider_value = Signal::derive(move || vec![value.get()]);
    let thumb_labels = vec![label.to_string()];
    let input_class = cn(&[CONTROL_RECIPE, INPUT_LOOK]);
    let change_from_slider = move |next: Vec<f64>| {
        let amount = amount_of(&next);
        on_value_change.run(amount);
    };
    let change_from_field = move |(next, _reason): (Option<f64>, NumberFieldChangeReason)| {
        let Some(next) = next else {
            return;
        };
        on_value_change.run(next);
    };
    let spoken_value_of =
        move |(_formatted, next, _index): (String, f64, usize)| value_text_of.run(next);
    let draw_bubble = move |_index: usize| {
        let bubble = move || format_count(value.get());
        view! { <SliderThumbValue>{bubble}</SliderThumbValue> }.into_any()
    };
    view! {
        <div class="flex flex-col gap-1.5">
            <div class="flex items-center justify-between gap-3">
                <label for=label_for class="text-[13px] font-medium text-pretty">
                    {label}
                </label>
                <NumberField
                    id=id
                    value=value
                    min=range.min
                    max=range.max
                    step=range.step
                    locale=NumberLocale::EnUs
                    format=WHOLE_NUMBERS
                    on_value_change=change_from_field
                    class="flex shrink-0 items-center gap-2"
                >
                    <NumberFieldInput class=input_class />
                    <span class="text-muted-foreground w-10 text-xs">{unit}</span>
                </NumberField>
            </div>
            <Slider
                value=slider_value
                min=range.min
                max=range.max
                step=range.step
                thumb_labels=thumb_labels
                get_aria_value_text=spoken_value_of
                thumb_content=draw_bubble
                on_value_change=change_from_slider
            />
            <TickRow ticks=ticks range=range />
        </div>
    }
}
