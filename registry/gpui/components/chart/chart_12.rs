use std::f64::consts::PI;

use gpui::Role;
use ndekoui_gpui::html::{PointerEvent, Spot};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, js_cos, js_sin, paint};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::{hold, spoken_unless};
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::parts::chart_card::ChartCard;
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{js_number, to_fixed};
use super::parts::morph_path::{MorphPath, PathView};
use super::parts::plot::plot_surface_look;
use super::parts::scale::extent_of;
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{active_index_of, reading_aloud, use_reading};
use super::parts::wrapping_roll::WrappingRoll;

#[derive(Clone, Copy, Debug, PartialEq)]
struct MatchupContender {
    id: &'static str,
    name: &'static str,
    series: SeriesSlot,
    scores: &'static [f64],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Lead {
    criterion: &'static str,
    first: f64,
    second: f64,
    size: f64,
    leader: Option<MatchupContender>,
}

const HALF_VIEW: f64 = 100.0;

const VIEW_BOX: &str = "-100 -100 200 200";

const PETAL_VIEW: PathView = PathView {
    left: -HALF_VIEW,
    top: -HALF_VIEW,
    width: HALF_VIEW * 2.0,
    height: HALF_VIEW * 2.0,
};

const FALLBACK_WIDTH: f64 = 272.0;

const PETAL_REACH: f64 = 62.0;

const BUD_REACH: f64 = 9.0;

const PETAL_GROWTH: f64 = PETAL_REACH - BUD_REACH;

const LABEL_REACH: f64 = 84.0;

const FLARE: f64 = 0.55;

const CLEARANCE: f64 = 0.88;

const FULL_TURN: f64 = PI * 2.0;

fn level_color() -> Hsla {
    theme().foreground.opacity(0.18)
}

fn petal_look() -> Look {
    Look::new().transition(Moves::COLORS | Moves::OPACITY, 300, Curve::OutStrong)
}

fn label_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .flex()
        .translate(relative(-0.5), relative(-0.5))
        .flex_col()
        .items_center()
        .text_size(px(11.0))
        .line_height(rems(1.0))
        .whitespace_nowrap()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn row_look() -> Look {
    Look::new()
        .hairline_t()
        .border_color(theme().border)
        .transition(Moves::COLORS, 150, Curve::Default)
}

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

fn turned(x: f64, y: f64, angle: f64) -> String {
    let cos = js_cos(angle);
    let sin = js_sin(angle);
    let turned_x = x * cos - y * sin;
    let turned_y = x * sin + y * cos;
    let left = to_fixed(turned_x, 2);
    let top = to_fixed(turned_y, 2);
    format!("{left} {top}")
}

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

fn petal_of(lead: &Lead, index: usize, widest_gap: f64, count: usize) -> String {
    let reach = reach_of(lead, widest_gap);
    let angle = angle_of(index, count);
    petal_path_of(reach, angle, count)
}

/// The petal under a place of the plot, whose sides are `plot_width` long.
fn petal_under(place: Spot, plot_width: f64, leads: &[Lead], widest_gap: f64) -> Option<usize> {
    let count = leads.len().max(1);
    let scale = HALF_VIEW * 2.0 / plot_width;
    let x = place.x * scale - HALF_VIEW;
    let y = place.y * scale - HALF_VIEW;
    let angle = x.atan2(-y).rem_euclid(FULL_TURN);
    let slice = FULL_TURN / count as f64;
    let nearest = (angle / slice).round() as usize;
    let index = nearest % count;
    let lead = leads.get(index)?;
    let is_inside = x.hypot(y) <= reach_of(lead, widest_gap);
    is_inside.then_some(index)
}

fn share_from_centre(distance: f64) -> f32 {
    let share = distance / HALF_VIEW;
    let half_share = share * 0.5;
    (0.5 + half_share) as f32
}

fn label_place_of(angle: f64) -> Look {
    let x = js_sin(angle) * LABEL_REACH;
    let y = -js_cos(angle) * LABEL_REACH;
    let left = share_from_centre(x);
    let top = share_from_centre(y);
    Look::new().left(relative(left)).top(relative(top))
}

