use leptos::prelude::*;

use super::parts::axis::{AxisLabel, LabelAlign, TickFormat};
use super::parts::chart_card::ChartCard;
use super::parts::chip_button::ChipButton;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::format::format_usd;
use super::parts::legend::{Legend, LegendEntry};
use super::parts::morph_path::{LINE_STROKE, MorphPath};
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
use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps,
};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, spoken_unless, use_press};
use crate::components::ui::live_region::LiveRegion;

#[derive(Clone, Copy, Debug, PartialEq)]
struct AskSeries {
    id: &'static str,
    name: &'static str,
    /// One value per label.
    values: &'static [f64],
}

/// What the chart draws for one question.
#[derive(Clone, Copy, Debug, PartialEq)]
struct AskResult {
    id: &'static str,
    question: &'static str,
    /// The lines the chart draws for this question, and the one its answer is about.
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

/// The plot lays nothing out by its width: the frame measures it all the same.
const UNMEASURED_WIDTH: f64 = 0.0;

const FOCUS_COLOR: &str = "var(--primary)";

/// The lines an answer is not about step back to a quarter of the text colour.
const MUTED_COLOR: &str = "color-mix(in oklab, var(--foreground) 22%, transparent)";

fn color_of(series: &AskSeries, focus_id: &str) -> &'static str {
    if series.id == focus_id {
        return FOCUS_COLOR;
    }
    MUTED_COLOR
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

fn line_path_at(result: &AskResult, index: usize, scale: &Scale) -> String {
    let entry = result.series.get(index);
    let Some(entry) = entry else {
        return String::new();
    };
    line_path_for(entry, scale)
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
            color: color_of(entry, result.focus_id).to_string(),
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

fn id_of(result: &AskResult) -> &'static str {
    result.id
}

fn question_of(result: &AskResult) -> &'static str {
    result.question
}

fn status_of(answer: &WordStream) -> StreamStatus {
    answer.status
}

fn words_in(answer: &WordStream) -> Vec<String> {
    answer.words.clone()
}

fn shown_of(answer: &WordStream) -> usize {
    answer.shown
}

/// Lines are keyed by their place in the result, not by their series: a follow-up brings other
/// series, and each line then reshapes into the one that takes its place instead of being replaced.
/// The line the answer is about is drawn once more on top, in colour.
#[component]
fn AnswerLines(
    #[prop(into)] result: Signal<AskResult>,
    #[prop(into)] scale: Signal<Scale>,
) -> impl IntoView {
    let indices = move || {
        let count = result.with(|result| result.series.len());
        (0..count).collect::<Vec<_>>()
    };
    let muted_stroke = format!("stroke:{MUTED_COLOR}");
    let line_at = move |index: usize| {
        let d = Signal::derive(move || {
            let scale = scale.get();
            result.with(|result| line_path_at(result, index, &scale))
        });
        let style = muted_stroke.clone();
        view! { <MorphPath d=d class=LINE_STROKE style=style /> }
    };
    let focus = Memo::new(move |_| result.with(focus_of));
    let has_focus = Memo::new(move |_| focus.with(Option::is_some));
    let focus_line = move || {
        has_focus.get().then(|| {
            let d = Signal::derive(move || {
                let scale = scale.get();
                let focus = focus.get();
                focus
                    .map(|entry| line_path_for(&entry, &scale))
                    .unwrap_or_default()
            });
            let style = format!("stroke:{FOCUS_COLOR}");
            view! { <MorphPath d=d class=LINE_STROKE style=style /> }
        })
    };
    view! {
        <PathLayer height=PLOT_HEIGHT>
            <For each=indices key=|index| *index children=line_at />
            {focus_line}
        </PathLayer>
    }
}

