use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::HtmlDivElement;
use leptos::web_sys::js_sys::{Array, Function, Object, Reflect};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::LoaderIcon;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, INSTANT};
use crate::components::lib::words::{count_of, noun_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use super::parts::copy_label_button::CopyLabelButton;
use super::parts::sql::{SqlTokenKind, sql_tokens_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum QueryTab {
    Result,
    Query,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum QueryStatus {
    Running,
    Done,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum QueryCell {
    Text(&'static str),
    Number(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct QueryError {
    message: &'static str,
    /// The line of the query the message points at, counted from 1.
    line: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct QueryRun {
    title: &'static str,
    sql: &'static str,
    status: QueryStatus,
    columns: &'static [&'static str],
    rows: &'static [[QueryCell; 3]],
    /// How long the query took, in milliseconds.
    ms: Option<u32>,
    error: Option<QueryError>,
}

const SECTION: &str = "bg-card hairline-ring ring-border @container relative flex flex-col gap-3 overflow-hidden rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const RUN_LINE: &str = "bg-primary absolute inset-x-0 top-0 z-10 h-0.5 origin-left";

const TABLE_FRAME: &str =
    "bg-foreground/[0.03] dark:bg-foreground/[0.05] relative overflow-x-auto rounded-lg";

const HEADER_CELL: &str =
    "text-muted-foreground px-3 py-2 font-mono text-xs font-medium whitespace-nowrap";

const ROW: &str = "hairline-t border-border transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-1 starting:opacity-0";

const CELL: &str = "px-3 py-2 whitespace-nowrap tabular-nums";

const CODE: &str = "bg-foreground/[0.04] dark:bg-foreground/[0.06] relative overflow-x-auto rounded-lg py-2 font-mono text-xs leading-5";

const CODE_LINE: &str = "flex min-w-max transition-colors duration-200";

const LINE_NUMBER: &str = "w-9 shrink-0 pe-3 text-end tabular-nums select-none";

const SOURCE: &str = "Postgres, analytics database. Illustrative data";

const COLUMNS: [&str; 3] = ["region", "orders", "revenue_eur"];

const ROWS: [[QueryCell; 3]; 6] = [
    [
        QueryCell::Text("Kinshasa"),
        QueryCell::Number(412),
        QueryCell::Number(184_290),
    ],
    [
        QueryCell::Text("Lubumbashi"),
        QueryCell::Number(268),
        QueryCell::Number(121_640),
    ],
    [
        QueryCell::Text("Nairobi"),
        QueryCell::Number(233),
        QueryCell::Number(98_870),
    ],
    [
        QueryCell::Text("Brussels"),
        QueryCell::Number(190),
        QueryCell::Number(84_320),
    ],
    [
        QueryCell::Text("Goma"),
        QueryCell::Number(141),
        QueryCell::Number(62_115),
    ],
    [
        QueryCell::Text("Lagos"),
        QueryCell::Number(118),
        QueryCell::Number(51_480),
    ],
];

const REVENUE_SQL: &str = concat!(
    "SELECT region,\n",
    "       COUNT(*) AS orders,\n",
    "       SUM(total_eur) AS revenue_eur\n",
    "FROM orders\n",
    "WHERE placed_at >= '2026-07-01'\n",
    "  AND placed_at < '2026-10-01'\n",
    "GROUP BY region\n",
    "ORDER BY revenue_eur DESC;",
);

const BROKEN_SQL: &str = concat!(
    "SELECT region,\n",
    "       SUM(total_eur) AS revenue_eur\n",
    "FORM orders\n",
    "WHERE placed_at >= '2026-07-01'\n",
    "GROUP BY region;",
);

const RUNNING_REVENUE: QueryRun = QueryRun {
    title: "Revenue by region, Q3",
    sql: REVENUE_SQL,
    status: QueryStatus::Running,
    columns: &COLUMNS,
    rows: &[],
    ms: None,
    error: None,
};

const DONE_REVENUE: QueryRun = QueryRun {
    status: QueryStatus::Done,
    rows: &ROWS,
    ms: Some(38),
    ..RUNNING_REVENUE
};

const RUNNING_BROKEN: QueryRun = QueryRun {
    title: "Revenue by region, second try",
    sql: BROKEN_SQL,
    status: QueryStatus::Running,
    columns: &COLUMNS,
    rows: &[],
    ms: None,
    error: None,
};

const FAILED_BROKEN: QueryRun = QueryRun {
    status: QueryStatus::Error,
    error: Some(QueryError {
        message: "syntax error at or near \"FORM\"",
        line: 3,
    }),
    ..RUNNING_BROKEN
};

/// motion's default `easeOut`, which the bar's exit takes.
const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const PROGRESS_START: Target = Target {
    css: &[("opacity", "1"), ("transform", "scaleX(0.05)")],
    ..Target::NONE
};

const PROGRESS_RUNNING: Target = Target {
    css: &[("opacity", "1"), ("transform", "scaleX(0.85)")],
    ..Target::NONE
};

const PROGRESS_DONE: Target = Target {
    css: &[("opacity", "0"), ("transform", "scaleX(1)")],
    ..Target::NONE
};

const PROGRESS_MOTION: PresenceMotion = PresenceMotion {
    initial: PROGRESS_START,
    animate: PROGRESS_RUNNING,
    exit: PROGRESS_DONE,
    transition: Transition::tween(1.4, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: Transition::tween(0.25, EASE_OUT),
    exit_delay: 0.0,
};

const STILL_PROGRESS_MOTION: PresenceMotion = PresenceMotion {
    transition: INSTANT,
    ..PROGRESS_MOTION
};

const NUDGE_PX: [f64; 5] = [0.0, -4.0, 4.0, -2.0, 0.0];

const NUDGE_MS: f64 = 300.0;

const NUDGE_EASE: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const ROW_MS: f64 = 130.0;

const COPIED_MS: f64 = 1500.0;

const LOOP_AFTER_MS: f64 = 3000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct QueryState {
    run: QueryRun,
    shown_rows: usize,
    tab: QueryTab,
    is_query_copied: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum QueryAction {
    Finish,
    Row,
    Tab(QueryTab),
    Copied(bool),
    Retry,
    Fail,
    Hold,
}

type QueryStep = SessionStep<QueryState, QueryAction>;

const INITIAL: QueryState = QueryState {
    run: RUNNING_REVENUE,
    shown_rows: 0,
    tab: QueryTab::Result,
    is_query_copied: false,
};

const RESTING: QueryState = QueryState {
    run: DONE_REVENUE,
    shown_rows: ROWS.len(),
    tab: QueryTab::Result,
    is_query_copied: false,
};

fn reducer(state: &QueryState, action: &QueryAction) -> QueryState {
    let current = *state;
    match *action {
        QueryAction::Finish => QueryState {
            run: DONE_REVENUE,
            ..current
        },
        QueryAction::Row => {
            let shown_rows = current.shown_rows + 1;
            QueryState {
                shown_rows,
                ..current
            }
        }
        QueryAction::Tab(tab) => QueryState { tab, ..current },
        QueryAction::Copied(is_query_copied) => QueryState {
            is_query_copied,
            ..current
        },
        QueryAction::Retry => QueryState {
            run: RUNNING_BROKEN,
            shown_rows: 0,
            ..current
        },
        QueryAction::Fail => QueryState {
            run: FAILED_BROKEN,
            ..current
        },
        QueryAction::Hold => current,
    }
}

fn row_steps() -> Vec<QueryStep> {
    let rows = 0..ROWS.len();
    rows.map(|_| SessionStep::new(ROW_MS, QueryAction::Row))
        .collect()
}

fn script() -> Vec<QueryStep> {
    let mut steps = vec![SessionStep::new(1500.0, QueryAction::Finish)];
    steps.extend(row_steps());
    steps.extend([
        SessionStep::new(1800.0, QueryAction::Tab(QueryTab::Query)).by(StepBy::Demo),
        SessionStep::new(1500.0, QueryAction::Copied(true))
            .by(StepBy::Demo)
            .press("copy"),
        SessionStep::new(COPIED_MS, QueryAction::Copied(false)),
        SessionStep::new(900.0, QueryAction::Tab(QueryTab::Result)).by(StepBy::Demo),
        SessionStep::new(1200.0, QueryAction::Retry),
        SessionStep::new(1100.0, QueryAction::Fail),
        SessionStep::new(1500.0, QueryAction::Tab(QueryTab::Query)).by(StepBy::Demo),
        SessionStep::new(3800.0, QueryAction::Hold),
    ]);
    steps
}

fn tab_value_of(tab: QueryTab) -> &'static str {
    match tab {
        QueryTab::Result => "result",
        QueryTab::Query => "query",
    }
}

fn tab_of(value: &str) -> Option<QueryTab> {
    match value {
        "result" => Some(QueryTab::Result),
        "query" => Some(QueryTab::Query),
        _ => None,
    }
}

fn status_key_of(status: QueryStatus) -> &'static str {
    match status {
        QueryStatus::Running => "running",
        QueryStatus::Done => "done",
        QueryStatus::Error => "error",
    }
}

fn badge_label_of(status: QueryStatus) -> &'static str {
    match status {
        QueryStatus::Running => "Running",
        QueryStatus::Done => "Done",
        QueryStatus::Error => "Failed",
    }
}

fn badge_variant_of(status: QueryStatus) -> BadgeVariant {
    match status {
        QueryStatus::Running => BadgeVariant::Info,
        QueryStatus::Done => BadgeVariant::Success,
        QueryStatus::Error => BadgeVariant::Destructive,
    }
}

fn token_tone_of(kind: SqlTokenKind) -> &'static str {
    match kind {
        SqlTokenKind::Keyword => "text-primary-ink",
        SqlTokenKind::Function => "text-info-foreground",
        SqlTokenKind::String => "text-success-foreground",
        SqlTokenKind::Number => "text-warning-foreground",
        SqlTokenKind::Comment => "text-muted-foreground",
        SqlTokenKind::Plain => "text-foreground",
    }
}

fn grouped_of(value: u32) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(f64::from(value))
}

fn format_cell(cell: &QueryCell) -> String {
    match cell {
        QueryCell::Text(text) => text.to_string(),
        QueryCell::Number(number) => grouped_of(*number),
    }
}

fn plain_text_of(cell: &QueryCell) -> String {
    match cell {
        QueryCell::Text(text) => text.to_string(),
        QueryCell::Number(number) => number.to_string(),
    }
}

fn csv_cell_of(cell: &QueryCell) -> String {
    let text = plain_text_of(cell);
    let needs_quotes = text.contains(['"', ',', '\n']);
    if !needs_quotes {
        return text;
    }
    let escaped = text.replace('"', "\"\"");
    format!("\"{escaped}\"")
}

fn csv_of(columns: &[&str], rows: &[[QueryCell; 3]]) -> String {
    let mut lines = vec![columns.join(",")];
    for row in rows {
        let cells: Vec<String> = row.iter().map(csv_cell_of).collect();
        lines.push(cells.join(","));
    }
    lines.join("\n")
}

fn align_of(cell: Option<&QueryCell>) -> &'static str {
    let is_number = matches!(cell, Some(QueryCell::Number(_)));
    if is_number {
        return "text-end";
    }
    "text-start"
}

fn line_surface_of(is_error_line: bool) -> &'static str {
    if is_error_line {
        return "bg-destructive/10";
    }
    "bg-transparent"
}

fn line_number_tone_of(is_error_line: bool) -> &'static str {
    if is_error_line {
        return "text-destructive-ink";
    }
    "text-muted-foreground"
}

fn progress_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STILL_PROGRESS_MOTION;
    }
    PROGRESS_MOTION
}

