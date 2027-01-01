use std::sync::atomic::{AtomicU64, Ordering};

use gpui::{Empty, Role};
use ndekoui_gpui::icons::LoaderIcon;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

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
    line: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct QueryRun {
    title: &'static str,
    sql: &'static str,
    status: QueryStatus,
    columns: &'static [&'static str],
    rows: &'static [[QueryCell; 3]],
    ms: Option<u32>,
    error: Option<QueryError>,
}

fn section_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .container()
        .relative()
        .flex()
        .flex_col()
        .gap_3()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn run_line_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .left_0()
        .right_0()
        .top_0()
        .z(10)
        .h_0p5()
        .origin(0.0, 0.5)
}

fn table_frame_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .relative()
        .overflow_x_scroll()
        .rounded(theme().radius_lg)
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn header_cell_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .px_3()
        .py_2()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
}

fn row_look() -> Look {
    Look::new()
        .hairline_t()
        .border_color(theme().border)
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0))
}

fn cell_look() -> Look {
    Look::new().px_3().py_2().whitespace_nowrap().tabular()
}

fn code_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .relative()
        .overflow_x_scroll()
        .rounded(theme().radius_lg)
        .py_2()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.25))
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn code_line_look() -> Look {
    Look::new()
        .flex()
        .min_w_fit()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn line_number_look() -> Look {
    Look::new()
        .w_9()
        .flex_shrink_0()
        .pr_3()
        .text_right()
        .tabular()
        .select_none()
}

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

fn token_tone_of(kind: SqlTokenKind) -> Look {
    match kind {
        SqlTokenKind::Keyword => Look::new().text_color(theme().primary_ink),
        SqlTokenKind::Function => Look::new().text_color(theme().info_foreground),
        SqlTokenKind::String => Look::new().text_color(theme().success_foreground),
        SqlTokenKind::Number => Look::new().text_color(theme().warning_foreground),
        SqlTokenKind::Comment => Look::new().text_color(theme().muted_foreground),
        SqlTokenKind::Plain => Look::new().text_color(theme().foreground),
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

fn align_of(cell: Option<&QueryCell>) -> Look {
    let is_number = matches!(cell, Some(QueryCell::Number(_)));
    if is_number {
        return Look::new().text_right();
    }
    Look::new().text_left()
}

fn line_surface_of(is_error_line: bool) -> Look {
    if is_error_line {
        return Look::new().bg(theme().destructive.opacity(0.1));
    }
    Look::new().bg(transparent_black())
}

fn line_number_tone_of(is_error_line: bool) -> Look {
    if is_error_line {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn progress_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STILL_PROGRESS_MOTION;
    }
    PROGRESS_MOTION
}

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

fn header_align_of(rows: &[[QueryCell; 3]], visible_count: usize, index: usize) -> Look {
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

static NEXT_NUDGE: AtomicU64 = AtomicU64::new(0);

fn next_nudge_number() -> u64 {
    NEXT_NUDGE.fetch_add(1, Ordering::Relaxed)
}

fn header_look_of(rows: &[[QueryCell; 3]], visible_count: usize, index: usize) -> Look {
    let align = header_align_of(rows, visible_count, index);
    cn([header_cell_look(), align])
}

fn cell_look_of(cell: &QueryCell) -> Look {
    let align = align_of(Some(cell));
    cn([cell_look(), align])
}

struct RunLine {
    key: Key,
    is_running: bool,
}

component!(RunLine);

impl RunLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_running: false,
        }
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }
}

impl RenderOnce for RunLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_running, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = progress_motion_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_running, motion);
        if presence.is_mounted() {
            div()
                .look(cn([run_line_look(), presence.look()]))
                .data("aria-hidden", true)
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

struct ResultTable {
    key: Key,
    columns: &'static [&'static str],
    rows: &'static [[QueryCell; 3]],
    shown_rows: usize,
}

component!(ResultTable);

