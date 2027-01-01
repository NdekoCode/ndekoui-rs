use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps,
};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, spoken_unless, use_press};
use crate::components::ui::live_region::LiveRegion;

use super::parts::axis::{AxisLabel, LabelAlign};
use super::parts::chart_card::ChartCard;
use super::parts::chip_button::ChipButton;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::format::format_usd;
use super::parts::legend::{Legend, LegendEntry};
use super::parts::morph_path::{MorphPath, line_stroke_look};
use super::parts::path::{line_path_of, plot_points_of, y_of};
use super::parts::plot::{PathLayer, PlotFrame};
use super::parts::question_form::QuestionForm;
use super::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use super::parts::scale::{Scale, column_center_of, extent_of, nice_scale_of, with_zero};
use super::parts::streamed_words::StreamedWords;
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{reading_aloud, use_reading};
use super::parts::use_word_stream::{
    StreamStatus, StreamTiming, WordStream, arrived_stream_of, spoken_stream_of, use_word_stream,
    words_of,
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct AskSeries {
    id: &'static str,
    name: &'static str,
    values: &'static [f64],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct AskResult {
    id: &'static str,
    question: &'static str,
    series: &'static [AskSeries],
    focus_id: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct AskedQuestion {
    id: &'static str,
    question: &'static str,
}

const PLOT_HEIGHT: f64 = 150.0;

const MAX_LINES: f64 = 3.0;

const UNMEASURED_WIDTH: f64 = 0.0;

fn muted_color() -> Hsla {
    theme().foreground.opacity(0.22)
}

fn color_of(series: &AskSeries, focus_id: &str) -> Hsla {
    if series.id == focus_id {
        return theme().primary;
    }
    muted_color()
}

fn values_of(series: &AskSeries) -> &'static [f64] {
    series.values
}

fn scale_of(series: &[AskSeries]) -> Scale {
    let values: Vec<f64> = series.iter().flat_map(values_of).copied().collect();
    let extent = extent_of(&values);
    let domain = with_zero(extent);
    nice_scale_of(domain, MAX_LINES)
}

fn value_at(series: &AskSeries, index: usize) -> f64 {
    series.values.get(index).copied().unwrap_or(0.0)
}

fn top_at(series: &AskSeries, index: usize, scale: &Scale) -> f64 {
    let value = value_at(series, index);
    y_of(value, scale.domain(), PLOT_HEIGHT)
}

fn formatted_at(series: &AskSeries, index: usize) -> String {
    let value = value_at(series, index);
    format_usd(value)
}

fn line_path_for(series: &AskSeries, scale: &Scale) -> String {
    let points = plot_points_of(series.values, scale.domain(), PLOT_HEIGHT);
    line_path_of(&points)
}

fn highest_top_of(series: &[AskSeries], index: usize, scale: &Scale) -> f64 {
    series
        .iter()
        .map(|entry| top_at(entry, index, scale))
        .reduce(f64::min)
        .unwrap_or(0.0)
}

fn focus_of(result: &AskResult) -> Option<AskSeries> {
    let focus = result
        .series
        .iter()
        .find(|entry| entry.id == result.focus_id);
    focus.copied()
}

fn axis_labels_of(labels: &[String]) -> Vec<AxisLabel> {
    let count = labels.len();
    labels
        .iter()
        .enumerate()
        .map(|(index, text)| AxisLabel {
            id: format!("{index}-{text}"),
            text: text.clone(),
            ratio: column_center_of(index, count),
            is_strong: false,
        })
        .collect()
}

fn legend_of(result: &AskResult) -> Vec<LegendEntry> {
    result
        .series
        .iter()
        .map(|entry| LegendEntry {
            id: entry.id.to_string(),
            label: entry.name.to_string(),
            color: color_of(entry, result.focus_id),
            is_off: false,
        })
        .collect()
}

fn rows_of(labels: &[String], result: &AskResult) -> Vec<DataRow> {
    labels
        .iter()
        .enumerate()
        .map(|(index, label)| DataRow {
            id: format!("{index}-{label}"),
            label: label.clone(),
            cells: result
                .series
                .iter()
                .map(|entry| formatted_at(entry, index))
                .collect(),
        })
        .collect()
}

fn columns_of(result: &AskResult) -> Vec<String> {
    let mut columns = vec![String::from("Period")];
    let names = result.series.iter().map(|entry| entry.name.to_string());
    columns.extend(names);
    columns
}

fn spoken_reading_of(result: &AskResult, index: usize, label: &str) -> String {
    let readings: Vec<String> = result
        .series
        .iter()
        .map(|entry| {
            let value = formatted_at(entry, index);
            format!("{} {value}", entry.name)
        })
        .collect();
    let joined = readings.join(", ");
    format!("{label}: {joined}")
}

struct AnswerLines {
    key: Key,
    result: AskResult,
    scale: Scale,
}

component!(AnswerLines);

impl AnswerLines {
    #[track_caller]
    pub fn new(result: AskResult, scale: Scale) -> Self {
        Self {
            key: Key::here(),
            result,
            scale,
        }
    }
}

impl RenderOnce for AnswerLines {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { result, scale, .. } = self;

        let focus = focus_of(&result);
        let muted_stroke = Look::new().stroke(muted_color());
        let focus_stroke = Look::new().stroke(theme().primary);
        PathLayer::new()
            .height(PLOT_HEIGHT)
            .children(result.series.iter().enumerate().map(|(index, entry)| {
                MorphPath::new()
                    .key(index)
                    .look(cn([line_stroke_look(), muted_stroke.clone()]))
                    .d(line_path_for(entry, &scale))
            }))
            .when_some(focus, |parent, focus| {
                parent.child(
                    MorphPath::new()
                        .look(cn([line_stroke_look(), focus_stroke]))
                        .d(line_path_for(&focus, &scale)),
                )
            })
    }
}

