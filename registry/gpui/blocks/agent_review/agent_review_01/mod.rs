pub mod checks;
pub mod data;
pub mod session;
pub mod timeline;

use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{GitBranchIcon, GitMergeIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use self::checks::ChecksBox;
use self::data::{CODER, ISSUE};
use self::session::{
    IssueStatus, LOOP_AFTER_MS, PlanStatus, TaskAction, all_checks_passed, initial, reducer,
    resting, script,
};
use self::timeline::{CoderTile, Timeline};

const STATUS_LABELS: [&str; 4] = ["Planned", "In progress", "In review", "Merged"];

fn status_word_of(status: IssueStatus) -> &'static str {
    match status {
        IssueStatus::Planned => STATUS_LABELS[0],
        IssueStatus::Progress => STATUS_LABELS[1],
        IssueStatus::Review => STATUS_LABELS[2],
        IssueStatus::Merged => STATUS_LABELS[3],
    }
}

fn status_color_of(status: IssueStatus) -> &'static str {
    match status {
        IssueStatus::Planned => "var(--muted-foreground)",
        IssueStatus::Progress => "var(--info)",
        IssueStatus::Review => "var(--warning)",
        IssueStatus::Merged => "var(--success)",
    }
}

fn merge_hint_of(plan: PlanStatus, can_merge: bool, merge: MorphState) -> &'static str {
    if merge == MorphState::Done {
        return "Merged into main";
    }
    if plan == PlanStatus::Pending {
        return "Starts with your approval of the plan";
    }
    if plan == PlanStatus::Changes {
        return "Stopped: the plan needs a new brief";
    }
    if can_merge {
        return "Every check passed";
    }
    "Available once every check passes"
}

fn branch_word_of(is_deleted: bool) -> &'static str {
    if is_deleted {
        return "Deleted";
    }
    "Open"
}

struct StatusChip {
    key: Key,
    status: IssueStatus,
}

component!(StatusChip);

impl StatusChip {
    #[track_caller]
    pub fn new(status: IssueStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let color = status_color_of(status);
        let text = status_word_of(status);
        let labels = STATUS_LABELS.map(String::from).to_vec();

        Chip::new()
            .look(Look::new().transition(Moves::COLORS, 300, Curve::Default))
            .color(css_color(color))
            .child(WordRoll::new().text(text).labels(labels))
    }
}

struct PropertyRow {
    key: Key,
    label: &'static str,
    children: Vec<AnyElement>,
}

component!(PropertyRow);

impl PropertyRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl ParentElement for PropertyRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PropertyRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label, children, ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_8()
                    .items_center()
                    .gap_3()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_20()
                            .flex_shrink_0(),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().items_center().gap_2())
                    .children(children),
            )
    }
}

pub struct AgentReview01 {
    key: Key,
}

component!(AgentReview01);
ndekoui_gpui::default_new!(AgentReview01);

