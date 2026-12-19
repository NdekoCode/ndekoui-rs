use std::f64::consts::PI;

use leptos::prelude::*;
use ndekoui_leptos::{cn, js_cos, js_sin};

use super::parts::chart_card::ChartCard;
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{js_number, to_fixed};
use super::parts::morph_path::MorphPath;
use super::parts::plot::PLOT_SURFACE;
use super::parts::scale::extent_of;
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_reading::{active_index_of, reading_aloud, use_reading};
use super::parts::wrapping_roll::WrappingRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::{hold, spoken_unless};
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct MatchupContender {
    id: &'static str,
    name: &'static str,
    /// Fixed per contender, so a colour always names the same one whoever it meets.
    series: SeriesSlot,
    /// One score per criterion, where a higher score is better.
    scores: &'static [f64],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Lead {
    criterion: &'static str,
    first: f64,
    second: f64,
    /// How far ahead the leader is. Zero when the two are level.
    size: f64,
    /// None when the two are level.
    leader: Option<MatchupContender>,
}

/// The shape is drawn in a square of this many units from its centre to an edge.
const HALF_VIEW: f64 = 100.0;

const VIEW_BOX: &str = "-100 -100 200 200";

const PETAL_REACH: f64 = 62.0;

/// A criterion where the two are level still shows a bud, so no direction of the shape is empty.
const BUD_REACH: f64 = 9.0;

const PETAL_GROWTH: f64 = PETAL_REACH - BUD_REACH;

const LABEL_REACH: f64 = 84.0;

/// How far along a petal its sides stop spreading and turn back in.
const FLARE: f64 = 0.55;

/// Petals stay this share inside the line that splits two neighbours, so they never touch.
const CLEARANCE: f64 = 0.88;

const FULL_TURN: f64 = PI * 2.0;

const LEVEL_COLOR: &str = "color-mix(in oklab, var(--foreground) 18%, transparent)";

const PETAL: &str = "transition-[fill,opacity] duration-300 ease-(--ease-out-strong)";

const LABEL: &str = "pointer-events-none absolute flex -translate-1/2 flex-col items-center text-[11px] leading-4 whitespace-nowrap transition-colors duration-150";

const ROW: &str = "hairline-t border-border transition-colors duration-150";

fn score_at(contender: &MatchupContender, index: usize) -> f64 {
    let score = contender.scores.get(index);
    score.copied().unwrap_or(0.0)
}

fn leader_of(
    difference: f64,
    first: &MatchupContender,
    second: &MatchupContender,
) -> Option<MatchupContender> {
    if difference > 0.0 {
        return Some(*first);
    }
    if difference < 0.0 {
        return Some(*second);
    }
    None
}