/// The error a run shows: only a failed run has one.
fn shown_error_of(run: &QueryRun) -> Option<QueryError> {
    let has_failed = run.status == QueryStatus::Error;
    if !has_failed {
        return None;
    }
    run.error
}

fn error_line_of(run: &QueryRun) -> Option<usize> {
    let error = run.error;
    error.map(|error| error.line)
}

/// The alignment of a column's header: the alignment of its first shown
/// cell, the start while no row has come.
fn header_align_of(rows: &[[QueryCell; 3]], visible_count: usize, index: usize) -> &'static str {
    if visible_count == 0 {
        return align_of(None);
    }
    let first_row = rows.first();
    let first_cell = first_row.and_then(|row| row.get(index));
    align_of(first_cell)
}

fn announcement_of(run: &QueryRun) -> String {
    if run.status == QueryStatus::Running {
        return "Running the query".to_string();
    }
    if run.status == QueryStatus::Error {
        let line = error_line_of(run).unwrap_or_default();
        return format!("The query failed on line {line}");
    }
    let rows = count_of(run.rows.len(), "row", None);
    let ms = run.ms.unwrap_or_default();
    format!("The query returned {rows} in {ms} milliseconds")
}

fn set_text(target: &Object, key: &str, text: &str) {
    let key = JsValue::from_str(key);
    let value = JsValue::from_str(text);
    let _ = Reflect::set(target, &key, &value);
}