#[allow(dead_code)]
impl AgentReview01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentReview01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let can_merge = all_checks_passed(&state.checks);
        let merge_hint = merge_hint_of(state.plan, can_merge, state.merge);
        let has_stopped = state.plan == PlanStatus::Changes;
        let is_over = session.is_finished() || has_stopped;
        let can_replay = is_over && !is_autoplaying;
        let has_activity = !state.events.is_empty();
        let branch_word = branch_word_of(state.is_branch_deleted);
        let status_word = status_word_of(state.status);
        let announcement = format!("{} is {status_word}. {merge_hint}", ISSUE.id);
        let message = spoken_unless(is_autoplaying, &announcement).to_string();
        let is_merge_pressed = pressed == Some("merge");
        let merge_look = pressed_solid_of(is_merge_pressed);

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
                            .w_full()
                            .p_4()
                            .at_container(px(768.0), |look| look.p_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(64.0))
                                    .flex_col()
                                    .gap_6(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .font_family(MONO)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(ISSUE.id),
                                            )
                                            .child(StatusChip::new(state.status))
                                            .child(
                                                div()
                                                    .look(Look::new().ml_auto())
                                                    .child(
                                                        ReplayButton::new()
                                                            .is_shown(can_replay)
                                                            .on_replay({
                                                                let session = session.clone();
                                                                move |_| session.restart()
                                                            })
                                                            .label("Replay the task"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance(),
                                            )
                                            .child(ISSUE.title),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_6()
                                            .at_container(
                                                px(768.0),
                                                |look| look.flex_row().items_start(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().min_w_0().flex_1().flex_col().gap_6(),
                                            )
                                            .role(Role::Main)
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_1p5())
                                                    .role(Role::Region)
                                                    .aria_label("Request")
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child("Request"),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().text_sm().line_height(relative(1.625)))
                                                            .child(ISSUE.request),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_3())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child("Activity"),
                                                    )
                                                    .when(
                                                        !has_activity,
                                                        |parent| {
                                                            parent
                                                                .child(
                                                                    div()
                                                                        .look(
                                                                            Look::new()
                                                                                .text_color(theme().muted_foreground)
                                                                                .text_size(px(13.0)),
                                                                        )
                                                                        .child(
                                                                            "Nothing yet. Coder starts with a plan for you to approve.",
                                                                        ),
                                                                )
                                                        },
                                                    )
                                                    .child(
                                                        Timeline::new(state.events.clone(), state.plan)
                                                            .when_some(
                                                                pressed,
                                                                |parent, pressed| parent.pressed(pressed),
                                                            )
                                                            .on_decide({
                                                                let session = session.clone();
                                                                move |decision| {
                                                                    session.act(TaskAction::PlanDecided(decision))
                                                                }
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().card)
                                                    .ring(theme().hairline, theme().border)
                                                    .flex()
                                                    .flex_col()
                                                    .gap_5()
                                                    .rounded(theme().radius_xl)
                                                    .p_4()
                                                    .shadow_css(
                                                        &[
                                                            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                                                .blur_radius(px(2.0)),
                                                        ],
                                                    )
                                                    .at_container(px(768.0), |look| look.w_80().flex_shrink_0())
                                                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
                                            )
                                            .role(Role::Complementary)
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col())
                                                    .child(
                                                        PropertyRow::new()
                                                            .label("Assignee")
                                                            .child(CoderTile::new())
                                                            .child(CODER.name),
                                                    )
                                                    .child(
                                                        PropertyRow::new()
                                                            .label("Branch")
                                                            .child(
                                                                GitBranchIcon::new()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .size_3p5()
                                                                            .flex_shrink_0(),
                                                                    ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        cn([
                                                                            Look::new().font_family(MONO),
                                                                            Look::new()
                                                                                .min_w_0()
                                                                                .truncate()
                                                                                .font_family(MONO)
                                                                                .text_xs()
                                                                                .line_height(rems(1.0)),
                                                                        ]),
                                                                    )
                                                                    .child(ISSUE.branch),
                                                            ),
                                                    )
                                                    .child(
                                                        PropertyRow::new()
                                                            .label("State")
                                                            .child(
                                                                Swap::new()
                                                                    .swap_key(branch_word)
                                                                    .content(move || branch_word),
                                                            )
                                                            .when(
                                                                state.is_branch_deleted,
                                                                |parent| {
                                                                    parent
                                                                        .child(
                                                                            Button::new()
                                                                                .look(
                                                                                    Look::new()
                                                                                        .text_color(theme().primary_ink)
                                                                                        .my_neg_1()
                                                                                        .transition(Moves::OPACITY, 300, Curve::Default)
                                                                                        .starting(|look| look.opacity(0.0)),
                                                                                )
                                                                                .r#type("button")
                                                                                .variant(ButtonVariant::Ghost)
                                                                                .size(ButtonSize::Sm)
                                                                                .on_click({
                                                                                    let session = session.clone();
                                                                                    move |_| session.act(TaskAction::Branch(false))
                                                                                })
                                                                                .child("Restore"),
                                                                        )
                                                                },
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                ChecksBox::new()
                                                    .when_some(
                                                        state.checks,
                                                        |parent, checks| parent.checks(checks),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_2())
                                                    .child(
                                                        MorphButton::new()
                                                            .look(merge_look)
                                                            .r#type("button")
                                                            .size(ButtonSize::Lg)
                                                            .state(state.merge)
                                                            .labels(
                                                                MorphLabels::new("Merge pull request", "Merging", "Merged"),
                                                            )
                                                            .idle_icon(move || GitMergeIcon::new().into_any_element())
                                                            .disabled(!can_merge)
                                                            .on_click({
                                                                let session = session.clone();
                                                                move |_| session.act(TaskAction::Merge)
                                                            }),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_center()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(
                                                                Swap::new().swap_key(merge_hint).content(move || merge_hint),
                                                            ),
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