fn leads_of(
    criteria: &[&'static str],
    first: &MatchupContender,
    second: &MatchupContender,
) -> Vec<Lead> {
    criteria
        .iter()
        .enumerate()
        .map(|(index, &criterion)| {
            let first_score = score_at(first, index);
            let second_score = score_at(second, index);
            let difference = first_score - second_score;
            Lead {
                criterion,
                first: first_score,
                second: second_score,
                size: difference.abs(),
                leader: leader_of(difference, first, second),
            }
        })
        .collect()
}

/// The widest gap between any two contenders on any criterion: the lead a full petal stands for.
fn widest_gap_of(criteria: &[&'static str], contenders: &[MatchupContender]) -> f64 {
    let mut widest: f64 = 1.0;
    for index in 0..criteria.len() {
        let scores: Vec<f64> = contenders
            .iter()
            .map(|contender| score_at(contender, index))
            .collect();
        let extent = extent_of(&scores);
        widest = widest.max(extent.max - extent.min);
    }
    widest
}

fn reach_of(lead: &Lead, widest_gap: f64) -> f64 {
    let share = lead.size / widest_gap;
    let growth = share * PETAL_GROWTH;
    BUD_REACH + growth
}

fn angle_of(index: usize, count: usize) -> f64 {
    let share = index as f64 / count as f64;
    share * FULL_TURN
}

/// A point turned round the centre by an angle, clockwise from straight up, written for a path.
fn turned(x: f64, y: f64, angle: f64) -> String {
    let cos = js_cos(angle);
    let sin = js_sin(angle);
    let turned_x = x * cos - y * sin;
    let turned_y = x * sin + y * cos;
    let left = to_fixed(turned_x, 2);
    let top = to_fixed(turned_y, 2);
    format!("{left} {top}")
}

/// A petal from the centre to its tip. Its sides leave the centre inside the line that splits two
/// neighbours, so petals of any length never overlap, and they meet at a round tip.
fn petal_path_of(reach: f64, angle: f64, criterion_count: usize) -> String {
    let half_slice = PI / criterion_count as f64;
    let spread = half_slice.tan() * CLEARANCE;
    let flare_at = reach * FLARE;
    let side = flare_at * spread;
    let shoulder = -flare_at;
    let base = turned(0.0, 0.0, angle);
    let tip = turned(0.0, -reach, angle);
    let right_out = turned(side, shoulder, angle);
    let right_in = turned(side, -reach, angle);
    let left_in = turned(-side, -reach, angle);
    let left_out = turned(-side, shoulder, angle);
    format!("M{base} C{right_out} {right_in} {tip} C{left_in} {left_out} {base} Z")
}

/// The petal of the criterion at `index`, as long as its lead is known.
fn petal_at(leads: &[Lead], index: usize, widest_gap: f64, count: usize) -> String {
    let Some(lead) = leads.get(index) else {
        return String::new();
    };
    let reach = reach_of(lead, widest_gap);
    let angle = angle_of(index, count);
    petal_path_of(reach, angle, count)
}

/// A distance from the centre of the square, as a percentage from its left or top edge.
fn percent_from_centre(distance: f64) -> String {
    let share = distance / HALF_VIEW;
    let percent = 50.0 + share * 50.0;
    let text = js_number(percent);
    format!("{text}%")
}

/// Where the label of a criterion sits round the shape, in percentages of its square.
fn label_place_of(angle: f64) -> String {
    let x = js_sin(angle) * LABEL_REACH;
    let y = -js_cos(angle) * LABEL_REACH;
    let left = percent_from_centre(x);
    let top = percent_from_centre(y);
    format!("left:{left};top:{top}")
}

fn color_of(contender: Option<MatchupContender>) -> &'static str {
    let Some(contender) = contender else {
        return LEVEL_COLOR;
    };
    series_color_of(contender.series)
}

fn leader_color_at(leads: &[Lead], index: usize) -> &'static str {
    let lead = leads.get(index);
    let leader = lead.and_then(|lead| lead.leader);
    color_of(leader)
}

fn lead_text_of(lead: &Lead) -> String {
    if lead.leader.is_none() {
        return String::from("Level");
    }
    let size = js_number(lead.size);
    format!("+{size}")
}

fn lead_text_at(leads: &[Lead], index: usize) -> String {
    let Some(lead) = leads.get(index) else {
        return String::new();
    };
    lead_text_of(lead)
}

fn lead_words_of(lead: &Lead) -> String {
    let criterion = lead.criterion;
    let Some(leader) = lead.leader else {
        return format!("{criterion}: level");
    };
    let name = leader.name;
    let size = js_number(lead.size);
    format!("{criterion}: {name} leads by {size}")
}

/// Who leads at `index`, for screen readers: nothing when the two are level.
fn leader_words_at(leads: &[Lead], index: usize) -> Option<String> {
    let lead = leads.get(index)?;
    let leader = lead.leader?;
    let name = leader.name;
    Some(format!(" for {name}"))
}

fn score_text_at(leads: &[Lead], index: usize, is_first: bool) -> String {
    let Some(lead) = leads.get(index) else {
        return String::new();
    };
    if is_first {
        return js_number(lead.first);
    }
    js_number(lead.second)
}

fn list_of(names: &[String]) -> String {
    if names.len() <= 1 {
        return names.join("");
    }
    let last_index = names.len() - 1;
    let last = &names[last_index];
    let others = &names[..last_index];
    let start = others.join(", ");
    format!("{start} and {last}")
}