fn nudge_frame_of(offset: f64) -> Object {
    let frame = Object::new();
    let transform = format!("translateX({offset}px)");
    set_text(&frame, "transform", &transform);
    set_text(&frame, "easing", NUDGE_EASE);
    frame
}

/// Shakes the notice once from side to side with the Web Animations API, as
/// motion plays `x: [0, -4, 4, -2, 0]`, each step on the same curve.
fn play_nudge(element: &HtmlDivElement) {
    let keyframes = Array::new();
    for offset in NUDGE_PX {
        let frame = nudge_frame_of(offset);
        keyframes.push(&frame);
    }
    let options = Object::new();
    let duration_key = JsValue::from_str("duration");
    let duration = JsValue::from_f64(NUDGE_MS);
    let _ = Reflect::set(&options, &duration_key, &duration);
    let target: &JsValue = element.as_ref();
    let animate_key = JsValue::from_str("animate");
    let method = Reflect::get(target, &animate_key);
    let Ok(method) = method else {
        return;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = method.call2(target, &keyframes, &options);
}

/// The cells of one row of the result.
fn cells_of(row: &[QueryCell; 3]) -> impl IntoView {
    row.iter()
        .map(|cell| {
            let classes = cn(&[CELL, align_of(Some(cell))]);
            let text = format_cell(cell);
            view! { <td class=classes>{text}</td> }
        })
        .collect_view()
}

/// The thin bar across the top that grows while the query runs.
#[component]
fn RunLine(#[prop(into)] is_running: Signal<bool>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || progress_motion_of(should_reduce_motion.get()));
    let presence = use_presence(is_running, motion);
    view! {
        <Show when=move || presence.is_mounted()>
            <span
                aria-hidden="true"
                class=RUN_LINE
                style=move || presence.style()
                node_ref=presence.node()
            ></span>
        </Show>
    }
}

/// The rows of a result as they arrive, numbers aligned to the end.
#[component]
fn ResultTable(
    columns: &'static [&'static str],
    rows: &'static [[QueryCell; 3]],
    #[prop(into)] shown_rows: Signal<usize>,
) -> impl IntoView {
    let visible_count = Memo::new(move |_| {
        let shown = shown_rows.get();
        shown.min(rows.len())
    });
    let headers = columns
        .iter()
        .enumerate()
        .map(|(index, column)| {
            let classes = move || {
                let align = header_align_of(rows, visible_count.get(), index);
                cn(&[HEADER_CELL, align])
            };
            view! {
                <th scope="col" class=classes>
                    {*column}
                </th>
            }
        })
        .collect_view();
    let body_rows = move || 0..visible_count.get();
    view! {
        <div class=TABLE_FRAME>
            <table class="w-full text-[13px]">
                <thead>
                    <tr>{headers}</tr>
                </thead>
                <tbody>
                    <For each=body_rows key=|index| *index let:row_index>
                        <tr class=ROW>{rows.get(row_index).map(cells_of)}</tr>
                    </For>
                </tbody>
            </table>
        </div>
    }
}