struct AskData {
    key: Key,
    title: String,
    labels: Vec<String>,
    result: AskResult,
    answer: WordStream,
    question: String,
    on_question_change: Callback<String>,
    on_ask: Callback<String>,
    suggestions: Vec<&'static str>,
    history: Vec<AskedQuestion>,
    on_revisit: Callback<&'static str>,
    hint: Option<String>,
    is_ask_pressed: bool,
}

component!(AskData);

impl AskData {
    #[track_caller]
    pub fn new(
        labels: Vec<String>,
        result: AskResult,
        answer: WordStream,
        suggestions: Vec<&'static str>,
        history: Vec<AskedQuestion>,
    ) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            labels,
            result,
            answer,
            question: String::new(),
            on_question_change: Callback::new(|_| {}),
            on_ask: Callback::new(|_| {}),
            suggestions,
            history,
            on_revisit: Callback::new(|_| {}),
            hint: None,
            is_ask_pressed: false,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn question(mut self, question: impl Into<String>) -> Self {
        self.question = question.into();
        self
    }

    pub fn on_question_change(mut self, on_question_change: impl Fn(String) + 'static) -> Self {
        self.on_question_change = Callback::new(on_question_change);
        self
    }

    pub fn on_ask(mut self, on_ask: impl Fn(String) + 'static) -> Self {
        self.on_ask = Callback::new(on_ask);
        self
    }

