use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::LoaderIcon;
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::motion_number::MotionNumber;
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::brand_logos::BrandSlug;
use crate::components::demonstration::spoken_unless;
use crate::components::motion_presets::{EASE_OUT_STRONG, INSTANT};
use crate::components::words::{count_of, noun_of};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::brand_tile::{BrandTile, BrandTileSize};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::live_duration::ClockGate;
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;
use crate::components::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use self::parts::copy_label_button::CopyLabelButton;
use self::parts::sql::{SqlTokenKind, sql_tokens_of};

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

/// Where the script takes the mark of the notice it shakes.
const MARK_SLOT: &str = "__MARK__";

/// Shakes the notice once from side to side with the Web Animations API,
/// as motion plays `x: [0, -4, 4, -2, 0]`, each step on the same curve. The
/// script runs in the page, since Dioxus desktop and mobile run Rust
/// outside the webview.
const NUDGE: &str = r#"
await new Promise(requestAnimationFrame);
const element = document.querySelector(`[data-ndekoui-nudge="__MARK__"]`);
if (!element || !element.animate) {
  return;
}
const easing = "cubic-bezier(0.23, 1, 0.32, 1)";
const offsets = [0, -4, 4, -2, 0];
const frames = offsets.map((offset) => ({ transform: `translateX(${offset}px)`, easing }));
element.animate(frames, { duration: 300 });
"#;

/// The number of the next notice shaken.
static NEXT_NUDGE: AtomicU64 = AtomicU64::new(0);

fn next_nudge_number() -> u64 {
    NEXT_NUDGE.fetch_add(1, Ordering::Relaxed)
}

/// The notice's mark, once it has mounted, so a server render has none.
fn nudge_mark_of(is_mounted: bool, number: u64) -> Option<String> {
    if !is_mounted {
        return None;
    }
    Some(number.to_string())
}

fn header_class_of(rows: &[[QueryCell; 3]], visible_count: usize, index: usize) -> String {
    let align = header_align_of(rows, visible_count, index);
    cn(&[HEADER_CELL, align])
}

fn cell_class_of(cell: &QueryCell) -> String {
    let align = align_of(Some(cell));
    cn(&[CELL, align])
}

/// The thin bar across the top that grows while the query runs.
#[component]
fn RunLine(is_running: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = progress_motion_of(should_reduce_motion());
    let presence = use_presence(is_running, motion);
    rsx! {
        if presence.is_mounted() {
            span {
                "aria-hidden": "true",
                class: RUN_LINE,
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
            }
        }
    }
}

