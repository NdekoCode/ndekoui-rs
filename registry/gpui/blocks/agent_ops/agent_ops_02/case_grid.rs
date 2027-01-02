use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::case_detail::CaseDetail;
use super::cells::{StatusCell, cell_word_of};
use super::data::{CANDIDATE, EvalCase, Outcome, PRODUCTION};
use super::session::{
    CellStatus, EvalState, Filter, Verdict, candidate_status_of, is_regression, outcome_status_of,
    verdict_of,
};

fn grid_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Fr(1.0), Track::Rem(2.75), Track::Rem(2.75)])
        .items_center()
        .gap_2()
}

fn row_look() -> Look {
    Look::new()
        .min_h_9()
        .w_full()
        .cursor_pointer()
        .rounded(theme().radius_lg)
        .px_2()
        .py_1()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RowMark {
    word: &'static str,
    variant: BadgeVariant,
}

const REGRESSION_MARK: RowMark = RowMark {
    word: "Regression",
    variant: BadgeVariant::Warning,
};

const FIXED_MARK: RowMark = RowMark {
    word: "Fixed",
    variant: BadgeVariant::Success,
};

fn verdict_mark_of(verdict: Verdict) -> RowMark {
    match verdict {
        Verdict::Accepted => RowMark {
            word: "Accepted",
            variant: BadgeVariant::Secondary,
        },
        Verdict::Blocked => RowMark {
            word: "Blocked",
            variant: BadgeVariant::Destructive,
        },
    }
}

fn empty_line_of(filter: Filter) -> &'static str {
    match filter {
        Filter::All => "No case in this suite",
        Filter::Failing => "No case is failing",
        Filter::Regressions => "No regression so far. They show here once the candidate has run",
    }
}

fn is_fixed_by(entry: &EvalCase, candidate: CellStatus) -> bool {
    let failed_before = entry.production.outcome == Outcome::Fail;
    let passes_now = candidate == CellStatus::Pass;
    failed_before && passes_now
}

fn row_mark_of(state: &EvalState, entry: &EvalCase, candidate: CellStatus) -> Option<RowMark> {
    if is_regression(state, entry.id) {
        let Some(verdict) = verdict_of(state, entry.id) else {
            return Some(REGRESSION_MARK);
        };
        return Some(verdict_mark_of(verdict));
    }
    if is_fixed_by(entry, candidate) {
        return Some(FIXED_MARK);
    }
    None
}

fn row_label_of(entry: &EvalCase, candidate: CellStatus, mark: Option<RowMark>) -> String {
    let production_status = outcome_status_of(entry.production.outcome);
    let production = cell_word_of(production_status).to_lowercase();
    let candidate_word = cell_word_of(candidate).to_lowercase();
    let summary = format!(
        "{}: production {production}, candidate {candidate_word}",
        entry.name
    );
    let Some(mark) = mark else {
        return summary;
    };
    let mark_word = mark.word.to_lowercase();
    format!("{summary}, {mark_word}")
}

fn row_tone_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().bg(theme().foreground.opacity(0.05));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn pressed_quiet_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new()
            .scale(0.985)
            .bg(theme().foreground.opacity(0.07));
    }
    Look::new()
}