fn label_place_at(index: usize, count: usize) -> Look {
    let angle = angle_of(index, count);
    label_place_of(angle)
}

fn color_of(contender: Option<MatchupContender>) -> Hsla {
    let Some(contender) = contender else {
        return level_color();
    };
    series_color_of(contender.series)
}

fn fill_of(lead: &Lead) -> Look {
    let color = color_of(lead.leader);
    Look::new().fill(color)
}

fn lead_text_of(lead: &Lead) -> String {
    if lead.leader.is_none() {
        return String::from("Level");
    }
    let size = js_number(lead.size);
    format!("+{size}")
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

fn dimmed_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new().opacity(0.35);
    }
    Look::new()
}

fn lit_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().text_color(theme().foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn lit_row_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().bg(theme().foreground.opacity(0.03));
    }
    Look::new()
}

fn is_dimmed_at(active_index: Option<usize>, index: usize) -> bool {
    let Some(active_index) = active_index else {
        return false;
    };
    active_index != index
}

fn petal_looks_of(active_index: Option<usize>, index: usize) -> Look {
    let is_dimmed = is_dimmed_at(active_index, index);
    cn([petal_look(), dimmed_of(is_dimmed)])
}

fn label_looks_of(active_index: Option<usize>, index: usize) -> Look {
    let is_lit = active_index == Some(index);
    cn([label_look(), lit_of(is_lit)])
}

fn row_looks_of(active_index: Option<usize>, index: usize) -> Look {
    let is_lit = active_index == Some(index);
    cn([row_look(), lit_row_of(is_lit)])
}

struct ColorKey {
    key: Key,
    color: Hsla,
    look: Option<Look>,
}

component!(ColorKey);