/// The rows of a result as they arrive, numbers aligned to the end.
#[component]
fn ResultTable(
    columns: &'static [&'static str],
    rows: &'static [[QueryCell; 3]],
    shown_rows: usize,
) -> Element {
    let visible_count = shown_rows.min(rows.len());
    let visible_rows = rows.get(..visible_count).unwrap_or_default();
    rsx! {
        div { class: TABLE_FRAME,
            table { class: "w-full text-[13px]",
                thead {
                    tr {
                        for (index, column) in columns.iter().enumerate() {
                            th {
                                key: "{column}",
                                scope: "col",
                                class: header_class_of(rows, visible_count, index),
                                "{column}"
                            }
                        }
                    }
                }
                tbody {
                    for (row_index, row) in visible_rows.iter().enumerate() {
                        tr { key: "{row_index}", class: ROW,
                            for (cell_index, cell) in row.iter().enumerate() {
                                td {
                                    key: "{cell_index}",
                                    class: cell_class_of(cell),
                                    {format_cell(cell)}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// How many rows came back, and how long the query took.
#[component]
fn ResultFooter(run: QueryRun) -> Element {
    let row_count = run.rows.len();
    let count_value = row_count as f64;
    let word = noun_of(row_count, "row", None);
    let taken = run.ms.unwrap_or_default();
    let ms = f64::from(taken);
    rsx! {
        p { class: "text-muted-foreground flex flex-wrap items-center gap-x-1.5 px-1 text-xs",
            span { class: "tabular-nums",
                MotionNumber { value: count_value }
                " {word}"
            }
            span { "aria-hidden": "true", "·" }
            span { class: "tabular-nums",
                MotionNumber { value: ms }
                " ms"
            }
        }
    }
}

/// Says where the query failed, with a way to see that line.
#[component]
fn ErrorNotice(error: QueryError, on_show_line: EventHandler<()>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let number = use_hook(next_nudge_number);
    let mut is_mounted = use_signal(|| false);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        if *should_reduce_motion.peek() {
            return;
        }
        let mark = number.to_string();
        let source = NUDGE.replace(MARK_SLOT, &mark);
        let _ = document::eval(&source);
    });
    let mark = nudge_mark_of(is_mounted(), number);
    let line = error.line;
    rsx! {
        div {
            class: "bg-destructive/10 flex flex-col gap-2 rounded-lg p-3",
            style: "transform:none",
            "data-ndekoui-nudge": mark,
            onmounted: move |_| is_mounted.set(true),
            p { class: "text-destructive-ink text-[13px] font-medium",
                "The query failed on line {line}"
            }
            p { class: "text-destructive-ink font-mono text-xs leading-5 break-words",
                "{error.message}"
            }
            div {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_show_line.call(()),
                    "Show line {line}"
                }
            }
        }
    }
}

/// One line of the query, its number and its coloured pieces.
#[component]
fn CodeLine(index: usize, line: &'static str, error_line: Option<usize>) -> Element {
    let number = index + 1;
    let is_error_line = error_line == Some(number);
    let line_classes = cn(&[CODE_LINE, line_surface_of(is_error_line)]);
    let number_classes = cn(&[LINE_NUMBER, line_number_tone_of(is_error_line)]);
    let tokens = sql_tokens_of(line);
    rsx! {
        div { class: line_classes,
            span { "aria-hidden": "true", class: number_classes, "{number}" }
            span { class: "pe-3 whitespace-pre",
                for (token_index, token) in tokens.into_iter().enumerate() {
                    span {
                        key: "{token_index}",
                        class: token_tone_of(token.kind),
                        "{token.text}"
                    }
                }
                if is_error_line {
                    span { class: "sr-only", " (the error is on this line)" }
                }
            }
        }
    }
}

/// The query, line by line, the failing line marked.
#[component]
fn QueryCode(sql: &'static str, error_line: Option<usize>) -> Element {
    rsx! {
        div { class: CODE,
            for (index, line) in sql.split('\n').enumerate() {
                CodeLine {
                    key: "{index}",
                    index,
                    line,
                    error_line,
                }
            }
        }
    }
}

/// A query's result: its status, the rows as they arrive or the error, and
/// the query itself, with ways to copy both.
#[component]
fn QueryResult(
    run: QueryRun,
    shown_rows: usize,
    tab: QueryTab,
    on_tab_change: EventHandler<QueryTab>,
    is_query_copied: bool,
    is_copy_pressed: bool,
) -> Element {
    let is_running = run.status == QueryStatus::Running;
    let is_done = run.status == QueryStatus::Done;
    let error = shown_error_of(&run);
    let error_line = error_line_of(&run);
    let csv = csv_of(run.columns, run.rows);
    let status_key = status_key_of(run.status);
    let badge_variant = badge_variant_of(run.status);
    let badge_label = badge_label_of(run.status);
    let tab_value = tab_value_of(tab);
    let change_tab = move |value: String| {
        let Some(next) = tab_of(&value) else {
            return;
        };
        on_tab_change.call(next);
    };
    let show_error_line = move |_| on_tab_change.call(QueryTab::Query);
    rsx! {
        section { aria_label: "Query result", class: SECTION,
            RunLine { is_running }
            header { class: "flex items-center gap-3",
                BrandTile { brand: BrandSlug::PostgreSql, size: BrandTileSize::Lg }
                div { class: "flex min-w-0 flex-1 flex-col",
                    h3 { class: "truncate text-sm font-medium", "{run.title}" }
                    p { class: "text-muted-foreground truncate text-xs", "{SOURCE}" }
                }
                Swap { swap_key: status_key,
                    Badge { variant: badge_variant, "{badge_label}" }
                }
            }
            Tabs {
                value: tab_value,
                default_value: "result",
                on_value_change: change_tab,
                class: "gap-3",
                div { class: "flex flex-wrap items-center justify-between gap-2",
                    TabsList {
                        variant: TabsListVariant::Segmented,
                        aria_label: "Query view",
                        TabsTab { value: "result", "Result" }
                        TabsTab { value: "query", "Query" }
                    }
                    div { class: "flex flex-wrap items-center gap-2",
                        if is_done {
                            CopyLabelButton { text: csv, label: "Copy as CSV" }
                        }
                        CopyLabelButton {
                            text: run.sql,
                            label: "Copy query",
                            is_copied: is_query_copied,
                            is_pressed: is_copy_pressed,
                        }
                    }
                }
                TabsPanel { value: "result", class: "min-h-[16rem]",
                    div { class: "flex flex-col gap-2",
                        if is_running {
                            p { class: "text-muted-foreground flex items-center gap-2 px-1 text-xs",
                                LoaderIcon { class: "size-3.5 animate-spin" }
                                "Running the query"
                            }
                        }
                        if let Some(shown) = error {
                            ErrorNotice { error: shown, on_show_line: show_error_line }
                        }
                        if is_done {
                            ResultTable {
                                columns: run.columns,
                                rows: run.rows,
                                shown_rows,
                            }
                            ResultFooter { run }
                        }
                    }
                }
                TabsPanel { value: "query", class: "min-h-[16rem]",
                    QueryCode { sql: run.sql, error_line }
                }
            }
        }
    }
}

/// A SQL query that runs, returns its rows one by one, then fails on a
/// second try: the result and the query sit in two tabs, the failing line
/// marked, and the demonstration copies the query.
#[component]
pub fn Answer08() -> Element {
    let config = SessionConfig::new(reducer, INITIAL, RESTING, script(), LOOP_AFTER_MS);
    let session = use_session(config);
    let kept = use_kept_height();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let has_finished = session.is_finished();
    let can_replay = has_finished && !is_autoplaying;
    let line = announcement_of(&state.run);
    let announcement = spoken_unless(is_autoplaying, &line).to_string();
    let is_copy_pressed = session.pressed() == Some("copy");
    let change_tab = move |next: QueryTab| session.act(QueryAction::Tab(next));
    rsx! {
        div {
            class: "flex min-h-[32rem] w-full max-w-[40rem] flex-col gap-2",
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            ClockGate { is_active: session.is_in_view(),
                QueryResult {
                    run: state.run,
                    shown_rows: state.shown_rows,
                    tab: state.tab,
                    on_tab_change: change_tab,
                    is_query_copied: state.is_query_copied,
                    is_copy_pressed,
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: can_replay,
                    on_replay: move |_| session.restart(),
                }
            }
            LiveRegion { message: announcement }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
