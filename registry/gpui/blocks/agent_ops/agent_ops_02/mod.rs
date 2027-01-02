pub mod case_detail;
pub mod case_grid;
pub mod cells;
pub mod data;
pub mod session;
pub mod versions;

use gpui::Role;
use ndekoui_gpui::icons::{PlayIcon, RocketIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_session::use_session;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use self::case_detail::CaseDetail;
use self::case_grid::CaseGrid;
use self::cells::{CellSize, StatusCell, cell_word_of};
use self::data::{CANDIDATE, CASE_COUNT, CASES, EvalCase, PROMPT, case_of};
use self::session::{
    CellStatus, EvalAction, EvalState, Filter, RunPhase, Verdict, blocked_count_of, can_ship,
    filter_of, matches_filter, session, undecided_count_of,
};
use self::versions::Versions;

const FILTERS: [(Filter, &str); 3] = [
    (Filter::All, "All"),
    (Filter::Failing, "Failing"),
    (Filter::Regressions, "Regressions"),
];

const LEGEND: [(CellStatus, &str); 5] = [
    (CellStatus::Pass, "The grader accepted the reply"),
    (CellStatus::Fail, "The reply misses what was expected"),
    (CellStatus::Flaky, "It passes on some runs only"),
    (CellStatus::Running, "The case is with the model now"),
    (CellStatus::Queued, "It waits for a free slot"),
];

fn aside_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .hidden()
        .w(rems(28.0))
        .flex_shrink_0()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(896.0), |look| look.block())
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn filter_segments() -> Vec<Segment> {
    let segments = FILTERS.iter();
    let segments = segments.map(|(filter, label)| Segment::new(filter.value(), *label));
    segments.collect()
}

fn run_state_of(phase: RunPhase) -> MorphState {
    match phase {
        RunPhase::Idle => MorphState::Idle,
        RunPhase::Running => MorphState::Busy,
        RunPhase::Done => MorphState::Done,
    }
}

fn run_labels() -> MorphLabels {
    MorphLabels::new("Run evals", "Running", format!("Ran {CASE_COUNT} cases"))
}

fn ship_labels() -> MorphLabels {
    let version = CANDIDATE.version;
    MorphLabels::new(format!("Ship {version}"), "Shipping", "Shipped")
}

fn regressions_word_of(count: usize) -> String {
    if count == 1 {
        return "1 regression".to_string();
    }
    format!("{count} regressions")
}

fn cases_word_of(count: usize) -> String {
    if count == 1 {
        return "1 case".to_string();
    }
    format!("{count} cases")
}

fn ship_hint_of(state: &EvalState) -> String {
    let version = CANDIDATE.version;
    if state.ship == MorphState::Done {
        return format!("{version} answers every new conversation");
    }
    if state.ship == MorphState::Busy {
        return format!("Moving conversations to {version}");
    }
    if state.phase == RunPhase::Idle {
        return format!("Run the evals before {version} ships");
    }
    if state.phase == RunPhase::Running {
        return "Shipping waits for the run to end".to_string();
    }
    let undecided = undecided_count_of(state);
    if undecided > 0 {
        let regressions = regressions_word_of(undecided);
        return format!("{regressions} to decide");
    }
    let blocked = blocked_count_of(state);
    if blocked > 0 {
        let regressions = regressions_word_of(blocked);
        return format!("{regressions} blocked: fix the prompt and run again");
    }
    "Every regression is decided".to_string()
}

fn run_variant_of(phase: RunPhase) -> ButtonVariant {
    if phase == RunPhase::Idle {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn ship_variant_of(is_ready: bool) -> ButtonVariant {
    if is_ready {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn cases_of(state: &EvalState) -> Vec<&'static EvalCase> {
    let cases = CASES.iter().filter(|entry| matches_filter(state, entry));
    cases.collect()
}

struct Legend {
    key: Key,
}

component!(Legend);

impl Legend {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Legend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Pick a case to read both replies"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(
                                "A regression opens with the part that fails marked, and waits for your decision.",
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(
                        LEGEND
                            .into_iter()
                            .map(|(status, meaning)| {
                                div()
                                    .id(meaning)
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_h_9()
                                            .items_center()
                                            .gap_2p5()
                                            .text_size(px(13.0)),
                                    )
                                    .child(StatusCell::new(status).size(CellSize::Sm))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .w_16()
                                                    .flex_shrink_0()
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(cell_word_of(status)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().text_color(theme().muted_foreground).min_w_0(),
                                            )
                                            .child(meaning),
                                    )
                            }),
                    ),
            )
    }
}

pub struct AgentOps02 {
    key: Key,
}

component!(AgentOps02);
ndekoui_gpui::default_new!(AgentOps02);