/// A question about the data, an answer that streams in, and the lines it is about drawn in
/// colour. Suggestions and the questions already asked sit under the field.
#[component]
fn AskData(
    #[prop(into)] title: String,
    /// One label per position: what the readout names and the axis writes.
    labels: Vec<String>,
    /// What the chart draws now. A new result reshapes the same lines.
    #[prop(into)]
    result: Signal<AskResult>,
    /// The line that answers the question, as it arrives.
    #[prop(into)]
    answer: Signal<WordStream>,
    #[prop(into)] question: Signal<String>,
    on_question_change: Callback<String>,
    on_ask: Callback<String>,
    /// Questions offered under the field. A follow-up to the current answer comes first.
    #[prop(into)]
    suggestions: Signal<Vec<&'static str>>,
    /// The questions already asked, to go back to one of them.
    #[prop(into)]
    history: Signal<Vec<AskedQuestion>>,
    on_revisit: Callback<&'static str>,
    /// Said under the field when a question has no answer: what to try next.
    #[prop(into)]
    hint: Signal<Option<String>>,
    /// Shows Ask held down, for a demonstration that presses it.
    #[prop(into)]
    is_ask_pressed: Signal<bool>,
) -> impl IntoView {
    let has_asked = RwSignal::new(false);
    let plot_width = use_plot_width(UNMEASURED_WIDTH);
    let scale = Memo::new(move |_| result.with(|result| scale_of(result.series)));
    let count = labels.len();
    let last_index = count.saturating_sub(1);
    let reading = use_reading(
        Signal::stored(count),
        last_index,
        Signal::stored(None),
        None,
    );
    let axis_labels = axis_labels_of(&labels);
    let labels = StoredValue::new(labels);
    let shown_label = Signal::derive(move || {
        let index = reading.shown_index();
        labels.with_value(|labels| labels.get(index).cloned().unwrap_or_default())
    });
    let result_id = Memo::new(move |_| result.with(id_of));
    let result_question = Memo::new(move |_| result.with(question_of));
    let status = Memo::new(move |_| answer.with(status_of));
    let is_streaming = Signal::derive(move || status.get() == StreamStatus::Streaming);
    let is_thinking = Memo::new(move |_| status.get() == StreamStatus::Thinking);
    let words = Memo::new(move |_| answer.with(words_in));
    let shown = Memo::new(move |_| answer.with(shown_of));
    let is_ask_disabled = Signal::derive(move || {
        let has_question = question.with(|question| !question.trim().is_empty());
        let can_ask = has_question && !is_thinking.get();
        !can_ask
    });
    let spoken_answer = Memo::new(move |_| answer.with(spoken_stream_of));
    let spoken = Signal::derive(move || {
        let said = hint.get().unwrap_or_else(|| spoken_answer.get());
        let is_demonstrating = !has_asked.get();
        spoken_unless(is_demonstrating, &said).to_string()
    });
    let summary = Signal::derive(move || {
        let question = result_question.get();
        let spoken_answer = spoken_answer.get();
        format!("{question} {spoken_answer}")
    });
    let plot_label = Signal::derive(move || {
        let question = result_question.get();
        format!("{question} Use the arrow keys to read each position.")
    });
    let legend = Signal::derive(move || result.with(legend_of));
    let rows = Signal::derive(move || {
        result.with(|result| labels.with_value(|labels| rows_of(labels, result)))
    });
    let columns = Signal::derive(move || result.with(columns_of));
    let caption = Signal::derive(move || result_question.get().to_string());
    let spoken_reading = Signal::derive(move || {
        let index = reading.shown_index();
        let label = shown_label.get();
        let said = result.with(|result| spoken_reading_of(result, index, &label));
        reading_aloud(reading.is_reading_by_keys(), said)
    });
    // An answer is said aloud once a person has asked for one: a demonstration stays silent.
    let ask_by_hand = Callback::new(move |text: String| {
        has_asked.set(true);
        on_ask.run(text);
    });
    let revisit = move |id: &'static str| {
        has_asked.set(true);
        on_revisit.run(id);
    };
    let answer_line = move || {
        let is_shown = !is_thinking.get();
        // A new result mounts its words afresh, so they fade in again.
        result_id.track();
        is_shown.then(|| {
            view! { <StreamedWords words=words shown=shown is_streaming=is_streaming /> }
        })
    };
    let reading_line = move || {
        is_thinking.get().then(|| {
            view! { <span class="text-muted-foreground font-normal">"Reading the data"</span> }
        })
    };
    let suggestion_chip = move |suggestion: &'static str| {
        let ask = Callback::new(move |()| ask_by_hand.run(suggestion.to_string()));
        view! { <ChipButton on_click=ask>{suggestion}</ChipButton> }
    };
    let asked_chip = move |asked: AskedQuestion| {
        let is_current = Signal::derive(move || result_id.get() == asked.id);
        let go_back = Callback::new(move |()| revisit(asked.id));
        view! {
            <ChipButton is_current=is_current on_click=go_back>
                {asked.question}
            </ChipButton>
        }
    };
    let has_history = Memo::new(move |_| history.with(|history| history.len() > 1));
    let history_row = move || {
        has_history.get().then(|| {
            view! {
                <div class="flex flex-wrap items-center gap-1.5">
                    <span class="text-muted-foreground text-xs">"Asked"</span>
                    <For each=move || history.get() key=|asked| asked.id children=asked_chip />
                </div>
            }
        })
    };
    let readout_ratio = Signal::derive(move || {
        let index = reading.shown_index();
        column_center_of(index, count.max(1))
    });
    let readout_top = Signal::derive(move || {
        let index = reading.shown_index();
        let scale = scale.get();
        result.with(|result| highest_top_of(result.series, index, &scale))
    });
    let is_readout_shown = Signal::derive(move || {
        let has_positions = count > 0;
        reading.is_active() && has_positions
    });
    let is_gliding = Signal::derive(move || reading.is_gliding());
    let dots = move || {
        let index = reading.shown_index();
        let scale = scale.get();
        let result = result.get();
        result
            .series
            .iter()
            .map(|entry| {
                let top = top_at(entry, index, &scale);
                let color = color_of(entry, result.focus_id).to_string();
                view! { <ReadoutDot top=top color=color /> }
            })
            .collect_view()
    };
    let readout_rows = move || {
        let index = reading.shown_index();
        let result = result.get();
        result
            .series
            .iter()
            .map(|entry| {
                let value = formatted_at(entry, index);
                let color = color_of(entry, result.focus_id).to_string();
                view! { <ReadoutRow value=value name=entry.name color=color /> }
            })
            .collect_view()
    };
    let format_tick: TickFormat = format_usd;
    view! {
        <ChartCard title=title note="Illustrative" summary=summary class="w-full">
            <div class="flex flex-col gap-2">
                <QuestionForm
                    value=question
                    on_value_change=on_question_change
                    on_submit=ask_by_hand
                    label="Ask a question about this data"
                    placeholder="Ask about revenue"
                    submit_label="Ask"
                    is_submit_disabled=is_ask_disabled
                    is_submit_pressed=is_ask_pressed
                    hint=hint
                />
                <div role="group" aria-label="Questions to try" class="flex flex-wrap gap-1.5">
                    <For each=move || suggestions.get() key=|suggestion| *suggestion children=suggestion_chip />
                </div>
            </div>
            <p class="min-h-10 text-sm leading-5 font-medium text-pretty">
                {reading_line}
                {answer_line}
            </p>
            <PlotFrame
                label=plot_label
                scale=scale
                height=PLOT_HEIGHT
                format_tick=format_tick
                axis_labels=axis_labels
                axis_align=LabelAlign::Center
                plot_width=plot_width
                reading=reading
            >
                <AnswerLines result=result scale=scale />
                <Readout
                    ratio=readout_ratio
                    top=readout_top
                    is_visible=is_readout_shown
                    is_gliding=is_gliding
                    marks=move || dots
                >
                    <ReadoutTitle>{shown_label}</ReadoutTitle>
                    {readout_rows}
                </Readout>
            </PlotFrame>
            <Legend entries=legend label="Series, the one in colour is the answer" />
            {history_row}
            <LiveRegion message=spoken />
            <LiveRegion message=spoken_reading />
            <DataTable caption=caption columns=columns rows=rows />
        </ChartCard>
    }
    .into_any()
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
    /// Words a typed question has to hold to get this answer.
    keywords: &'static [&'static str],
    /// A follow-up only answers after the question it follows.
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