    pub fn on_revisit(mut self, on_revisit: impl Fn(&'static str) + 'static) -> Self {
        self.on_revisit = Callback::new(on_revisit);
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn is_ask_pressed(mut self, is_ask_pressed: bool) -> Self {
        self.is_ask_pressed = is_ask_pressed;
        self
    }
}

impl RenderOnce for AskData {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            labels,
            result,
            answer,
            question,
            on_question_change,
            on_ask,
            suggestions,
            history,
            on_revisit,
            hint,
            is_ask_pressed,
            ..
        } = self;

        let has_asked = use_signal(window, cx, || false);
        let plot_width = use_plot_width(window, cx, UNMEASURED_WIDTH);
        let scale = scale_of(result.series);
        let count = labels.len();
        let last_index = count.saturating_sub(1);
        let reading = use_reading(window, cx, count, last_index, None, None);
        let shown_index = reading.shown_index();
        let shown_label = labels.get(shown_index).cloned().unwrap_or_default();
        let is_streaming = answer.status == StreamStatus::Streaming;
        let is_thinking = answer.status == StreamStatus::Thinking;
        let has_question = !question.trim().is_empty();
        let can_ask = has_question && !is_thinking;
        let spoken_answer = spoken_stream_of(&answer);
        let said = hint.clone().unwrap_or_else(|| spoken_answer.clone());
        let is_demonstrating = !has_asked();
        let spoken = spoken_unless(is_demonstrating, &said).to_string();
        let summary = format!("{} {spoken_answer}", result.question);
        let plot_label = format!(
            "{} Use the arrow keys to read each position.",
            result.question
        );
        let axis_labels = axis_labels_of(&labels);
        let legend = legend_of(&result);
        let rows = rows_of(&labels, &result);
        let columns = columns_of(&result);
        let said_reading = spoken_reading_of(&result, shown_index, &shown_label);
        let spoken_reading = reading_aloud(reading.is_reading_by_keys(), said_reading);
        let readout_ratio = column_center_of(shown_index, count.max(1));
        let readout_top = highest_top_of(result.series, shown_index, &scale);
        let has_positions = count > 0;
        let is_readout_shown = reading.is_active() && has_positions;
        let has_history = history.len() > 1;
        let keyed_result = [result.id];
        let ask_by_hand = use_callback(window, cx, {
            let has_asked = has_asked.clone();
            move |text: String| {
                has_asked.set(true);
                on_ask.call(text);
            }
        });
        let revisit = use_callback(window, cx, move |id: &'static str| {
            has_asked.set(true);
            on_revisit.call(id);
        });
        let tick_format = use_callback(window, cx, format_usd);
        ChartCard::new()
            .look(Look::new().w_full())
            .title(title)
            .note("Illustrative")
            .summary(summary)
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        QuestionForm::new()
                            .value(question)
                            .on_value_change(move |event| on_question_change.call(event))
                            .on_submit({
                                let ask_by_hand = ask_by_hand.clone();
                                move |event| ask_by_hand.call(event)
                            })
                            .label("Ask a question about this data")
                            .placeholder("Ask about revenue")
                            .submit_label("Ask")
                            .is_submit_disabled(!can_ask)
                            .is_submit_pressed(is_ask_pressed)
                            .when_some(hint, |parent, hint| parent.hint(hint)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_1p5())
                            .role(Role::Group)
                            .aria_label("Questions to try")
                            .children(suggestions.into_iter().map(|suggestion| {
                                ChipButton::new()
                                    .key(suggestion)
                                    .on_click({
                                        let ask_by_hand = ask_by_hand.clone();
                                        let suggestion = suggestion;
                                        move |()| ask_by_hand.call(suggestion.to_string())
                                    })
                                    .child(suggestion)
                            })),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_h_10()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .when(is_thinking, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .font_weight(FontWeight::NORMAL),
                                )
                                .child("Reading the data"),
                        )
                    })
                    .when(!is_thinking, |parent| {
                        parent.children(keyed_result.into_iter().map(|id| {
                            StreamedWords::new(answer.words.clone())
                                .key(id)
                                .shown(answer.shown)
                                .is_streaming(is_streaming)
                        }))
                    }),
            )
            .child(
                PlotFrame::new(
                    scale.clone(),
                    move |event| tick_format.call(event),
                    axis_labels,
                    plot_width,
                    reading.clone(),
                )
                .label(plot_label)
                .height(PLOT_HEIGHT)
                .axis_align(LabelAlign::Center)
                .child(AnswerLines::new(result, scale.clone()))
                .child(
                    Readout::new()
                        .ratio(readout_ratio)
                        .top(readout_top)
                        .is_visible(is_readout_shown)
                        .is_gliding(reading.is_gliding())
                        .marks(
                            Roots::new()
                                .children(result.series.iter().map(|entry| {
                                    ReadoutDot::new()
                                        .color(color_of(entry, result.focus_id))
                                        .key(entry.id)
                                        .top(top_at(entry, shown_index, &scale))
                                }))
                                .into_any_element(),
                        )
                        .child(ReadoutTitle::new().child(shown_label))
                        .children(result.series.iter().map(|entry| {
                            ReadoutRow::new()
                                .key(entry.id)
                                .value(formatted_at(entry, shown_index))
                                .name(entry.name)
                                .color(color_of(entry, result.focus_id))
                        })),
                ),
            )
            .child(Legend::new(legend).label("Series, the one in colour is the answer"))
            .when(has_history, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_1p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Asked"),
                        )
                        .children(history.into_iter().map(|asked| {
                            ChipButton::new()
                                .key(asked.id)
                                .is_current(asked.id == result.id)
                                .on_click({
                                    let asked = asked.clone();
                                    let revisit = revisit.clone();
                                    move |()| revisit.call(asked.id)
                                })
                                .child(asked.question)
                        })),
                )
            })
            .child(LiveRegion::new().message(spoken))
            .child(LiveRegion::new().message(spoken_reading))
            .child(DataTable::new(columns, rows).caption(result.question))
    }
}

const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];

const BY_PLAN: [AskSeries; 3] = [
    AskSeries {
        id: "starter",
        name: "Starter",
        values: &[14000.0, 14500.0, 15000.0, 13600.0, 13200.0, 12800.0],
    },
    AskSeries {
        id: "team",
        name: "Team",
        values: &[21000.0, 22000.0, 23500.0, 24000.0, 25500.0, 27000.0],
    },
    AskSeries {
        id: "business",
        name: "Business",
        values: &[18000.0, 19500.0, 21000.0, 23500.0, 26000.0, 29000.0],
    },
];