fn key_of_case(entry: &&'static EvalCase) -> &'static str {
    entry.id
}

fn step_of(key: &WebKey) -> i64 {
    if *key == WebKey::ArrowDown {
        return 1;
    }
    if *key == WebKey::ArrowUp {
        return -1;
    }
    0
}

struct CaseRow {
    key: Key,
    entry: &'static EvalCase,
    presence: PresenceRow,
    motion: PresenceMotion,
    state: EvalState,
    pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
    on_verdict: EventHandler<(&'static str, Verdict)>,
}

component!(CaseRow);

impl CaseRow {
    #[track_caller]
    pub fn new(
        entry: &'static EvalCase,
        presence: PresenceRow,
        motion: PresenceMotion,
        state: EvalState,
    ) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            motion,
            state,
            pressed: None,
            on_open: Callback::new(|_| {}),
            on_verdict: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_verdict(mut self, on_verdict: impl Fn((&'static str, Verdict)) + 'static) -> Self {
        self.on_verdict = Callback::new(on_verdict);
        self
    }
}

impl RenderOnce for CaseRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            motion,
            state,
            pressed,
            on_open,
            on_verdict,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let id = entry.id;
        let candidate = candidate_status_of(&state, id);
        let mark = row_mark_of(&state, entry, candidate);
        let is_open = state.open_id == Some(id);
        let press_control = format!("case-{id}");
        let is_pressed = pressed.is_some_and(|control| control == press_control);
        let tone = row_tone_of(is_open);
        let pressed_look = pressed_quiet_of(is_pressed);
        let own_row_look = cn([grid_look(), row_look(), tone, pressed_look]);
        let row_label = row_label_of(entry, candidate, mark);
        let production_status = outcome_status_of(entry.production.outcome);
        let detail = use_presence(window, cx, is_open, motion);
        let move_between_rows = move |event: KeyDownEvent| {
            let step = step_of(&html::key_of(&event));
            if step == 0 {
                return;
            }
            prevent_default();
            move_between_rows_script(step);
        };

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                html::button()
                    .look(own_row_look)
                    .data("case", true)
                    .aria_expanded(is_open)
                    .aria_label(row_label)
                    .on_click(move |_| on_open.call(id))
                    .on_key_down(move_between_rows)
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_2())
                            .child(
                                div()
                                    .look(Look::new().truncate().text_size(px(13.0)))
                                    .child(entry.name),
                            )
                            .when_some(mark, |parent, shown| {
                                parent.child(
                                    Badge::new()
                                        .look(
                                            Look::new()
                                                .transition(Moves::COLORS, 300, Curve::Default)
                                                .starting(|look| look.opacity(0.0)),
                                        )
                                        .variant(shown.variant)
                                        .child(
                                            Swap::new()
                                                .swap_key(shown.word)
                                                .content(move || shown.word),
                                        ),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().justify_center())
                            .child(StatusCell::new(production_status)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().justify_center())
                            .child(StatusCell::new(candidate)),
                    ),
            )
            .when(detail.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .overflow_hidden()
                                .at_container(px(896.0), |look| look.hidden()),
                            detail.look(),
                        ]))
                        .child(
                            div().look(Look::new().px_2().pt_2().pb_3()).child(
                                CaseDetail::new(entry, state)
                                    .pressed(pressed)
                                    .on_verdict(move |event| on_verdict.call(event)),
                            ),
                        )
                        .carried(detail),
                )
            })
            .carried(presence)
    }
}

pub struct CaseGrid {
    key: Key,
    state: EvalState,
    cases: Vec<&'static EvalCase>,
    pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
    on_show_all: EventHandler<()>,
    on_verdict: EventHandler<(&'static str, Verdict)>,
}

component!(CaseGrid);

#[allow(dead_code)]
impl CaseGrid {
    #[track_caller]
    pub fn new(state: EvalState, cases: Vec<&'static EvalCase>) -> Self {
        Self {
            key: Key::here(),
            state,
            cases,
            pressed: None,
            on_open: Callback::new(|_| {}),
            on_show_all: Callback::new(|_| {}),
            on_verdict: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static str) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_show_all(mut self, on_show_all: impl Fn(()) + 'static) -> Self {
        self.on_show_all = Callback::new(on_show_all);
        self
    }

    pub fn on_verdict(mut self, on_verdict: impl Fn((&'static str, Verdict)) + 'static) -> Self {
        self.on_verdict = Callback::new(on_verdict);
        self
    }
}

impl RenderOnce for CaseGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            cases,
            pressed,
            on_open,
            on_show_all,
            on_verdict,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let is_empty = cases.is_empty();
        let list = use_presence_list(window, cx, &cases, key_of_case, PresenceMode::Sync);
        let rows = list.rows();
        let empty_line = empty_line_of(state.filter);
        let head_look = cn([
            grid_look(),
            Look::new()
                .text_color(theme().muted_foreground)
                .h_8()
                .px_2()
                .text_xs()
                .line_height(rems(1.0)),
        ]);

        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Cases")
            .child(
                div()
                    .look(head_look)
                    .data("aria-hidden", true)
                    .child(div().child("Case"))
                    .child(
                        div()
                            .look(Look::new().text_center().font_family(MONO))
                            .child(PRODUCTION.version),
                    )
                    .child(
                        div()
                            .look(Look::new().text_center().font_family(MONO))
                            .child(CANDIDATE.version),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        CaseRow::new(row.item, row.presence, row_motion, state)
                            .key(row.key)
                            .pressed(pressed)
                            .on_open({
                                let on_open = on_open.clone();
                                move |event| on_open.call(event)
                            })
                            .on_verdict({
                                let on_verdict = on_verdict.clone();
                                move |event| on_verdict.call(event)
                            })
                    })),
            )
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .items_start()
                                .gap_3()
                                .px_2()
                                .pt_1()
                                .pb_3()
                                .transition(Moves::OPACITY, 300, Curve::Default)
                                .starting(|look| look.opacity(0.0)),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child(empty_line),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_show_all.call(()))
                                .child("Show all cases"),
                        ),
                )
            })
    }
}

pub(super) fn move_between_rows_script(step: i64) {
    page::step_among("[data-case]", step);
}