impl ResultTable {
    #[track_caller]
    pub fn new(columns: &'static [&'static str], rows: &'static [[QueryCell; 3]]) -> Self {
        Self {
            key: Key::here(),
            columns,
            rows,
            shown_rows: 0,
        }
    }

    pub fn shown_rows(mut self, shown_rows: usize) -> Self {
        self.shown_rows = shown_rows;
        self
    }
}

impl RenderOnce for ResultTable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            columns,
            rows,
            shown_rows,
            ..
        } = self;

        let visible_count = shown_rows.min(rows.len());
        let visible_rows = rows.get(..visible_count).unwrap_or_default();
        div().look(table_frame_look()).child(
            html::table()
                .look(Look::new().w_full().text_size(px(13.0)))
                .child(html::table_part().child(html::table_row().children(
                    columns.iter().enumerate().map(|(index, column)| {
                        html::table_cell()
                            .key(*column)
                            .look(header_look_of(rows, visible_count, index))
                            .child(*column)
                    }),
                )))
                .child(
                    html::table_part().children(visible_rows.iter().enumerate().map(
                        |(row_index, row)| {
                            html::table_row().key(row_index).look(row_look()).children(
                                row.iter().enumerate().map(|(cell_index, cell)| {
                                    html::table_cell()
                                        .key(cell_index)
                                        .look(cell_look_of(cell))
                                        .child(format_cell(cell))
                                }),
                            )
                        },
                    )),
                ),
        )
    }
}

struct ResultFooter {
    key: Key,
    run: QueryRun,
}

component!(ResultFooter);

impl ResultFooter {
    #[track_caller]
    pub fn new(run: QueryRun) -> Self {
        Self {
            key: Key::here(),
            run,
        }
    }
}

impl RenderOnce for ResultFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { run, .. } = self;

        let row_count = run.rows.len();
        let count_value = row_count as f64;
        let word = noun_of(row_count, "row", None);
        let taken = run.ms.unwrap_or_default();
        let ms = f64::from(taken);
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_1p5()
                    .px_1()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                html::inline()
                    .look(Look::new().tabular())
                    .child(MotionNumber::new().value(count_value))
                    .child(format!(" {word}")),
            )
            .child(div().look(Look::new()).data("aria-hidden", true).child("·"))
            .child(
                html::inline()
                    .look(Look::new().tabular())
                    .child(MotionNumber::new().value(ms))
                    .child(" ms"),
            )
    }
}

struct ErrorNotice {
    key: Key,
    error: QueryError,
    on_show_line: EventHandler<()>,
}

component!(ErrorNotice);

impl ErrorNotice {
    #[track_caller]
    pub fn new(error: QueryError) -> Self {
        Self {
            key: Key::here(),
            error,
            on_show_line: Callback::new(|_| {}),
        }
    }

    pub fn on_show_line(mut self, on_show_line: impl Fn(()) + 'static) -> Self {
        self.on_show_line = Callback::new(on_show_line);
        self
    }
}

impl RenderOnce for ErrorNotice {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            error,
            on_show_line,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let number = use_hook(window, cx, next_nudge_number);
        let nudge_name = format!("ndekoui-nudge={number}");
        use_effect(window, cx, {
            let nudge_name = nudge_name.clone();
            move || {
                if *should_reduce_motion.peek() {
                    return;
                }
                page::shake(&nudge_name);
            }
        });
        let line = error.line;
        div()
            .look(
                Look::new()
                    .bg(theme().destructive.opacity(0.1))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().destructive_ink)
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(format!("The query failed on line {line}")),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().destructive_ink)
                            .font_family(MONO)
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(error.message),
            )
            .child(
                div().child(
                    Button::new()
                        .r#type("button")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| on_show_line.call(()))
                        .child(format!("Show line {line}")),
                ),
            )
            .carried(page::shaken(nudge_name))
    }
}

struct CodeLine {
    key: Key,
    index: usize,
    line: &'static str,
    error_line: Option<usize>,
}

component!(CodeLine);