fn is_led_by(lead: &Lead, contender: &MatchupContender) -> bool {
    let Some(leader) = lead.leader else {
        return false;
    };
    leader.id == contender.id
}

/// The two criteria a contender leads by the most, in words.
fn strengths_of(leads: &[Lead], contender: &MatchupContender) -> String {
    let mut own: Vec<&Lead> = leads
        .iter()
        .filter(|lead| is_led_by(lead, contender))
        .collect();
    own.sort_by(|first, second| second.size.total_cmp(&first.size));
    let strongest = own.iter().take(2);
    let names: Vec<String> = strongest
        .map(|lead| lead.criterion.to_lowercase())
        .collect();
    list_of(&names)
}

fn first_line_of(leads: &[Lead], first: &MatchupContender) -> String {
    let strengths = strengths_of(leads, first);
    let name = first.name;
    if strengths.is_empty() {
        return format!("{name} leads nowhere");
    }
    format!("{name} leads on {strengths}")
}

fn second_line_of(leads: &[Lead], second: &MatchupContender) -> String {
    let strengths = strengths_of(leads, second);
    let name = second.name;
    if strengths.is_empty() {
        return format!("{name} leads nowhere");
    }
    format!("{name} on {strengths}")
}

fn dimmed_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-35";
    }
    ""
}

fn lit_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "text-foreground";
    }
    "text-muted-foreground"
}

fn lit_row_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "bg-foreground/[0.03]";
    }
    ""
}

/// A petal is dimmed while another criterion is read.
fn is_dimmed_at(active_index: Option<usize>, index: usize) -> bool {
    let Some(active_index) = active_index else {
        return false;
    };
    active_index != index
}

#[component]
fn ColorKey(
    #[prop(into)] color: Signal<&'static str>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let classes = cn(&["size-2 shrink-0 rounded-full", class]);
    let style = move || {
        let color = color.get();
        format!("background-color:{color}")
    };
    view! { <span aria-hidden="true" class=classes style=style></span> }
}

fn item_label_of(contender: &MatchupContender) -> ItemLabel {
    ItemLabel::new(contender.id, contender.name)
}

#[component]
fn ContenderPicker(
    label: &'static str,
    contenders: Vec<MatchupContender>,
    #[prop(into)] value: Signal<String>,
    /// The contender on the other side, which this side cannot also pick.
    #[prop(into)]
    taken_id: Signal<String>,
    on_value_change: Callback<String>,
) -> impl IntoView {
    let items: Vec<ItemLabel> = contenders.iter().map(item_label_of).collect();
    let selected = Signal::derive(move || Some(value.get()));
    let change_value = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        on_value_change.run(next);
    };
    let contenders = StoredValue::new(contenders);
    let options = move || {
        contenders.with_value(|contenders| {
            contenders
                .iter()
                .map(|contender| {
                    let id = contender.id;
                    let name = contender.name;
                    let is_taken = Signal::derive(move || taken_id.with(|taken| taken == id));
                    view! {
                        <SelectItem value=id disabled=is_taken>
                            {name}
                        </SelectItem>
                    }
                })
                .collect_view()
        })
    };
    view! {
        <Select items=items value=selected on_value_change=change_value>
            <SelectTrigger size=ControlSize::Sm attr:aria-label=label class="w-auto min-w-0">
                <SelectValue />
            </SelectTrigger>
            <SelectContent>{options}</SelectContent>
        </Select>
    }
}

fn contender_of(contenders: &[MatchupContender], id: &str) -> MatchupContender {
    let found = contenders.iter().find(|candidate| candidate.id == id);
    let contender = found.unwrap_or(&contenders[0]);
    *contender
}

fn reading_of_lead(lead: Option<&Lead>) -> String {
    let Some(lead) = lead else {
        return String::new();
    };
    lead_words_of(lead)
}

fn reading_at(leads: &[Lead], index: usize) -> String {
    let lead = leads.get(index);
    reading_of_lead(lead)
}