/// How many rows came back, and how long the query took.
#[component]
fn ResultFooter(#[prop(into)] run: Signal<QueryRun>) -> impl IntoView {
    let row_count = Memo::new(move |_| run.get().rows.len());
    let count_value = Signal::derive(move || row_count.get() as f64);
    let noun = move || {
        let word = noun_of(row_count.get(), "row", None);
        format!(" {word}")
    };
    let ms = Signal::derive(move || {
        let taken = run.get().ms.unwrap_or_default();
        f64::from(taken)
    });
    view! {
        <p class="text-muted-foreground flex flex-wrap items-center gap-x-1.5 px-1 text-xs">
            <span class="tabular-nums">
                <MotionNumber value=count_value />
                {noun}
            </span>
            <span aria-hidden="true">"·"</span>
            <span class="tabular-nums">
                <MotionNumber value=ms />
                " ms"
            </span>
        </p>
    }
}

/// Says where the query failed, with a way to see that line.
#[component]
fn ErrorNotice(error: QueryError, on_show_line: Callback<()>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let node = NodeRef::<Div>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        if should_reduce_motion.get_untracked() {
            return;
        }
        play_nudge(&element);
    });
    let line = error.line;
    view! {
        <div
            node_ref=node
            class="bg-destructive/10 flex flex-col gap-2 rounded-lg p-3"
            style="transform:none"
        >
            <p class="text-destructive-ink text-[13px] font-medium">
                {format!("The query failed on line {line}")}
            </p>
            <p class="text-destructive-ink font-mono text-xs leading-5 break-words">
                {error.message}
            </p>
            <div>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_| on_show_line.run(())
                >
                    {format!("Show line {line}")}
                </Button>
            </div>
        </div>
    }
}