impl ColorKey {
    #[track_caller]
    pub fn new(color: Hsla) -> Self {
        Self {
            key: Key::here(),
            color,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ColorKey {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { color, look, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new().size_2().flex_shrink_0().rounded_full(),
            caller_looks,
        ]);
        div()
            .look(cn([looks, Look::new().bg(color)]))
            .data("aria-hidden", true)
    }
}

fn item_label_of(contender: &MatchupContender) -> ItemLabel {
    ItemLabel::new(contender.id, contender.name)
}

struct ContenderPicker {
    key: Key,
    label: &'static str,
    contenders: Vec<MatchupContender>,
    value: String,
    taken_id: String,
    on_value_change: EventHandler<String>,
}

component!(ContenderPicker);

impl ContenderPicker {
    #[track_caller]
    pub fn new(contenders: Vec<MatchupContender>) -> Self {
        Self {
            key: Key::here(),
            label: "",
            contenders,
            value: String::new(),
            taken_id: String::new(),
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn taken_id(mut self, taken_id: impl Into<String>) -> Self {
        self.taken_id = taken_id.into();
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for ContenderPicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            contenders,
            value,
            taken_id,
            on_value_change,
            ..
        } = self;

        let items: Vec<ItemLabel> = contenders.iter().map(item_label_of).collect();
        let change_value = move |next: Option<String>| {
            let Some(next) = next else {
                return;
            };
            on_value_change.call(next);
        };
        Select::new()
            .items(items)
            .value(Some(value))
            .on_value_change(change_value)
            .child(
                SelectTrigger::new()
                    .look(Look::new().w_auto().min_w_0())
                    .size(ControlSize::Sm)
                    .aria_label(label)
                    .child(SelectValue::new()),
            )
            .child(
                SelectContent::new().children(contenders.into_iter().map(|contender| {
                    SelectItem::new()
                        .key(contender.id)
                        .value(contender.id)
                        .disabled(contender.id == taken_id)
                        .child(contender.name)
                })),
            )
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

struct Matchup {
    key: Key,
    title: String,
    criteria: Vec<&'static str>,
    contenders: Vec<MatchupContender>,
    first_id: String,
    second_id: String,
    on_first_id_change: EventHandler<String>,
    on_second_id_change: EventHandler<String>,
    guide_index: Option<usize>,
}

component!(Matchup);

impl Matchup {
    #[track_caller]
    pub fn new(criteria: Vec<&'static str>, contenders: Vec<MatchupContender>) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            criteria,
            contenders,
            first_id: String::new(),
            second_id: String::new(),
            on_first_id_change: Callback::new(|_| {}),
            on_second_id_change: Callback::new(|_| {}),
            guide_index: None,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn first_id(mut self, first_id: impl Into<String>) -> Self {
        self.first_id = first_id.into();
        self
    }

    pub fn second_id(mut self, second_id: impl Into<String>) -> Self {
        self.second_id = second_id.into();
        self
    }

    pub fn on_first_id_change(mut self, on_first_id_change: impl Fn(String) + 'static) -> Self {
        self.on_first_id_change = Callback::new(on_first_id_change);
        self
    }

    pub fn on_second_id_change(mut self, on_second_id_change: impl Fn(String) + 'static) -> Self {
        self.on_second_id_change = Callback::new(on_second_id_change);
        self
    }

    pub fn guide_index(mut self, guide_index: usize) -> Self {
        self.guide_index = Some(guide_index);
        self
    }
}

impl RenderOnce for Matchup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            criteria,
            contenders,
            first_id,
            second_id,
            on_first_id_change,
            on_second_id_change,
            guide_index,
            ..
        } = self;

        let has_picked = use_signal(window, cx, || false);
        let first = contender_of(&contenders, &first_id);
        let second = contender_of(&contenders, &second_id);
        let leads = leads_of(&criteria, &first, &second);
        let widest_gap = widest_gap_of(&criteria, &contenders);
        let count = criteria.len().max(1);
        let reading = use_reading(window, cx, count, 0, guide_index, None);
        let plot_width = use_plot_width(window, cx, FALLBACK_WIDTH);
        let active_index = active_index_of(reading.is_active(), reading.shown_index());
        let first_line = first_line_of(&leads, &first);
        let second_line = second_line_of(&leads, &second);
        let sentence = format!("{first_line}; {second_line}");
        let shown_lead = leads.get(reading.shown_index());
        let point_reading = reading_of_lead(shown_lead);
        let key_reading = reading_aloud(reading.is_reading_by_keys(), point_reading);
        let is_demonstrating = !has_picked();
        let spoken = spoken_unless(is_demonstrating, &sentence).to_string();
        let summary = format!("{sentence}.");
        let pick_first = {
            let has_picked = has_picked.clone();
            move |id: String| {
                has_picked.set(true);
                on_first_id_change.call(id);
            }
        };
        let pick_second = move |id: String| {
            has_picked.set(true);
            on_second_id_change.call(id);
        };
        let plot_looks = cn([
            plot_surface_look(),
            Look::new()
                .mx_auto()
                .aspect_square()
                .w_full()
                .max_w(rems(17.0)),
        ]);
        let point_at_petal = {
            let reading = reading.clone();
            let leads = leads.clone();
            let plot_width = plot_width.clone();
            move |event: PointerEvent| {
                let place = event.element_coordinates();
                let index = petal_under(place, plot_width.width(), &leads, widest_gap);
                if index.is_some() {
                    reading.point_to(index);
                }
            }
        };
        let petals = leads.iter().enumerate().map(|(index, lead)| {
            MorphPath::new()
                .key(lead.criterion)
                .d(petal_of(lead, index, widest_gap, count))
                .look(petal_looks_of(active_index, index))
                .style(fill_of(lead))
        });
        let petal_layer = div()
            .look(Look::new().absolute().inset_0().size_full())
            .data("aria-hidden", true)
            .children(petals);
        ChartCard::new()
            .look(Look::new().w_full())
            .title(title.clone())
            .note("Illustrative")
            .summary(summary)
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        ContenderPicker::new(contenders.clone())
                            .label("First contender")
                            .value(first.id)
                            .taken_id(second.id)
                            .on_value_change(pick_first),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("against"),
                    )
                    .child(
                        ContenderPicker::new(contenders)
                            .label("Second contender")
                            .value(second.id)
                            .taken_id(first.id)
                            .on_value_change(pick_second),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5().text_size(px(13.0)))
                    .child(
                        div()
                            .look(Look::new().flex().items_start().gap_2())
                            .child(ColorKey::new(color_of(Some(first))).look(Look::new().mt_1p5()))
                            .child(
                                WrappingRoll::new()
                                    .look(Look::new().min_w_0())
                                    .text(first_line),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_start().gap_2())
                            .child(ColorKey::new(color_of(Some(second))).look(Look::new().mt_1p5()))
                            .child(
                                WrappingRoll::new()
                                    .look(Look::new().min_w_0())
                                    .text(second_line),
                            ),
                    ),
            )
            .child(
                html::tag()
                    .look(plot_looks)
                    .role(Role::Group)
                    .tabindex(0)
                    .aria_label(format!(
                        "{title}. Use the arrow keys to read each criterion."
                    ))
                    .on_pointer_move(point_at_petal)
                    .on_pointer_leave({
                        let reading = reading.clone();
                        move |event| reading.leave(event)
                    })
                    .on_focus({
                        let reading = reading.clone();
                        move |_| reading.focus()
                    })
                    .on_blur({
                        let reading = reading.clone();
                        move |_| reading.blur()
                    })
                    .on_key_down({
                        let reading = reading.clone();
                        move |event| reading.press_key(event)
                    })
                    .child(
                        paint::vector_in(VIEW_BOX)
                            .look(Look::new().absolute().inset_0().size_full())
                            .data("aria-hidden", true)
                            .shape(
                                paint::circle(0.0, 0.0, PETAL_REACH as f32)
                                    .look(
                                        Look::new()
                                            .stroke(theme().border)
                                            .fill_none()
                                            .stroke_width(theme().hairline),
                                    )
                                    .attribute("vector-effect", "non-scaling-stroke"),
                            ),
                    )
                    .child(provide(PETAL_VIEW, petal_layer))
                    .child(
                        paint::vector_in(VIEW_BOX)
                            .look(Look::new().absolute().inset_0().size_full())
                            .data("aria-hidden", true)
                            .shape(
                                paint::circle(0.0, 0.0, 3.5).look(Look::new().fill(theme().card)),
                            ),
                    )
                    .child(plot_width.measured.probe())
                    .children(leads.iter().enumerate().map(|(index, lead)| {
                        div()
                            .id(lead.criterion)
                            .look(cn([
                                label_looks_of(active_index, index),
                                label_place_at(index, count),
                            ]))
                            .data("aria-hidden", true)
                            .child(lead.criterion)
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1().tabular())
                                    .child(ColorKey::new(color_of(lead.leader)))
                                    .child(lead_text_of(lead)),
                            )
                    })),
            )
            .child(
                html::table()
                    .look(
                        Look::new()
                            .w_full()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(
                        html::caption()
                            .look(Look::new().sr_only())
                            .child("Scores on each criterion, and who leads"),
                    )
                    .child(
                        html::table_part().child(
                            html::table_row()
                                .look(Look::new().text_color(theme().muted_foreground).text_left())
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .py_1p5()
                                                .text_left()
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child("Criterion"),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .py_1p5()
                                                .pl_3()
                                                .text_right()
                                                .font_weight(FontWeight::NORMAL)
                                                .balance(),
                                        )
                                        .child(first.name),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .py_1p5()
                                                .pl_3()
                                                .text_right()
                                                .font_weight(FontWeight::NORMAL)
                                                .balance(),
                                        )
                                        .child(second.name),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .py_1p5()
                                                .pl_3()
                                                .text_right()
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child("Lead"),
                                ),
                        ),
                    )
                    .child(html::table_part().children(leads.iter().enumerate().map(
                        |(index, lead)| {
                            html::table_row()
                                .key(lead.criterion)
                                .look(row_looks_of(active_index, index))
                                .on_pointer_enter({
                                    let reading = reading.clone();
                                    move |_| reading.point_to(Some(index))
                                })
                                .on_pointer_leave({
                                    let reading = reading.clone();
                                    move |_| reading.point_to(None)
                                })
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .py_1p5()
                                                .text_left()
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(lead.criterion),
                                )
                                .child(
                                    html::table_cell()
                                        .look(Look::new().py_1p5().pl_3().text_right())
                                        .child(js_number(lead.first)),
                                )
                                .child(
                                    html::table_cell()
                                        .look(Look::new().py_1p5().pl_3().text_right())
                                        .child(js_number(lead.second)),
                                )
                                .child(
                                    html::table_cell()
                                        .look(Look::new().py_1p5().pl_3().text_right())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .items_center()
                                                        .justify_end()
                                                        .gap_1p5(),
                                                )
                                                .child(ColorKey::new(color_of(lead.leader)))
                                                .child(lead_text_of(lead))
                                                .child(
                                                    div().look(Look::new().sr_only()).when_some(
                                                        lead.leader,
                                                        |parent, leader| {
                                                            parent.child(format!(
                                                                " for {}",
                                                                leader.name
                                                            ))
                                                        },
                                                    ),
                                                ),
                                        ),
                                )
                        },
                    ))),
            )
            .child(LiveRegion::new().message(key_reading))
            .child(LiveRegion::new().message(spoken))
    }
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