/// The answer to a typed question: a follow-up of the current answer first, then any question it
/// names.
fn match_of(question: &str, current_id: &str) -> Option<&'static Canned> {
    let text = question.to_lowercase();
    CANNED.iter().find(|candidate| {
        if is_out_of_turn(candidate, current_id) {
            return false;
        }
        holds_every(&text, candidate.keywords)
    })
}

/// The follow-up of the current answer when it has one, then the other questions that stand alone.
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

/// Questions about revenue answered in a line that streams in, with the lines the answer is about
/// drawn in colour. The demonstration asks a follow-up by region, then where ground was lost.
#[component]
pub fn Chart15() -> impl IntoView {
    let first_answer = canned_of(FIRST_ANSWER_ID);
    let question = RwSignal::new(String::new());
    let current_id = RwSignal::new(FIRST_ANSWER_ID);
    let asked_ids = RwSignal::new(vec![FIRST_ANSWER_ID]);
    let hint = RwSignal::new(None::<String>);
    let streamer = use_word_stream(arrived_stream_of(first_answer.answer));
    let (pressed, press) = use_press::<&'static str>();
    let current = Signal::derive(move || canned_of(current_id.get()).result);
    let history = Signal::derive(move || asked_ids.with(|asked_ids| history_of(asked_ids)));
    let suggestions = Signal::derive(move || suggestions_for(current_id.get()));
    let timing = StreamTiming {
        think_ms: THINK_MS,
        word_ms: WORD_MS,
    };
    let remember = move |id: &'static str| {
        asked_ids.update(|asked| {
            if asked.contains(&id) {
                return;
            }
            asked.push(id);
        });
    };
    let ask = move |text: &str| {
        let found = match_of(text, current_id.get_untracked());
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
    };
    let revisit = move |id: &'static str| {
        let asked = canned_of(id);
        hint.set(None);
        current_id.set(asked.result.id);
        streamer.show(arrived_stream_of(asked.answer));
    };
    let change_question = move |text: String| {
        hint.set(None);
        question.set(text);
    };
    let reset_demo = move || {
        question.set(String::new());
        hint.set(None);
        current_id.set(FIRST_ANSWER_ID);
        asked_ids.set(vec![FIRST_ANSWER_ID]);
        streamer.show(arrived_stream_of(first_answer.answer));
    };
    let follow_up = canned_of(FOLLOW_UP_ID);
    let second_question = canned_of(SECOND_QUESTION_ID);
    let write_question = Callback::new(move |text: String| question.set(text));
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
    steps.push(AutoplayStep::new(420.0, move || press.run(ASK)));
    steps.push(AutoplayStep::new(press_lead, move || {
        ask(follow_up.result.question);
    }));
    steps.extend(typing_steps(
        second_question.result.question,
        write_question,
        second_typing,
    ));
    steps.push(AutoplayStep::new(420.0, move || press.run(ASK)));
    steps.push(AutoplayStep::new(press_lead, move || {
        ask(second_question.result.question);
    }));
    steps.push(AutoplayStep::new(
        read_time_of(second_question.answer),
        hold,
    ));
    let options = AutoplayOptions::new()
        .loop_after(1200.0)
        .on_reset(reset_demo);
    let demo = use_chart_demo(steps, options);
    let is_ask_pressed = Signal::derive(move || pressed.get() == Some(ASK));
    let on_question_change = Callback::new(change_question);
    let on_ask = Callback::new(move |text: String| ask(&text));
    let on_revisit = Callback::new(revisit);
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[34rem] w-full max-w-[32rem]">
            <AskData
                title="Ask your data"
                labels=month_labels()
                result=current
                answer=streamer.stream()
                question=question
                on_question_change=on_question_change
                on_ask=on_ask
                suggestions=suggestions
                history=history
                on_revisit=on_revisit
                hint=hint
                is_ask_pressed=is_ask_pressed
            />
        </div>
    }
}