/// Two contenders side by side, criterion by criterion: each petal leans to the one who leads it,
/// as long as the lead, and a sentence says where each one is strongest.
#[component]
fn Matchup(
    #[prop(into)] title: String,
    criteria: Vec<&'static str>,
    contenders: Vec<MatchupContender>,
    #[prop(into)] first_id: Signal<String>,
    #[prop(into)] second_id: Signal<String>,
    on_first_id_change: Callback<String>,
    on_second_id_change: Callback<String>,
    /// Lights a criterion from outside, for a demonstration.
    #[prop(into, optional)]
    guide_index: Signal<Option<usize>>,
) -> impl IntoView {
    let has_picked = RwSignal::new(false);
    let criterion_count = criteria.len();
    let count = criterion_count.max(1);
    let widest_gap = widest_gap_of(&criteria, &contenders);
    let picker_contenders = contenders.clone();
    let contenders = StoredValue::new(contenders);
    let criteria = StoredValue::new(criteria);
    let first = Memo::new(move |_| {
        let id = first_id.get();
        contenders.with_value(|contenders| contender_of(contenders, &id))
    });
    let second = Memo::new(move |_| {
        let id = second_id.get();
        contenders.with_value(|contenders| contender_of(contenders, &id))
    });
    let leads = Memo::new(move |_| {
        let first = first.get();
        let second = second.get();
        criteria.with_value(|criteria| leads_of(criteria, &first, &second))
    });
    let reading = use_reading(Signal::stored(count), 0, guide_index, None);
    let active_index = Memo::new(move |_| {
        let is_active = reading.is_active();
        let shown_index = reading.shown_index();
        active_index_of(is_active, shown_index)
    });
    let first_line = Memo::new(move |_| {
        let first = first.get();
        leads.with(|leads| first_line_of(leads, &first))
    });
    let second_line = Memo::new(move |_| {
        let second = second.get();
        leads.with(|leads| second_line_of(leads, &second))
    });
    let sentence = Memo::new(move |_| {
        let first_line = first_line.get();
        let second_line = second_line.get();
        format!("{first_line}; {second_line}")
    });
    let summary = Signal::derive(move || {
        let sentence = sentence.get();
        format!("{sentence}.")
    });
    let key_reading = Signal::derive(move || {
        let shown_index = reading.shown_index();
        let point_reading = leads.with(|leads| reading_at(leads, shown_index));
        reading_aloud(reading.is_reading_by_keys(), point_reading)
    });
    let spoken = Signal::derive(move || {
        let sentence = sentence.get();
        let is_demonstrating = !has_picked.get();
        spoken_unless(is_demonstrating, &sentence).to_string()
    });
    // The sentence is said aloud once a person has picked a contender: a demonstration stays silent.
    let pick_first = Callback::new(move |id: String| {
        has_picked.set(true);
        on_first_id_change.run(id);
    });
    let pick_second = Callback::new(move |id: String| {
        has_picked.set(true);
        on_second_id_change.run(id);
    });
    let first_value = Signal::derive(move || first.get().id.to_string());
    let second_value = Signal::derive(move || second.get().id.to_string());
    let first_color = Signal::derive(move || color_of(Some(first.get())));
    let second_color = Signal::derive(move || color_of(Some(second.get())));
    let first_name = move || first.get().name;
    let second_name = move || second.get().name;
    let petals = move || {
        (0..criterion_count)
            .map(|index| {
                let d = Signal::derive(move || {
                    leads.with(|leads| petal_at(leads, index, widest_gap, count))
                });
                let classes = Signal::derive(move || {
                    let is_dimmed = is_dimmed_at(active_index.get(), index);
                    cn(&[PETAL, dimmed_of(is_dimmed)])
                });
                let fill = Signal::derive(move || {
                    let color = leads.with(|leads| leader_color_at(leads, index));
                    format!("fill:{color}")
                });
                let enter = Callback::new(move |()| reading.point_to(Some(index)));
                view! { <MorphPath d=d on_pointer_enter=enter class=classes style=fill /> }
            })
            .collect_view()
    };
    let labels = move || {
        (0..criterion_count)
            .map(|index| {
                let criterion = criteria.with_value(|criteria| criteria[index]);
                let classes = move || {
                    let is_lit = active_index.get() == Some(index);
                    cn(&[LABEL, lit_of(is_lit)])
                };
                let angle = angle_of(index, count);
                let place = label_place_of(angle);
                let color =
                    Signal::derive(move || leads.with(|leads| leader_color_at(leads, index)));
                let lead_text = move || leads.with(|leads| lead_text_at(leads, index));
                view! {
                    <span aria-hidden="true" class=classes style=place>
                        {criterion}
                        <span class="flex items-center gap-1 tabular-nums">
                            <ColorKey color=color />
                            {lead_text}
                        </span>
                    </span>
                }
            })
            .collect_view()
    };
    let rows = move || {
        (0..criterion_count)
            .map(|index| {
                let criterion = criteria.with_value(|criteria| criteria[index]);
                let classes = move || {
                    let is_lit = active_index.get() == Some(index);
                    cn(&[ROW, lit_row_of(is_lit)])
                };
                let first_score = move || leads.with(|leads| score_text_at(leads, index, true));
                let second_score = move || leads.with(|leads| score_text_at(leads, index, false));
                let color =
                    Signal::derive(move || leads.with(|leads| leader_color_at(leads, index)));
                let lead_text = move || leads.with(|leads| lead_text_at(leads, index));
                let leader_words = move || leads.with(|leads| leader_words_at(leads, index));
                view! {
                    <tr
                        on:pointerenter=move |_| reading.point_to(Some(index))
                        on:pointerleave=move |_| reading.point_to(None)
                        class=classes
                    >
                        <th scope="row" class="py-1.5 text-start font-medium">
                            {criterion}
                        </th>
                        <td class="py-1.5 ps-3 text-end">{first_score}</td>
                        <td class="py-1.5 ps-3 text-end">{second_score}</td>
                        <td class="py-1.5 ps-3 text-end">
                            <span class="inline-flex items-center justify-end gap-1.5">
                                <ColorKey color=color />
                                {lead_text}
                                <span class="sr-only">{leader_words}</span>
                            </span>
                        </td>
                    </tr>
                }
            })
            .collect_view()
    };
    let plot_label = format!("{title}. Use the arrow keys to read each criterion.");
    let plot_classes = cn(&[PLOT_SURFACE, "mx-auto aspect-square w-full max-w-[17rem]"]);
    let petal_reach = js_number(PETAL_REACH);
    view! {
        <ChartCard title=title note="Illustrative" summary=summary class="w-full">
            <div class="flex flex-wrap items-center gap-2">
                <ContenderPicker
                    label="First contender"
                    contenders=picker_contenders.clone()
                    value=first_value
                    taken_id=second_value
                    on_value_change=pick_first
                />
                <span class="text-muted-foreground text-xs">"against"</span>
                <ContenderPicker
                    label="Second contender"
                    contenders=picker_contenders
                    value=second_value
                    taken_id=first_value
                    on_value_change=pick_second
                />
            </div>
            <div class="flex flex-col gap-0.5 text-[13px]">
                <p class="flex items-start gap-2">
                    <ColorKey color=first_color class="mt-1.5" />
                    <WrappingRoll text=first_line class="min-w-0" />
                </p>
                <p class="flex items-start gap-2">
                    <ColorKey color=second_color class="mt-1.5" />
                    <WrappingRoll text=second_line class="min-w-0" />
                </p>
            </div>
            <div
                role="group"
                tabindex="0"
                aria-label=plot_label
                class=plot_classes
                on:pointerleave=move |event| reading.leave(&event)
                on:focus=move |event| reading.focus(&event)
                on:blur=move |_| reading.blur()
                on:keydown=move |event| reading.press_key(&event)
            >
                <svg aria-hidden="true" viewBox=VIEW_BOX class="absolute inset-0 size-full">
                    <circle
                        r=petal_reach
                        vector-effect="non-scaling-stroke"
                        class="stroke-border fill-none [stroke-width:var(--hairline)]"
                    />
                    {petals}
                    <circle r="3.5" class="fill-card" />
                </svg>
                {labels}
            </div>
            <table class="w-full text-xs tabular-nums">
                <caption class="sr-only">"Scores on each criterion, and who leads"</caption>
                <thead>
                    <tr class="text-muted-foreground text-start">
                        <th scope="col" class="py-1.5 text-start font-normal">
                            "Criterion"
                        </th>
                        <th scope="col" class="py-1.5 ps-3 text-end font-normal text-balance">
                            {first_name}
                        </th>
                        <th scope="col" class="py-1.5 ps-3 text-end font-normal text-balance">
                            {second_name}
                        </th>
                        <th scope="col" class="py-1.5 ps-3 text-end font-normal">
                            "Lead"
                        </th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
            <LiveRegion message=key_reading />
            <LiveRegion message=spoken />
        </ChartCard>
    }
    .into_any()
}