const WALK: [usize; 3] = [3, 2, 4];

pub struct Chart12 {
    key: Key,
}

component!(Chart12);
ndekoui_gpui::default_new!(Chart12);

#[allow(dead_code)]
impl Chart12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let first_id = use_signal(window, cx, || String::from(FIRST_MODEL));
        let second_id = use_signal(window, cx, || String::from(RESTING_RIVAL));
        let guide = use_signal(window, cx, || None::<usize>);
        let reset_demo = {
            let first_id = first_id.clone();
            let guide = guide.clone();
            let second_id = second_id.clone();
            move || {
                first_id.set(String::from(FIRST_MODEL));
                second_id.set(String::from(RESTING_RIVAL));
                guide.set(None);
            }
        };
        let set_guide = {
            let guide = guide.clone();
            move |index: usize| guide.set(Some(index))
        };
        let walk = WalkOptions {
            start_after: 1300,
            step_ms: 900,
        };
        let mut steps = walk_steps(&WALK, set_guide, walk);
        steps.push(AutoplayStep::new(1100.0, {
            let guide = guide.clone();
            move || guide.set(None)
        }));
        steps.push(AutoplayStep::new(500.0, {
            let second_id = second_id.clone();
            move || {
                second_id.set(String::from("quarry-large"));
            }
        }));
        steps.push(AutoplayStep::new(2600.0, {
            let second_id = second_id.clone();
            move || {
                second_id.set(String::from("quarry-mini"));
            }
        }));
        steps.push(AutoplayStep::new(2600.0, {
            let second_id = second_id.clone();
            move || {
                second_id.set(String::from(RESTING_RIVAL));
            }
        }));
        steps.push(AutoplayStep::new(1400.0, hold));
        let options = AutoplayOptions::new()
            .loop_after(1600.0)
            .on_reset(reset_demo);
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let guide_index = while_demonstrating(demo.is_autoplaying(), guide());
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(41.0))
                    .w_full()
                    .max_w(rems(26.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                Matchup::new(CRITERIA.to_vec(), MODELS.to_vec())
                    .title("Model matchup")
                    .first_id(first_id())
                    .second_id(second_id())
                    .on_first_id_change(move |id| first_id.set(id))
                    .on_second_id_change(move |id| second_id.set(id))
                    .when_some(guide_index, |parent, guide_index| {
                        parent.guide_index(guide_index)
                    }),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}