impl CodeLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            line: "",
            error_line: None,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn error_line(mut self, error_line: usize) -> Self {
        self.error_line = Some(error_line);
        self
    }
}

impl RenderOnce for CodeLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            line,
            error_line,
            ..
        } = self;

        let number = index + 1;
        let is_error_line = error_line == Some(number);
        let line_looks = cn([code_line_look(), line_surface_of(is_error_line)]);
        let number_looks = cn([line_number_look(), line_number_tone_of(is_error_line)]);
        let tokens = sql_tokens_of(line);
        div()
            .look(line_looks)
            .child(
                div()
                    .look(number_looks)
                    .data("aria-hidden", true)
                    .child(number.to_string()),
            )
            .child(
                div()
                    .look(Look::new().pr_3().whitespace_nowrap())
                    .child("")
                    .children(tokens.into_iter().map(|token| {
                        div()
                            .look(token_tone_of(token.kind))
                            .child(token.text.clone())
                    }))
                    .when(is_error_line, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().sr_only())
                                .child(" (the error is on this line)"),
                        )
                    }),
            )
    }
}

struct QueryCode {
    key: Key,
    sql: &'static str,
    error_line: Option<usize>,
}

component!(QueryCode);

impl QueryCode {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            sql: "",
            error_line: None,
        }
    }

    pub fn sql(mut self, sql: &'static str) -> Self {
        self.sql = sql;
        self
    }

    pub fn error_line(mut self, error_line: usize) -> Self {
        self.error_line = Some(error_line);
        self
    }
}

impl RenderOnce for QueryCode {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            sql, error_line, ..
        } = self;

        div()
            .look(code_look())
            .children(sql.split('\n').enumerate().map(|(index, line)| {
                CodeLine::new()
                    .key(index)
                    .index(index)
                    .line(line)
                    .when_some(error_line, |parent, error_line| {
                        parent.error_line(error_line)
                    })
            }))
    }
}

struct QueryResult {
    key: Key,
    run: QueryRun,
    shown_rows: usize,
    tab: QueryTab,
    on_tab_change: EventHandler<QueryTab>,
    is_query_copied: bool,
    is_copy_pressed: bool,
}

component!(QueryResult);

impl QueryResult {
    #[track_caller]
    pub fn new(run: QueryRun, tab: QueryTab) -> Self {
        Self {
            key: Key::here(),
            run,
            shown_rows: 0,
            tab,
            on_tab_change: Callback::new(|_| {}),
            is_query_copied: false,
            is_copy_pressed: false,
        }
    }

    pub fn shown_rows(mut self, shown_rows: usize) -> Self {
        self.shown_rows = shown_rows;
        self
    }

    pub fn on_tab_change(mut self, on_tab_change: impl Fn(QueryTab) + 'static) -> Self {
        self.on_tab_change = Callback::new(on_tab_change);
        self
    }

    pub fn is_query_copied(mut self, is_query_copied: bool) -> Self {
        self.is_query_copied = is_query_copied;
        self
    }

    pub fn is_copy_pressed(mut self, is_copy_pressed: bool) -> Self {
        self.is_copy_pressed = is_copy_pressed;
        self
    }
}