#[allow(dead_code)]
impl AgentOps02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentOps02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let cases = cases_of(&state);
        let is_ready = can_ship(&state);
        let ship_hint = ship_hint_of(&state);
        let message = spoken_unless(is_autoplaying, &ship_hint).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let shown_count = cases.len();
        let all_cases = cases_word_of(CASE_COUNT);
        let open_case = state.open_id.map(case_of);
        let has_no_open = open_case.is_none();
        let is_run_pressed = pressed == Some("run");
        let is_ship_pressed = pressed == Some("ship");
        let pick_filter = {
            let session = session.clone();
            move |value: String| {
                let filter = filter_of(&value);
                session.act(EvalAction::Filter(filter));
            }
        };
        let open = {
            let session = session.clone();
            move |id: &'static str| session.act(EvalAction::Opened(id))
        };
        let show_all = {
            let session = session.clone();
            move |_: ()| session.act(EvalAction::Filter(Filter::All))
        };
        let decide = {
            let session = session.clone();
            move |(id, verdict): (&'static str, Verdict)| {
                session.act(EvalAction::Verdict(id, verdict));
            }
        };

        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .min_h(vh(100.0))
                            .w_full(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(72.0))
                                    .flex_col()
                                    .gap_4()
                                    .p_4()
                                    .at_container(px(768.0), |look| look.gap_5().p_8()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_3()
                                            .gap_y_2(),
                                    )
                                    .child(
                                        BrandTile::new()
                                            .brand(PROMPT.brand)
                                            .size(BrandTileSize::Lg)
                                            .title(PROMPT.model),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_40()
                                                    .flex_1()
                                                    .flex_col()
                                                    .line_height(relative(1.25)),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_lg()
                                                            .line_height(rems(1.75))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance(),
                                                    )
                                                    .child(PROMPT.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(format!("{} · {}", PROMPT.team, PROMPT.model)),
                                            ),
                                    )
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay({
                                                let session = session.clone();
                                                move |_| session.restart()
                                            })
                                            .label("Replay the run"),
                                    )
                                    .child(
                                        MorphButton::new()
                                            .look(pressed_solid_of(is_run_pressed))
                                            .r#type("button")
                                            .state(run_state_of(state.phase))
                                            .labels(run_labels())
                                            .idle_icon(move || PlayIcon::new().into_any_element())
                                            .variant(run_variant_of(state.phase))
                                            .on_click({
                                                let session = session.clone();
                                                move |_| session.act(EvalAction::Run)
                                            }),
                                    ),
                            )
                            .child(Versions::new(state))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_4()
                                            .at_container(
                                                px(896.0),
                                                |look| look.flex_row().items_start().gap_5(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().min_w_0().flex_1().flex_col().gap_3(),
                                            )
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
                                                        Segments::new()
                                                            .look(
                                                                Look::new()
                                                                    .w_full()
                                                                    .at_container(px(384.0), |look| look.w_72()),
                                                            )
                                                            .value(state.filter.value())
                                                            .segments(filter_segments())
                                                            .on_value_change(pick_filter)
                                                            .label("Show cases"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0))
                                                                    .tabular(),
                                                            )
                                                            .child(format!("{shown_count} of {all_cases}")),
                                                    ),
                                            )
                                            .child(
                                                CaseGrid::new(state, cases)
                                                    .pressed(pressed)
                                                    .on_open(open)
                                                    .on_show_all(show_all)
                                                    .on_verdict(decide),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .flex_wrap()
                                                            .items_center()
                                                            .justify_between()
                                                            .gap_x_4()
                                                            .gap_y_2()
                                                            .px_1(),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .min_w_0()
                                                                    .text_size(px(13.0)),
                                                            )
                                                            .child(
                                                                Swap::new()
                                                                    .swap_key(ship_hint.clone())
                                                                    .content(move || ship_hint.clone()),
                                                            ),
                                                    )
                                                    .child(
                                                        MorphButton::new()
                                                            .look(pressed_solid_of(is_ship_pressed))
                                                            .r#type("button")
                                                            .size(ButtonSize::Lg)
                                                            .state(state.ship)
                                                            .labels(ship_labels())
                                                            .idle_icon(move || RocketIcon::new().into_any_element())
                                                            .variant(ship_variant_of(is_ready))
                                                            .disabled(!is_ready)
                                                            .on_click({
                                                                let session = session.clone();
                                                                move |_| session.act(EvalAction::Ship)
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(aside_look())
                                            .role(Role::Complementary)
                                            .aria_label("Case")
                                            .child(
                                                AnimatedSize::new()
                                                    .when(has_no_open, |parent| parent.child(Legend::new()))
                                                    .children(
                                                        open_case
                                                            .into_iter()
                                                            .map(|entry| {
                                                                div()
                                                                    .id(entry.id)
                                                                    .look(
                                                                        Look::new()
                                                                            .flex()
                                                                            .flex_col()
                                                                            .gap_3()
                                                                            .transition(Moves::OPACITY, 300, Curve::Default)
                                                                            .starting(|look| look.opacity(0.0)),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new().flex().items_start().justify_between().gap_2(),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_sm()
                                                                                            .line_height(rems(1.75))
                                                                                            .font_weight(FontWeight::MEDIUM),
                                                                                    )
                                                                                    .child(entry.name),
                                                                            )
                                                                            .child(
                                                                                Button::new()
                                                                                    .look(Look::new().text_color(theme().muted_foreground))
                                                                                    .r#type("button")
                                                                                    .variant(ButtonVariant::Ghost)
                                                                                    .size(ButtonSize::IconSm)
                                                                                    .aria_label("Close the case")
                                                                                    .on_click({
                                                                                        let session = session.clone();
                                                                                        move |_| session.act(EvalAction::Closed)
                                                                                    })
                                                                                    .child(XIcon::new()),
                                                                            ),
                                                                    )
                                                                    .child(
                                                                        CaseDetail::new(entry, state)
                                                                            .pressed(pressed)
                                                                            .on_verdict(decide),
                                                                    )
                                                            }),
                                                    ),
                                            ),
                                    ),
                            ),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe()),
            )
    }
}