const BY_REGION: [AskSeries; 3] = [
    AskSeries {
        id: "asia-pacific",
        name: "Asia Pacific",
        values: &[10000.0, 10500.0, 10500.0, 10100.0, 10200.0, 10300.0],
    },
    AskSeries {
        id: "north-america",
        name: "North America",
        values: &[26000.0, 27000.0, 28500.0, 29000.0, 30500.0, 32000.0],
    },
    AskSeries {
        id: "europe",
        name: "Europe",
        values: &[17000.0, 18500.0, 20500.0, 22000.0, 24000.0, 26500.0],
    },
];

struct Canned {
    result: AskResult,
    answer: &'static str,
    keywords: &'static [&'static str],
    follows: Option<&'static str>,
}

static CANNED: [Canned; 5] = [
    Canned {
        result: AskResult {
            id: "fastest-region",
            question: "And by region?",
            series: &BY_REGION,
            focus_id: "europe",
        },
        answer: "By region, Europe grew fastest: from $17K to $26.5K a month since January.",
        keywords: &["region"],
        follows: Some("fastest-plan"),
    },
    Canned {
        result: AskResult {
            id: "losing-region",
            question: "Which region stood still?",
            series: &BY_REGION,
            focus_id: "asia-pacific",
        },
        answer: "By region, Asia Pacific stood still at about $10K a month while the other two grew.",
        keywords: &["region"],
        follows: Some("losing-plan"),
    },
    Canned {
        result: AskResult {
            id: "fastest-plan",
            question: "Which plan grew fastest?",
            series: &BY_PLAN,
            focus_id: "business",
        },
        answer: "Business grew fastest: from $18K to $29K a month since January.",
        keywords: &["grew"],
        follows: None,
    },
    Canned {
        result: AskResult {
            id: "losing-plan",
            question: "Where did we lose ground?",
            series: &BY_PLAN,
            focus_id: "starter",
        },
        answer: "Starter slipped from $14K to $12.8K a month, and has fallen every month since March.",
        keywords: &["lose"],
        follows: None,
    },
    Canned {
        result: AskResult {
            id: "team-june",
            question: "Team revenue in June?",
            series: &BY_PLAN,
            focus_id: "team",
        },
        answer: "Team brought in $27K in June, its best month so far.",
        keywords: &["team"],
        follows: None,
    },
];

const FIRST_ANSWER_ID: &str = "fastest-plan";

const FOLLOW_UP_ID: &str = "fastest-region";

const SECOND_QUESTION_ID: &str = "losing-plan";

const NO_MATCH_HINT: &str =
    "This sample only answers the questions below. Pick one, or type one of them";

const THINK_MS: u64 = 700;

const WORD_MS: u64 = 60;

const ASK: &str = "ask";

fn canned_of(id: &str) -> &'static Canned {
    let canned = CANNED.iter().find(|candidate| candidate.result.id == id);
    canned.unwrap_or(&CANNED[0])
}

fn holds_every(text: &str, keywords: &[&str]) -> bool {
    keywords.iter().all(|keyword| text.contains(keyword))
}

fn is_out_of_turn(candidate: &Canned, current_id: &str) -> bool {
    let Some(follows) = candidate.follows else {
        return false;
    };
    follows != current_id
}

fn match_of(question: &str, current_id: &str) -> Option<&'static Canned> {
    let text = question.to_lowercase();
    CANNED.iter().find(|candidate| {
        if is_out_of_turn(candidate, current_id) {
            return false;
        }
        holds_every(&text, candidate.keywords)
    })
}

fn suggestions_for(current_id: &str) -> Vec<&'static str> {
    let follow_ups = CANNED
        .iter()
        .filter(|candidate| candidate.follows == Some(current_id));
    let others = CANNED.iter().filter(|candidate| {
        let stands_alone = candidate.follows.is_none();
        stands_alone && candidate.result.id != current_id
    });
    let offered = follow_ups.chain(others);
    offered.map(|candidate| candidate.result.question).collect()
}

fn read_time_of(answer: &str) -> f64 {
    let word_count = words_of(answer).len() as u64;
    let writing = word_count * WORD_MS;
    let total = THINK_MS + writing + 2400;
    total as f64
}