impl RenderOnce for QueryResult {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            run,
            shown_rows,
            tab,
            on_tab_change,
            is_query_copied,
            is_copy_pressed,
            ..
        } = self;

        let is_running = run.status == QueryStatus::Running;
        let is_done = run.status == QueryStatus::Done;
        let error = shown_error_of(&run);
        let error_line = error_line_of(&run);
        let csv = csv_of(run.columns, run.rows);
        let status_key = status_key_of(run.status);
        let badge_variant = badge_variant_of(run.status);
        let badge_label = badge_label_of(run.status);
        let tab_value = tab_value_of(tab);
        let change_tab = {
            let on_tab_change = on_tab_change.clone();
            move |value: String| {
                let Some(next) = tab_of(&value) else {
                    return;
                };
                on_tab_change.call(next);
            }
        };
        let show_error_line = move |_| on_tab_change.call(QueryTab::Query);
        div()
            .look(section_look())
            .role(Role::Region)
            .aria_label("Query result")
            .child(RunLine::new().is_running(is_running))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        BrandTile::new()
                            .brand(BrandSlug::PostgreSql)
                            .size(BrandTileSize::Lg),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(run.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(SOURCE),
                            ),
                    )
                    .child(
                        Swap::new().swap_key(status_key).content(move || {
                            Badge::new().variant(badge_variant).child(badge_label)
                        }),
                    ),
            )
            .child(
                Tabs::new()
                    .look(Look::new().gap_3())
                    .value(tab_value)
                    .default_value("result")
                    .on_value_change(change_tab)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_2(),
                            )
                            .child(
                                TabsList::new()
                                    .variant(TabsListVariant::Segmented)
                                    .aria_label("Query view")
                                    .child(TabsTab::new().value("result").child("Result"))
                                    .child(TabsTab::new().value("query").child("Query")),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                    .when(is_done, |parent| {
                                        parent.child(
                                            CopyLabelButton::new().text(csv).label("Copy as CSV"),
                                        )
                                    })
                                    .child(
                                        CopyLabelButton::new()
                                            .text(run.sql)
                                            .label("Copy query")
                                            .is_copied(is_query_copied)
                                            .is_pressed(is_copy_pressed),
                                    ),
                            ),
                    )
                    .child(
                        TabsPanel::new()
                            .look(Look::new().min_h_64())
                            .value("result")
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .when(is_running, |parent| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .flex()
                                                        .items_center()
                                                        .gap_2()
                                                        .px_1()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(LoaderIcon::new().look(
                                                    Look::new().size_3p5().animate(Animation::Spin),
                                                ))
                                                .child("Running the query"),
                                        )
                                    })
                                    .when_some(error, |parent, shown| {
                                        parent.child(
                                            ErrorNotice::new(shown).on_show_line(show_error_line),
                                        )
                                    })
                                    .when(is_done, |parent| {
                                        parent
                                            .child(
                                                ResultTable::new(run.columns, run.rows)
                                                    .shown_rows(shown_rows),
                                            )
                                            .child(ResultFooter::new(run))
                                    }),
                            ),
                    )
                    .child(
                        TabsPanel::new()
                            .look(Look::new().min_h_64())
                            .value("query")
                            .child(
                                QueryCode::new()
                                    .sql(run.sql)
                                    .when_some(error_line, |parent, error_line| {
                                        parent.error_line(error_line)
                                    }),
                            ),
                    ),
            )
    }
}

pub struct Answer08 {
    key: Key,
}

component!(Answer08);
ndekoui_gpui::default_new!(Answer08);

#[allow(dead_code)]
impl Answer08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Answer08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = SessionConfig::new(reducer, INITIAL, RESTING, script(), LOOP_AFTER_MS);
        let session = use_session(window, cx, config);
        let kept = use_kept_height(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let has_finished = session.is_finished();
        let can_replay = has_finished && !is_autoplaying;
        let line = announcement_of(&state.run);
        let announcement = spoken_unless(is_autoplaying, &line).to_string();
        let is_copy_pressed = session.pressed() == Some("copy");
        let change_tab = {
            let session = session.clone();
            move |next: QueryTab| session.act(QueryAction::Tab(next))
        };
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(32.0))
                    .w_full()
                    .max_w(rems(40.0))
                    .flex_col()
                    .gap_2(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    QueryResult::new(state.run, state.tab)
                        .shown_rows(state.shown_rows)
                        .on_tab_change(change_tab)
                        .is_query_copied(state.is_query_copied)
                        .is_copy_pressed(is_copy_pressed),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay({
                        let session = session.clone();
                        move |_| session.restart()
                    })),
            )
            .child(LiveRegion::new().message(announcement))
            .child(session.probe())
            .child(kept.probe())
    }
}