/// One line of the query, its number and its coloured pieces.
#[component]
fn CodeLine(
    number: usize,
    line: &'static str,
    #[prop(into)] error_line: Signal<Option<usize>>,
) -> impl IntoView {
    let is_error_line = Memo::new(move |_| error_line.get() == Some(number));
    let line_classes = move || cn(&[CODE_LINE, line_surface_of(is_error_line.get())]);
    let number_classes = move || cn(&[LINE_NUMBER, line_number_tone_of(is_error_line.get())]);
    let tokens = sql_tokens_of(line)
        .into_iter()
        .map(|token| view! { <span class=token_tone_of(token.kind)>{token.text}</span> })
        .collect_view();
    view! {
        <div class=line_classes>
            <span aria-hidden="true" class=number_classes>
                {number}
            </span>
            <span class="pe-3 whitespace-pre">
                {tokens}
                <Show when=move || is_error_line.get()>
                    <span class="sr-only">" (the error is on this line)"</span>
                </Show>
            </span>
        </div>
    }
}

/// The query, line by line, the failing line marked.
#[component]
fn QueryCode(
    #[prop(into)] sql: Signal<&'static str>,
    #[prop(into)] error_line: Signal<Option<usize>>,
) -> impl IntoView {
    let lines = move || {
        sql.get()
            .split('\n')
            .enumerate()
            .map(|(index, line)| {
                let number = index + 1;
                view! { <CodeLine number=number line=line error_line=error_line /> }
            })
            .collect_view()
    };
    view! { <div class=CODE>{lines}</div> }
}

