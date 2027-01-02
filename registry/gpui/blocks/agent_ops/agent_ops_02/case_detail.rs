use ndekoui_gpui::icons::{CheckIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{format_cost, format_tokens};
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::morph_button::MorphState;

use super::cells::{CellSize, StatusCell, cell_word_of};
use super::data::{CANDIDATE, EvalCase, Output, PRODUCTION, Target};
use super::session::{
    CellStatus, EvalState, Verdict, candidate_status_of, is_regression, outcome_status_of,
    verdict_of,
};

fn text_look() -> Look {
    Look::new().text_size(px(13.0)).line_height(relative(1.625))
}

fn decided_line_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_3()
        .gap_y_1p5()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn decided_words_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .items_center()
        .gap_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn has_result(status: CellStatus) -> bool {
    matches!(
        status,
        CellStatus::Pass | CellStatus::Fail | CellStatus::Flaky
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MarkedParts {
    before: &'static str,
    failing: &'static str,
    after: &'static str,
}

fn marked_parts_of(text: &'static str, marked: Option<&'static str>) -> Option<MarkedParts> {
    let marked = marked?;
    let start = text.find(marked)?;
    let (before, rest) = text.split_at(start);
    let (failing, after) = rest.split_at(marked.len());
    Some(MarkedParts {
        before,
        failing,
        after,
    })
}

fn marked_text_of(text: &'static str, parts: Option<MarkedParts>, is_marked: bool) -> AnyElement {
    let Some(parts) = parts else {
        return div().look(text_look()).child(text).into_any_element();
    };
    if !is_marked {
        return div().look(text_look()).child(text).into_any_element();
    }
    div()
        .look(text_look())
        .child(parts.before)
        .child(
            div()
                .look(
                    Look::new()
                        .bg(theme().destructive.opacity(0.1))
                        .text_color(theme().destructive_ink)
                        .rounded(theme().radius_sm)
                        .px_0p5(),
                )
                .child(parts.failing),
        )
        .child(parts.after)
        .into_any_element()
}

struct OutputColumn {
    key: Key,
    target: Target,
    output: Output,
    status: CellStatus,
}

component!(OutputColumn);

impl OutputColumn {
    #[track_caller]
    pub fn new(target: Target, output: Output, status: CellStatus) -> Self {
        Self {
            key: Key::here(),
            target,
            output,
            status,
        }
    }
}

impl RenderOnce for OutputColumn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            target,
            output,
            status,
            ..
        } = self;

        let is_shown = has_result(status);
        let is_pass = status == CellStatus::Pass;
        let has_note = output.note.is_some();
        let shows_note = has_note && !is_pass;
        let note = output.note.unwrap_or_default();
        let token_count = f64::from(output.tokens);
        let tokens = format_tokens(token_count);
        let cost = format_cost(output.cost_usd);
        let parts = marked_parts_of(output.text, output.marked);
        let is_marked = !is_pass;
        let word = cell_word_of(status);

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .p_3()
                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(StatusCell::new(status).size(CellSize::Sm))
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(target.label),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .font_family(MONO),
                            ]))
                            .child(target.version),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground).ml_auto())
                            .child(word),
                    ),
            )
            .when(is_shown, |parent| {
                parent
                    .child(marked_text_of(output.text, parts, is_marked))
                    .when(shows_note, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                )
                                .child(note),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_auto()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{tokens} tokens · {cost}")),
                    )
            })
            .when(!is_shown, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0)),
                        )
                        .child("The reply shows here once this case has run"),
                )
            })
    }
}

struct VerdictBar {
    key: Key,
    verdict: Option<Verdict>,
    is_locked: bool,
    is_accept_pressed: bool,
    on_verdict: EventHandler<Verdict>,
}

component!(VerdictBar);

impl VerdictBar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            verdict: None,
            is_locked: false,
            is_accept_pressed: false,
            on_verdict: Callback::new(|_| {}),
        }
    }

    pub fn verdict(mut self, verdict: Option<Verdict>) -> Self {
        self.verdict = verdict;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn is_accept_pressed(mut self, is_accept_pressed: bool) -> Self {
        self.is_accept_pressed = is_accept_pressed;
        self
    }

    pub fn on_verdict(mut self, on_verdict: impl Fn(Verdict) + 'static) -> Self {
        self.on_verdict = Callback::new(on_verdict);
        self
    }
}