fn history_of(asked_ids: &[&'static str]) -> Vec<AskedQuestion> {
    asked_ids
        .iter()
        .copied()
        .map(|id| {
            let asked = canned_of(id);
            AskedQuestion {
                id,
                question: asked.result.question,
            }
        })
        .collect()
}

fn month_labels() -> Vec<String> {
    MONTHS.iter().map(|month| month.to_string()).collect()
}

pub struct Chart15 {
    key: Key,
}

component!(Chart15);
ndekoui_gpui::default_new!(Chart15);

#[allow(dead_code)]
impl Chart15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let first_answer = canned_of(FIRST_ANSWER_ID);
        let question = use_signal(window, cx, String::new);
        let current_id = use_signal(window, cx, || FIRST_ANSWER_ID);
        let asked_ids = use_signal(window, cx, || vec![FIRST_ANSWER_ID]);
        let hint = use_signal(window, cx, || None::<String>);
        let streamer = use_word_stream(window, cx, arrived_stream_of(first_answer.answer));
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let current = canned_of(current_id()).result;
        let history = history_of(&asked_ids.read());
        let suggestions = suggestions_for(current_id());
        let timing = StreamTiming {
            think_ms: THINK_MS,
            word_ms: WORD_MS,
        };
        let remember = {
            let asked_ids = asked_ids.clone();
            move |id: &'static str| {
                asked_ids.with_mut(|asked| {
                    if asked.contains(&id) {
                        return;
                    }
                    asked.push(id);
                });
            }
        };
        let ask = {
            let current_id = current_id.clone();
            let hint = hint.clone();
            let question = question.clone();
            let streamer = streamer.clone();
            move |text: &str| {
                let found = match_of(text, *current_id.peek());
                let Some(found) = found else {
                    hint.set(Some(NO_MATCH_HINT.to_string()));
                    return;
                };
                let id = found.result.id;
                hint.set(None);
                question.set(String::new());
                current_id.set(id);
                remember(id);
                streamer.start(found.answer, timing);
            }
        };
        let revisit = {
            let current_id = current_id.clone();
            let hint = hint.clone();
            let streamer = streamer.clone();
            move |id: &'static str| {
                let asked = canned_of(id);
                hint.set(None);
                current_id.set(asked.result.id);
                streamer.show(arrived_stream_of(asked.answer));
            }
        };
        let change_question = {
            let hint = hint.clone();
            let question = question.clone();
            move |text: String| {
                hint.set(None);
                question.set(text);
            }
        };
        let reset_demo = {
            let hint = hint.clone();
            let question = question.clone();
            let streamer = streamer.clone();
            move || {
                question.set(String::new());
                hint.set(None);
                current_id.set(FIRST_ANSWER_ID);
                asked_ids.set(vec![FIRST_ANSWER_ID]);
                streamer.show(arrived_stream_of(first_answer.answer));
            }
        };
        let follow_up = canned_of(FOLLOW_UP_ID);
        let second_question = canned_of(SECOND_QUESTION_ID);
        let write_question = {
            let question = question.clone();
            move |text: String| question.set(text)
        };
        let first_typing = TypingOptions {
            start_after: 1600.0,
            ..TypingOptions::default()
        };
        let second_typing = TypingOptions {
            start_after: read_time_of(follow_up.answer),
            ..TypingOptions::default()
        };
        let press_lead = PRESS_LEAD_MS as f64;
        let mut steps = typing_steps(follow_up.result.question, write_question, first_typing);
        steps.push(AutoplayStep::new(420.0, {
            let press = press.clone();
            move || press.call(ASK)
        }));
        steps.push(AutoplayStep::new(press_lead, {
            let ask = ask.clone();
            move || {
                ask(follow_up.result.question);
            }
        }));
        steps.extend(typing_steps(
            second_question.result.question,
            write_question,
            second_typing,
        ));
        steps.push(AutoplayStep::new(420.0, move || press.call(ASK)));
        steps.push(AutoplayStep::new(press_lead, {
            let ask = ask.clone();
            let second_question = second_question;
            move || {
                ask(second_question.result.question);
            }
        }));
        steps.push(AutoplayStep::new(
            read_time_of(second_question.answer),
            hold,
        ));
        let options = AutoplayOptions::new()
            .loop_after(1200.0)
            .on_reset(reset_demo);
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        let is_ask_pressed = pressed() == Some(ASK);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(34.0))
                    .w_full()
                    .max_w(rems(32.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                AskData::new(
                    month_labels(),
                    current,
                    streamer.stream(),
                    suggestions,
                    history,
                )
                .title("Ask your data")
                .question(question())
                .on_question_change(change_question)
                .on_ask(move |text: String| ask(&text))
                .on_revisit(revisit)
                .when_some(hint(), |parent, hint| parent.hint(hint))
                .is_ask_pressed(is_ask_pressed),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}