/// A query's result: its status, the rows as they arrive or the error, and
/// the query itself, with ways to copy both.
#[component]
fn QueryResult(
    #[prop(into)] run: Signal<QueryRun>,
    #[prop(into)] shown_rows: Signal<usize>,
    #[prop(into)] tab: Signal<QueryTab>,
    on_tab_change: Callback<QueryTab>,
    #[prop(into)] is_query_copied: Signal<bool>,
    #[prop(into)] is_copy_pressed: Signal<bool>,
) -> impl IntoView {
    let status = Memo::new(move |_| run.get().status);
    let is_running = Signal::derive(move || status.get() == QueryStatus::Running);
    let is_done = Memo::new(move |_| status.get() == QueryStatus::Done);
    let error = Memo::new(move |_| shown_error_of(&run.get()));
    let error_line = Memo::new(move |_| error_line_of(&run.get()));
    let sql = Memo::new(move |_| run.get().sql);
    let sql_text = Signal::derive(move || sql.get().to_string());
    let csv = Signal::derive(move || {
        let current = run.get();
        csv_of(current.columns, current.rows)
    });
    let title = move || run.get().title;
    let status_key = Signal::derive(move || status_key_of(status.get()).to_string());
    let tab_value = Signal::derive(move || tab_value_of(tab.get()).to_string());
    let change_tab = Callback::new(move |value: String| {
        let Some(next) = tab_of(&value) else {
            return;
        };
        on_tab_change.run(next);
    });
    let show_error_line = Callback::new(move |()| on_tab_change.run(QueryTab::Query));
    let badge = move || {
        let current = status.get();
        view! { <Badge variant=badge_variant_of(current)>{badge_label_of(current)}</Badge> }
    };
    let error_notice = move || {
        error
            .get()
            .map(|shown| view! { <ErrorNotice error=shown on_show_line=show_error_line /> })
    };
    view! {
        <section aria-label="Query result" class=SECTION>
            <RunLine is_running=is_running />
            <header class="flex items-center gap-3">
                <BrandTile brand=BrandSlug::PostgreSql size=BrandTileSize::Lg />
                <div class="flex min-w-0 flex-1 flex-col">
                    <h3 class="truncate text-sm font-medium">{title}</h3>
                    <p class="text-muted-foreground truncate text-xs">{SOURCE}</p>
                </div>
                <Swap swap_key=status_key>{badge}</Swap>
            </header>
            <Tabs value=tab_value default_value="result" on_value_change=change_tab class="gap-3">
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <TabsList variant=TabsListVariant::Segmented attr:aria-label="Query view">
                        <TabsTab value="result">"Result"</TabsTab>
                        <TabsTab value="query">"Query"</TabsTab>
                    </TabsList>
                    <div class="flex flex-wrap items-center gap-2">
                        <Show when=move || is_done.get()>
                            <CopyLabelButton text=csv label="Copy as CSV" />
                        </Show>
                        <CopyLabelButton
                            text=sql_text
                            label="Copy query"
                            is_copied=is_query_copied
                            is_pressed=is_copy_pressed
                        />
                    </div>
                </div>
                <TabsPanel value="result" class="min-h-[16rem]">
                    <div class="flex flex-col gap-2">
                        <Show when=move || is_running.get()>
                            <p class="text-muted-foreground flex items-center gap-2 px-1 text-xs">
                                <LoaderIcon class="size-3.5 animate-spin" />
                                "Running the query"
                            </p>
                        </Show>
                        {error_notice}
                        <Show when=move || is_done.get()>
                            <ResultTable columns=&COLUMNS rows=&ROWS shown_rows=shown_rows />
                            <ResultFooter run=run />
                        </Show>
                    </div>
                </TabsPanel>
                <TabsPanel value="query" class="min-h-[16rem]">
                    <QueryCode sql=sql error_line=error_line />
                </TabsPanel>
            </Tabs>
        </section>
    }
}

/// A SQL query that runs, returns its rows one by one, then fails on a
/// second try: the result and the query sit in two tabs, the failing line
/// marked, and the demonstration copies the query.
#[component]
pub fn Answer08() -> impl IntoView {
    let config = SessionConfig::new(reducer, INITIAL, RESTING, script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let pressed = session.pressed;
    let act = session.act;
    let run = Memo::new(move |_| state.get().run);
    let shown_rows = Memo::new(move |_| state.get().shown_rows);
    let tab = Memo::new(move |_| state.get().tab);
    let is_query_copied = Memo::new(move |_| state.get().is_query_copied);
    let is_copy_pressed = Memo::new(move |_| pressed.get() == Some("copy"));
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        has_finished && !is_autoplaying.get()
    });
    let announcement = Signal::derive(move || {
        let line = announcement_of(&run.get());
        spoken_unless(is_autoplaying.get(), &line).to_string()
    });
    let change_tab = Callback::new(move |next: QueryTab| act.run(QueryAction::Tab(next)));
    use_kept_height(session.node_ref);
    view! {
        <div
            node_ref=session.node_ref
            class="flex min-h-[32rem] w-full max-w-[40rem] flex-col gap-2"
        >
            <ClockGate is_active=session.is_in_view>
                <QueryResult
                    run=run
                    shown_rows=shown_rows
                    tab=tab
                    on_tab_change=change_tab
                    is_query_copied=is_query_copied
                    is_copy_pressed=is_copy_pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=session.restart />
            </div>
            <LiveRegion message=announcement />
        </div>
    }
}