const CRITERIA: [&str; 6] = [
    "Reasoning",
    "Accuracy",
    "Speed",
    "Cost",
    "Context",
    "Tool use",
];

const MODELS: [MatchupContender; 4] = [
    MatchupContender {
        id: "lumen-max",
        name: "Lumen Max",
        series: SeriesSlot::Three,
        scores: &[92.0, 90.0, 58.0, 44.0, 88.0, 84.0],
    },
    MatchupContender {
        id: "lumen-swift",
        name: "Lumen Swift",
        series: SeriesSlot::One,
        scores: &[71.0, 76.0, 93.0, 91.0, 62.0, 70.0],
    },
    MatchupContender {
        id: "quarry-large",
        name: "Quarry Large",
        series: SeriesSlot::Two,
        scores: &[86.0, 84.0, 72.0, 63.0, 91.0, 77.0],
    },
    MatchupContender {
        id: "quarry-mini",
        name: "Quarry Mini",
        series: SeriesSlot::Four,
        scores: &[64.0, 70.0, 89.0, 95.0, 55.0, 61.0],
    },
];

const FIRST_MODEL: &str = "lumen-max";

const RESTING_RIVAL: &str = "lumen-swift";

/// Cost, speed, then context: where the two resting contenders are furthest apart.
const WALK: [usize; 3] = [3, 2, 4];