impl RenderOnce for VerdictBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            verdict,
            is_locked,
            is_accept_pressed,
            on_verdict,
            ..
        } = self;

        let is_undecided = verdict.is_none();
        let is_accepted = verdict == Some(Verdict::Accepted);
        let is_blocked = verdict == Some(Verdict::Blocked);
        let accept_look = pressed_solid_of(is_accept_pressed);

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .when(is_undecided, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_2())
                        .child(
                            Button::new()
                                .look(accept_look)
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let on_verdict = on_verdict.clone();
                                    move |_| on_verdict.call(Verdict::Accepted)
                                })
                                .child("Accept the change"),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click({
                                    let on_verdict = on_verdict.clone();
                                    move |_| on_verdict.call(Verdict::Blocked)
                                })
                                .child("Block"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Shipping waits for your decision"),
                        ),
                )
            })
            .when(is_accepted, |parent| {
                parent.child(
                    div()
                        .look(decided_line_look())
                        .child(
                            div()
                                .look(decided_words_look())
                                .child(
                                    CheckIcon::new().look(
                                        Look::new()
                                            .text_color(theme().success_foreground)
                                            .size_3p5()
                                            .flex_shrink_0(),
                                    ),
                                )
                                .child("Accepted by you. The expected answer now follows v13"),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().text_color(theme().muted_foreground).my_neg_1())
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .disabled(is_locked)
                                .on_click({
                                    let on_verdict = on_verdict.clone();
                                    move |_| on_verdict.call(Verdict::Blocked)
                                })
                                .child("Block instead"),
                        ),
                )
            })
            .when(is_blocked, |parent| {
                parent.child(
                    div()
                        .look(decided_line_look())
                        .child(
                            div()
                                .look(decided_words_look())
                                .child(
                                    XIcon::new().look(
                                        Look::new()
                                            .text_color(theme().destructive_ink)
                                            .size_3p5()
                                            .flex_shrink_0(),
                                    ),
                                )
                                .child("Blocked by you. v13 cannot ship with this reply"),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().text_color(theme().muted_foreground).my_neg_1())
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .disabled(is_locked)
                                .on_click(move |_| on_verdict.call(Verdict::Accepted))
                                .child("Accept instead"),
                        ),
                )
            })
    }
}

pub struct CaseDetail {
    key: Key,
    entry: &'static EvalCase,
    state: EvalState,
    pressed: Option<&'static str>,
    on_verdict: EventHandler<(&'static str, Verdict)>,
}

component!(CaseDetail);

#[allow(dead_code)]
impl CaseDetail {
    #[track_caller]
    pub fn new(entry: &'static EvalCase, state: EvalState) -> Self {
        Self {
            key: Key::here(),
            entry,
            state,
            pressed: None,
            on_verdict: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_verdict(mut self, on_verdict: impl Fn((&'static str, Verdict)) + 'static) -> Self {
        self.on_verdict = Callback::new(on_verdict);
        self
    }
}

impl RenderOnce for CaseDetail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            entry,
            state,
            pressed,
            on_verdict,
            ..
        } = self;

        let id = entry.id;
        let candidate_status = candidate_status_of(&state, id);
        let is_regressed = is_regression(&state, id);
        let verdict = verdict_of(&state, id);
        let is_locked = state.ship != MorphState::Idle;
        let is_accepted = verdict == Some(Verdict::Accepted);
        let is_accept_pressed = pressed == Some("accept");
        let production_status = outcome_status_of(entry.production.outcome);
        let decide = move |next: Verdict| on_verdict.call((id, next));

        div()
            .look(Look::new().container().flex().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Customer"),
                    )
                    .child(div().look(text_look()).child(entry.input)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Expected"),
                    )
                    .child(div().look(text_look()).child(entry.expected))
                    .when(is_accepted, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .transition(Moves::OPACITY, 300, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .child("Replaced by the v13 reply when you accepted the change"),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(1)
                            .gap_2()
                            .at_container(px(384.0), |look| look.grid_cols(2)),
                    )
                    .child(OutputColumn::new(
                        PRODUCTION,
                        entry.production,
                        production_status,
                    ))
                    .child(OutputColumn::new(
                        CANDIDATE,
                        entry.candidate,
                        candidate_status,
                    )),
            )
            .when(is_regressed, |parent| {
                parent.child(
                    VerdictBar::new()
                        .verdict(verdict)
                        .is_locked(is_locked)
                        .is_accept_pressed(is_accept_pressed)
                        .on_verdict(decide),
                )
            })
            .child(
                Badge::new()
                    .look(Look::new().self_start())
                    .variant(BadgeVariant::Secondary)
                    .child("Illustrative tokens and costs"),
            )
    }
}