/// Two models compared criterion by criterion, with a picker on each side.
#[component]
pub fn Chart12() -> impl IntoView {
    let first_id = RwSignal::new(String::from(FIRST_MODEL));
    let second_id = RwSignal::new(String::from(RESTING_RIVAL));
    let guide = RwSignal::new(None::<usize>);
    let reset_demo = move || {
        first_id.set(String::from(FIRST_MODEL));
        second_id.set(String::from(RESTING_RIVAL));
        guide.set(None);
    };
    let set_guide = move |index: usize| guide.set(Some(index));
    let walk = WalkOptions {
        start_after: 1300,
        step_ms: 900,
    };
    let mut steps = walk_steps(&WALK, set_guide, walk);
    steps.push(AutoplayStep::new(1100.0, move || guide.set(None)));
    steps.push(AutoplayStep::new(500.0, move || {
        second_id.set(String::from("quarry-large"));
    }));
    steps.push(AutoplayStep::new(2600.0, move || {
        second_id.set(String::from("quarry-mini"));
    }));
    steps.push(AutoplayStep::new(2600.0, move || {
        second_id.set(String::from(RESTING_RIVAL));
    }));
    steps.push(AutoplayStep::new(1400.0, hold));
    let options = AutoplayOptions::new()
        .loop_after(1600.0)
        .on_reset(reset_demo);
    let demo = use_chart_demo(steps, options);
    let guide_index = Signal::derive(move || {
        let is_demonstrating = demo.is_autoplaying.get();
        while_demonstrating(is_demonstrating, guide.get())
    });
    let change_first = Callback::new(move |id: String| first_id.set(id));
    let change_second = Callback::new(move |id: String| second_id.set(id));
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[41rem] w-full max-w-[26rem]">
            <Matchup
                title="Model matchup"
                criteria=CRITERIA.to_vec()
                contenders=MODELS.to_vec()
                first_id=first_id
                second_id=second_id
                on_first_id_change=change_first
                on_second_id_change=change_second
                guide_index=guide_index
            />
        </div>
    }
}
