use gpui::ClickEvent;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, ChevronDownIcon, GitMergeIcon, TriangleAlertIcon};
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::RunScriptStep;
use crate::components::hooks::use_demo_run::{DemoRunOptions, use_demo_run};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    CallStatus, RunEvent, RunOutcome, RunSnapshot, RunStatus, SeriesSlot, ToolCall, ToolCallPatch,
    series_color_of,
};
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use super::parts::path_parts::path_parts_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatrixAgent {
    pub id: &'static str,
    pub name: &'static str,
    pub series: SeriesSlot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatrixFile {
    pub id: &'static str,
    pub path: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditState {
    Untouched,
    Writing,
    Changed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Approach {
    pub summary: &'static str,
    pub lines: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub file_id: &'static str,
    pub place: &'static str,
    pub agents: [&'static str; 2],
    pub approaches: &'static [(&'static str, Approach)],
    pub combined: Approach,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settlement {
    pub choice: &'static str,
}

type Settlements = Vec<(&'static str, Settlement)>;

const COMBINED: &str = "combined";

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn file_button_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .min_w_0()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_3()
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn code_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .overflow_x_scroll()
        .rounded(theme().radius_md)
        .p_2()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.25))
}

fn cell_word_of(state: EditState) -> &'static str {
    match state {
        EditState::Untouched => "untouched",
        EditState::Writing => "writing",
        EditState::Changed => "changed",
    }
}

fn call_id_of(agent_id: &str, file_id: &str) -> String {
    format!("{agent_id}:{file_id}")
}

fn edit_state_of(run: &RunSnapshot, agent_id: &str, file_id: &str) -> EditState {
    let call_id = call_id_of(agent_id, file_id);
    let call = run.calls.iter().find(|candidate| candidate.id == call_id);
    let Some(call) = call else {
        return EditState::Untouched;
    };
    if call.status == CallStatus::Done {
        return EditState::Changed;
    }
    EditState::Writing
}

fn has_changed(run: &RunSnapshot, agent_id: &str, file_id: &str) -> bool {
    let state = edit_state_of(run, agent_id, file_id);
    state == EditState::Changed
}

fn is_conflict_visible(conflict: &Conflict, run: &RunSnapshot) -> bool {
    let [first, second] = conflict.agents;
    let is_first_done = has_changed(run, first, conflict.file_id);
    let is_second_done = has_changed(run, second, conflict.file_id);
    is_first_done && is_second_done
}

fn settlement_of(settlements: &[(&'static str, Settlement)], file_id: &str) -> Option<Settlement> {
    let found = settlements.iter().find(|(id, _)| *id == file_id);
    let (_, settlement) = found?;
    Some(*settlement)
}

fn is_conflict_open(
    conflict: &Conflict,
    run: &RunSnapshot,
    settlements: &[(&'static str, Settlement)],
) -> bool {
    let is_visible = is_conflict_visible(conflict, run);
    let settlement = settlement_of(settlements, conflict.file_id);
    let is_settled = settlement.is_some();
    is_visible && !is_settled
}

fn conflict_of(file_id: &str) -> Option<Conflict> {
    let found = CONFLICTS.iter().find(|entry| entry.file_id == file_id);
    found.copied()
}

fn conflict_shown_of(conflict: Option<Conflict>, run: &RunSnapshot) -> bool {
    let Some(conflict) = conflict else {
        return false;
    };
    is_conflict_visible(&conflict, run)
}

fn agent_of(agents: &[MatrixAgent], agent_id: &str) -> Option<MatrixAgent> {
    let found = agents.iter().find(|candidate| candidate.id == agent_id);
    found.copied()
}

fn approach_of(conflict: &Conflict, agent_id: &str) -> Option<Approach> {
    let found = conflict.approaches.iter().find(|(id, _)| *id == agent_id);
    let (_, approach) = found?;
    Some(*approach)
}

fn sides_of(conflict: &Conflict, agents: &[MatrixAgent]) -> Vec<(MatrixAgent, Approach)> {
    let mut sides = Vec::new();
    for agent_id in conflict.agents {
        let Some(agent) = agent_of(agents, agent_id) else {
            continue;
        };
        let Some(approach) = approach_of(conflict, agent_id) else {
            continue;
        };
        sides.push((agent, approach));
    }
    sides
}

fn kept_words_of(settlement: Settlement, agents: &[MatrixAgent]) -> String {
    if settlement.choice == COMBINED {
        return "Combined".to_string();
    }
    let agent = agent_of(agents, settlement.choice);
    let name = agent.map(|found| found.name);
    let shown = name.unwrap_or("One");
    format!("{shown}’s kept")
}

fn status_words_of(settlement: Option<Settlement>, agents: &[MatrixAgent]) -> String {
    let Some(kept) = settlement else {
        return "Conflict".to_string();
    };
    kept_words_of(kept, agents)
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn cell_key_of(state: EditState, is_kept: bool) -> String {
    if is_kept {
        return "kept".to_string();
    }
    cell_word_of(state).to_string()
}

fn idle_merge_label_of(writing_count: usize, open_count: usize, branch_count: usize) -> String {
    if writing_count > 0 {
        return "Merge when the agents finish".to_string();
    }
    if open_count > 0 {
        let conflicts = count_of(open_count, "conflict", None);
        return format!("Merge, {conflicts} open");
    }
    let branches = count_of(branch_count, "branch", Some("branches"));
    format!("Merge {branches}")
}

fn merge_labels_of(writing_count: usize, open_count: usize, branch_count: usize) -> MorphLabels {
    let idle = idle_merge_label_of(writing_count, open_count, branch_count);
    MorphLabels::new(idle, "Merging", "Merged")
}

fn merge_variant_of(can_merge: bool) -> ButtonVariant {
    if can_merge {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn writing_count_of(run: &RunSnapshot) -> usize {
    let mut count = 0;
    for call in &run.calls {
        if call.status == CallStatus::Running {
            count += 1;
        }
    }
    count
}

fn activity_words_of(writing_count: usize, open_count: usize) -> String {
    if writing_count > 0 {
        let agents = count_of(writing_count, "agent", None);
        return format!("{agents} writing");
    }
    if open_count > 0 {
        return "Agents done, conflicts to settle".to_string();
    }
    "Every change settled".to_string()
}

fn row_tone_of(is_open_conflict: bool) -> Look {
    if is_open_conflict {
        return Look::new().bg(theme().warning.opacity(0.07));
    }
    Look::new()
}

fn is_kept_by(settlement: Option<Settlement>, agent_id: &str) -> bool {
    let Some(settlement) = settlement else {
        return false;
    };
    let is_chosen = settlement.choice == agent_id;
    let is_combined = settlement.choice == COMBINED;
    is_chosen || is_combined
}

struct KeptMark {
    key: Key,
    color: Hsla,
}

component!(KeptMark);

impl KeptMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            color: theme().primary,
        }
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for KeptMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { color, .. } = self;

        div()
            .look(cn([Look::new()
                .gem_plate(color)
                .flex()
                .size_3p5()
                .items_center()
                .justify_center()
                .rounded(px(4.0))]))
            .data("aria-hidden", true)
            .child(
                CheckIcon::new()
                    .look(Look::new().size_2p5())
                    .stroke_width(3.0),
            )
    }
}

fn cell_mark_of(state: EditState, color: Hsla) -> AnyElement {
    match state {
        EditState::Writing => div()
            .look(cn([
                Look::new().bg(color),
                Look::new()
                    .size_2p5()
                    .animate(Animation::Pulse)
                    .rounded_full(),
            ]))
            .data("aria-hidden", true)
            .into_any_element(),
        EditState::Changed => div()
            .look(cn([
                Look::new().bg(color),
                Look::new().size_2p5().rounded(px(3.0)),
            ]))
            .data("aria-hidden", true)
            .into_any_element(),
        EditState::Untouched => div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.15))
                    .size_1p5()
                    .rounded_full(),
            )
            .data("aria-hidden", true)
            .into_any_element(),
    }
}

struct EditCell {
    key: Key,
    state: EditState,
    agent: MatrixAgent,
    is_kept: bool,
}

component!(EditCell);

impl EditCell {
    #[track_caller]
    pub fn new(state: EditState, agent: MatrixAgent) -> Self {
        Self {
            key: Key::here(),
            state,
            agent,
            is_kept: false,
        }
    }

    pub fn is_kept(mut self, is_kept: bool) -> Self {
        self.is_kept = is_kept;
        self
    }
}

impl RenderOnce for EditCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            state,
            agent,
            is_kept,
            ..
        } = self;

        let color = series_color_of(agent.series);
        let mark_key = cell_key_of(state, is_kept);
        let word = cell_word_of(state);
        div()
            .look(Look::new().flex().h_9().items_center().justify_center())
            .child(
                Swap::new()
                    .look(Look::new().size_3p5().justify_center())
                    .swap_key(mark_key)
                    .content({
                        let is_kept = is_kept.clone();
                        move || {
                            if is_kept {
                                KeptMark::new().color(color).into_any_element()
                            } else {
                                cell_mark_of(state, color)
                            }
                        }
                    }),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(format!("{}: {word}", agent.name))
                    .when(is_kept, |parent| parent.child(", kept")),
            )
    }
}

struct ApproachCard {
    key: Key,
    agent: MatrixAgent,
    approach: Approach,
    place: &'static str,
    on_use: EventHandler<()>,
}

component!(ApproachCard);

impl ApproachCard {
    #[track_caller]
    pub fn new(agent: MatrixAgent, approach: Approach) -> Self {
        Self {
            key: Key::here(),
            agent,
            approach,
            place: "",
            on_use: Callback::new(|_| {}),
        }
    }

    pub fn place(mut self, place: &'static str) -> Self {
        self.place = place;
        self
    }

    pub fn on_use(mut self, on_use: impl Fn(()) + 'static) -> Self {
        self.on_use = Callback::new(on_use);
        self
    }
}

impl RenderOnce for ApproachCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            agent,
            approach,
            place,
            on_use,
            ..
        } = self;

        let color = series_color_of(agent.series);
        let code = approach.lines.join("\n");
        div()
            .look(card_look())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(MeshTile::new().seed(agent.name).color(color))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(format!("{}’s approach", agent.name)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(place),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(approach.summary),
            )
            .child(
                div()
                    .look(cn([Look::new().font_family(MONO), code_look()]))
                    .child(div().look(Look::new().font_family(MONO)).child(code)),
            )
            .child(
                Button::new()
                    .look(Look::new().self_start())
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| on_use.call(()))
                    .child(format!("Use {}’s", agent.name)),
            )
    }
}

struct ConflictPanel {
    key: Key,
    conflict: Conflict,
    agents: &'static [MatrixAgent],
    on_settle: EventHandler<&'static str>,
}

component!(ConflictPanel);

impl ConflictPanel {
    #[track_caller]
    pub fn new(conflict: Conflict, agents: &'static [MatrixAgent]) -> Self {
        Self {
            key: Key::here(),
            conflict,
            agents,
            on_settle: Callback::new(|_| {}),
        }
    }

    pub fn on_settle(mut self, on_settle: impl Fn(&'static str) + 'static) -> Self {
        self.on_settle = Callback::new(on_settle);
        self
    }
}

impl RenderOnce for ConflictPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            conflict,
            agents,
            on_settle,
            ..
        } = self;

        let is_combining = use_signal(window, cx, || false);
        let sides = sides_of(&conflict, agents);
        let combined_code = conflict.combined.lines.join("\n");
        AnimatedSize::new().child(
            div()
                .look(Look::new().flex().flex_col().gap_3().px_1().pt_1().pb_3())
                .when(!is_combining(), |parent| {
                    parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .grid()
                                        .grid_cols(1)
                                        .gap_2()
                                        .at_container(px(576.0), |look| look.grid_cols(2)),
                                )
                                .children(sides.into_iter().map(|(agent, approach)| {
                                    ApproachCard::new(agent, approach)
                                        .key(agent.id)
                                        .place(conflict.place)
                                        .on_use({
                                            let on_settle = on_settle.clone();
                                            move |()| on_settle.call(agent.id)
                                        })
                                })),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().self_start())
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let is_combining = is_combining.clone();
                                    move |_| is_combining.set(true)
                                })
                                .child(GitMergeIcon::new())
                                .child("Combine"),
                        )
                })
                .when(is_combining(), |parent| {
                    parent.child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .rounded(theme().radius_lg)
                                    .p_3()
                                    .transition(Moves::OPACITY, 200, Curve::Default)
                                    .dark(|look| look.bg(theme().foreground.opacity(0.05)))
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Combined"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(conflict.combined.summary),
                            )
                            .child(
                                div()
                                    .look(cn([Look::new().font_family(MONO), code_look()]))
                                    .child(
                                        div()
                                            .look(Look::new().font_family(MONO))
                                            .child(combined_code),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_| on_settle.call(COMBINED))
                                            .child("Keep combined"),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_| is_combining.set(false))
                                            .child("Back to both"),
                                    ),
                            ),
                    )
                }),
        )
    }
}

fn path_of(path: &'static str) -> AnyElement {
    let parts = path_parts_of(path);
    let folder = parts.folder;
    let name = parts.name;
    div()
        .look(
            Look::new()
                .min_w_0()
                .truncate()
                .font_family(MONO)
                .text_xs()
                .line_height(rems(1.0)),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .hidden()
                        .at_container(px(448.0), |look| look.block()),
                )
                .child(folder.to_string()),
        )
        .child(name.to_string())
        .into_any_element()
}

#[allow(dead_code)]
struct FileCell {
    key: Key,
    file: MatrixFile,
    is_conflict_shown: bool,
    settlement: Option<Settlement>,
    agents: &'static [MatrixAgent],
    is_open: bool,
    panel_id: String,
    on_toggle: EventHandler<()>,
}

component!(FileCell);

#[allow(dead_code)]
impl FileCell {
    #[track_caller]
    pub fn new(file: MatrixFile, agents: &'static [MatrixAgent]) -> Self {
        Self {
            key: Key::here(),
            file,
            is_conflict_shown: false,
            settlement: None,
            agents,
            is_open: false,
            panel_id: String::new(),
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_conflict_shown(mut self, is_conflict_shown: bool) -> Self {
        self.is_conflict_shown = is_conflict_shown;
        self
    }

    pub fn settlement(mut self, settlement: Settlement) -> Self {
        self.settlement = Some(settlement);
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn panel_id(mut self, panel_id: impl Into<String>) -> Self {
        self.panel_id = panel_id.into();
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for FileCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            file,
            is_conflict_shown,
            settlement,
            agents,
            is_open,
            on_toggle,
            ..
        } = self;

        let has_conflict = conflict_of(file.id).is_some();
        let is_selectable = has_conflict && is_conflict_shown;
        let is_unsettled = settlement.is_none();
        let is_open_conflict = is_selectable && is_unsettled;
        if !is_selectable {
            return div()
                .look(Look::new().flex().h_9().min_w_0().items_center().px_2())
                .child(path_of(file.path))
                .into_any_element();
        }
        let status_words = status_words_of(settlement, agents);
        let turn = chevron_turn_of(is_open);
        let own_chevron_look = cn([chevron_look(), turn]);
        html::button()
            .look(file_button_look())
            .aria_expanded(is_open)
            .on_click(move |_| on_toggle.call(()))
            .child(
                Swap::new()
                    .look(Look::new().size_3p5().flex_shrink_0())
                    .swap_key(is_open_conflict.to_string())
                    .content(move || {
                        if is_open_conflict {
                            TriangleAlertIcon::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().warning_foreground)
                                        .size_3p5(),
                                )
                                .into_any_element()
                        } else {
                            CheckIcon::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().success_foreground)
                                        .size_3p5(),
                                )
                                .into_any_element()
                        }
                    }),
            )
            .child(path_of(file.path))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .ml_auto()
                            .hidden()
                            .flex_shrink_0()
                            .text_size(px(11.0))
                            .at_container(px(384.0), |look| look.block()),
                    )
                    .child(status_words),
            )
            .child(ChevronDownIcon::new().look(own_chevron_look))
            .into_any_element()
    }
}

struct FileRows {
    key: Key,
    file: MatrixFile,
    agents: &'static [MatrixAgent],
    run: RunSnapshot,
    settlement: Option<Settlement>,
    is_open: bool,
    panel_id: String,
    on_toggle: EventHandler<()>,
    on_settle: EventHandler<&'static str>,
}

roots!(FileRows);

impl FileRows {
    #[track_caller]
    pub fn new(file: MatrixFile, agents: &'static [MatrixAgent], run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            file,
            agents,
            run,
            settlement: None,
            is_open: false,
            panel_id: String::new(),
            on_toggle: Callback::new(|_| {}),
            on_settle: Callback::new(|_| {}),
        }
    }

    pub fn settlement(mut self, settlement: Settlement) -> Self {
        self.settlement = Some(settlement);
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn panel_id(mut self, panel_id: impl Into<String>) -> Self {
        self.panel_id = panel_id.into();
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_settle(mut self, on_settle: impl Fn(&'static str) + 'static) -> Self {
        self.on_settle = Callback::new(on_settle);
        self
    }
}

impl RenderRoots for FileRows {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            file,
            agents,
            run,
            settlement,
            is_open,
            panel_id,
            on_toggle,
            on_settle,
            ..
        } = self;

        let conflict = conflict_of(file.id);
        let is_shown = conflict_shown_of(conflict, &run);
        let is_unsettled = settlement.is_none();
        let is_open_conflict = is_shown && is_unsettled;
        let tone = row_tone_of(is_open_conflict);
        let row_look = cn([
            Look::new().transition(Moves::COLORS, 200, Curve::Default),
            tone,
        ]);
        let panel_conflict = conflict.filter(|_| is_shown);
        let column_count = agents.len() + 1;
        let fold_id = panel_id.clone();
        Roots::new()
            .child(
                html::table_row()
                    .look(row_look)
                    .child(
                        html::table_cell()
                            .look(
                                Look::new()
                                    .p_0()
                                    .text_left()
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child(
                                FileCell::new(file, agents)
                                    .is_conflict_shown(is_shown)
                                    .when_some(settlement, |parent, settlement| {
                                        parent.settlement(settlement)
                                    })
                                    .is_open(is_open)
                                    .panel_id(panel_id)
                                    .on_toggle(move |event| on_toggle.call(event)),
                            ),
                    )
                    .children(agents.iter().map(|agent| {
                        html::table_cell()
                            .key(agent.id)
                            .look(Look::new().p_0())
                            .child(
                                EditCell::new(edit_state_of(&run, agent.id, file.id), *agent)
                                    .is_kept(is_kept_by(settlement, agent.id)),
                            )
                    })),
            )
            .when_some(panel_conflict, |parent, current| {
                parent.child(
                    html::table_row().child(
                        html::table_cell()
                            .look(Look::new().p_0())
                            .colspan(column_count)
                            .child(
                                Fold::new().open(is_open).id(fold_id).child(
                                    ConflictPanel::new(current, agents)
                                        .on_settle(move |event| on_settle.call(event)),
                                ),
                            ),
                    ),
                )
            })
    }
}

/// Under this width of the table the agents have no name.
const NAMES_FROM: f64 = 448.0;

fn agent_column_look(has_names: bool) -> Look {
    let look = Look::new().h_8().font_weight(FontWeight::NORMAL);
    if has_names {
        return look.w_20();
    }
    look.w_11()
}

struct ConflictMatrix {
    key: Key,
    agents: &'static [MatrixAgent],
    files: &'static [MatrixFile],
    run: RunSnapshot,
    settlements: Settlements,
    on_settle: EventHandler<(&'static str, &'static str)>,
}

component!(ConflictMatrix);

impl ConflictMatrix {
    #[track_caller]
    pub fn new(
        agents: &'static [MatrixAgent],
        files: &'static [MatrixFile],
        run: RunSnapshot,
        settlements: Settlements,
    ) -> Self {
        Self {
            key: Key::here(),
            agents,
            files,
            run,
            settlements,
            on_settle: Callback::new(|_| {}),
        }
    }

    pub fn on_settle(mut self, on_settle: impl Fn((&'static str, &'static str)) + 'static) -> Self {
        self.on_settle = Callback::new(on_settle);
        self
    }
}

impl RenderOnce for ConflictMatrix {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agents,
            files,
            run,
            settlements,
            on_settle,
            ..
        } = self;

        let open_file_id = use_signal(window, cx, || None::<&'static str>);
        let base_id = use_id(window, cx);
        let current_open = open_file_id();
        let has_names = use_signal(window, cx, || true);
        let agent_look = agent_column_look(has_names());
        html::table()
            .data("table-fixed", true)
            .look(Look::new().w_full())
            .on_resize(move |event: html::ResizeEvent| {
                let Ok(table) = event.get_border_box_size();
                let is_wide = table.width >= NAMES_FROM;
                if has_names() != is_wide {
                    has_names.set(is_wide);
                }
            })
            .child(
                html::caption()
                    .look(Look::new().sr_only())
                    .child("Files each agent is editing, with conflicts between them"),
            )
            .child(
                html::table_part().child(
                    html::table_row()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(
                            html::table_cell()
                                .look(
                                    Look::new()
                                        .h_8()
                                        .px_2()
                                        .text_left()
                                        .font_weight(FontWeight::NORMAL),
                                )
                                .child("File"),
                        )
                        .children(agents.iter().map(|agent| {
                            html::table_cell()
                                .key(agent.id)
                                .look(agent_look.clone())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .gap_1p5(),
                                        )
                                        .child(
                                            MeshTile::new()
                                                .seed(agent.name)
                                                .color(series_color_of(agent.series)),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .hidden()
                                                        .truncate()
                                                        .at_container(px(448.0), |look| {
                                                            look.block()
                                                        }),
                                                )
                                                .child(agent.name),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .sr_only()
                                                        .at_container(px(448.0), |look| {
                                                            look.hidden()
                                                        }),
                                                )
                                                .child(agent.name),
                                        ),
                                )
                        })),
                ),
            )
            .child(html::table_part().children(files.iter().flat_map(|file| {
                FileRows::new(*file, agents, run.clone())
                    .key(file.id)
                    .when_some(
                        settlement_of(&settlements, file.id),
                        |parent, settlement| parent.settlement(settlement),
                    )
                    .is_open(current_open == Some(file.id))
                    .panel_id(format!("{base_id}-{}", file.id))
                    .on_toggle({
                        let file_id = file.id;
                        {
                            let open_file_id = open_file_id.clone();
                            move |()| {
                                let is_this = open_file_id() == Some(file_id);
                                if is_this {
                                    open_file_id.set(None);
                                    return;
                                }
                                open_file_id.set(Some(file_id));
                            }
                        }
                    })
                    .on_settle({
                        let file_id = file.id;
                        {
                            let on_settle = on_settle.clone();
                            let open_file_id = open_file_id.clone();
                            move |choice: &'static str| {
                                on_settle.call((file_id, choice));
                                open_file_id.set(None);
                            }
                        }
                    })
                    .roots(window, cx)
            })))
    }
}

const AGENTS: &[MatrixAgent] = &[
    MatrixAgent {
        id: "coder",
        name: "Coder",
        series: SeriesSlot::Five,
    },
    MatrixAgent {
        id: "reviewer",
        name: "Reviewer",
        series: SeriesSlot::Four,
    },
    MatrixAgent {
        id: "writer",
        name: "Writer",
        series: SeriesSlot::Three,
    },
];

const FILES: &[MatrixFile] = &[
    MatrixFile {
        id: "fee",
        path: "src/billing/pallet-fee.ts",
    },
    MatrixFile {
        id: "tiers",
        path: "src/billing/pallet-tiers.ts",
    },
    MatrixFile {
        id: "checkout",
        path: "src/orders/checkout.ts",
    },
    MatrixFile {
        id: "test",
        path: "src/billing/pallet-fee.test.ts",
    },
    MatrixFile {
        id: "docs",
        path: "docs/pricing.md",
    },
];

const CONFLICTS: &[Conflict] = &[
    Conflict {
        file_id: "fee",
        place: "lines 16 to 18",
        agents: ["coder", "reviewer"],
        approaches: &[
            (
                "coder",
                Approach {
                    summary: "Checks the pallet count where the fee is billed.",
                    lines: &[
                        "if (order.pallets >= FLAT_FROM_PALLETS) {",
                        "  return money(order.pallets * FLAT_FEE_EUR);",
                        "}",
                    ],
                },
            ),
            (
                "reviewer",
                Approach {
                    summary: "Moves the check into isFlatOrder, which also looks at the start date.",
                    lines: &[
                        "if (isFlatOrder(order)) {",
                        "  return money(order.pallets * FLAT_FEE_EUR);",
                        "}",
                    ],
                },
            ),
        ],
        combined: Approach {
            summary: "Keeps the helper from Reviewer and names the result as Coder did.",
            lines: &[
                "const isFlat = isFlatOrder(order);",
                "if (isFlat) {",
                "  return money(order.pallets * FLAT_FEE_EUR);",
                "}",
            ],
        },
    },
    Conflict {
        file_id: "docs",
        place: "line 3",
        agents: ["writer", "reviewer"],
        approaches: &[
            (
                "writer",
                Approach {
                    summary: "Leads with the date the change starts.",
                    lines: &[
                        "From 1 October, orders of 40 pallets or more pay a flat 18.40 EUR per pallet.",
                    ],
                },
            ),
            (
                "reviewer",
                Approach {
                    summary: "Adds the year so the page still reads right next autumn.",
                    lines: &[
                        "Orders of 40 pallets or more pay 18.40 EUR per pallet from 1 October 2026.",
                    ],
                },
            ),
        ],
        combined: Approach {
            summary: "The order of Writer with the year of Reviewer.",
            lines: &[
                "From 1 October 2026, orders of 40 pallets or more pay a flat 18.40 EUR per pallet.",
            ],
        },
    },
];

const MERGING_MS: u64 = 900;

fn start_edit(agent_id: &str, file_id: &str) -> RunEvent {
    let call = ToolCall {
        id: call_id_of(agent_id, file_id),
        tool: "edit_file".to_string(),
        label: file_id.to_string(),
        agent_id: Some(agent_id.to_string()),
        status: CallStatus::Running,
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn finish_edit(agent_id: &str, file_id: &str) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: call_id_of(agent_id, file_id),
        patch,
    }
}

fn step(after: u64, event: RunEvent) -> RunScriptStep {
    RunScriptStep { after, event }
}

fn script() -> Vec<RunScriptStep> {
    vec![
        step(400, RunEvent::RunStarted { title: None }),
        step(0, start_edit("coder", "fee")),
        step(150, start_edit("reviewer", "checkout")),
        step(150, start_edit("writer", "docs")),
        step(900, finish_edit("coder", "fee")),
        step(0, start_edit("coder", "tiers")),
        step(500, finish_edit("reviewer", "checkout")),
        step(0, start_edit("reviewer", "fee")),
        step(600, finish_edit("writer", "docs")),
        step(0, finish_edit("coder", "tiers")),
        step(0, start_edit("coder", "test")),
        step(700, finish_edit("reviewer", "fee")),
        step(200, start_edit("reviewer", "docs")),
        step(700, finish_edit("coder", "test")),
        step(500, finish_edit("reviewer", "docs")),
        step(0, RunEvent::RunFinished(RunOutcome::Done)),
    ]
}

fn initial_run() -> RunSnapshot {
    RunSnapshot {
        id: "conflicts".to_string(),
        title: "Flat fee branches".to_string(),
        ..RunSnapshot::default()
    }
}

fn open_count_of(run: &RunSnapshot, settlements: &[(&'static str, Settlement)]) -> usize {
    let mut count = 0;
    for conflict in CONFLICTS {
        if is_conflict_open(conflict, run, settlements) {
            count += 1;
        }
    }
    count
}

fn settle_notice_of(file_id: &str, choice: &str) -> String {
    let file = FILES.iter().find(|candidate| candidate.id == file_id);
    let path = file.map(|found| found.path);
    let parts = path_parts_of(path.unwrap_or(file_id));
    let name = parts.name;
    if choice == COMBINED {
        return format!("Kept the combined change in {name}");
    }
    let agent = agent_of(AGENTS, choice);
    let agent_name = agent.map(|found| found.name);
    let shown = agent_name.unwrap_or("one agent");
    format!("Kept the change from {shown} in {name}")
}

pub struct Review08 {
    key: Key,
}

component!(Review08);
ndekoui_gpui::default_new!(Review08);

#[allow(dead_code)]
impl Review08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let settlements = use_signal(window, cx, Settlements::new);
        let merge_state = use_signal(window, cx, || MorphState::Idle);
        let notice = use_signal(window, cx, String::new);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let rise = rise_presence_of(should_reduce_motion());
        let timeouts = use_timeouts(window, cx);
        let demo = use_demo_run(window, cx, script(), DemoRunOptions::new(initial_run()));
        let kept = use_kept_height(window, cx);
        let snapshot = demo.snapshot.clone();
        let restart = demo.restart.clone();
        let current_settlements = settlements();
        let writing_count = writing_count_of(&snapshot);
        let open_count = open_count_of(&snapshot, &current_settlements);
        let is_quiet = writing_count == 0;
        let has_no_conflict = open_count == 0;
        let is_run_done = snapshot.status == RunStatus::Done;
        let is_ready = is_quiet && has_no_conflict;
        let can_merge = is_ready && is_run_done;
        let is_merged = merge_state() == MorphState::Done;
        let activity = activity_words_of(writing_count, open_count);
        let branch_count = AGENTS.len();
        let labels = merge_labels_of(writing_count, open_count, branch_count);
        let merged_presence = use_presence(window, cx, is_merged, rise);
        let settle = {
            let notice = notice.clone();
            let settlements = settlements.clone();
            move |(file_id, choice): (&'static str, &'static str)| {
                let settlement = Settlement { choice };
                let mut current = settlements.write();
                current.retain(|(id, _)| *id != file_id);
                current.push((file_id, settlement));
                notice.set(settle_notice_of(file_id, choice));
            }
        };
        let merge = {
            let can_merge = can_merge.clone();
            let merge_state = merge_state.clone();
            let notice = notice.clone();
            let timeouts = timeouts.clone();
            move |_: ClickEvent| {
                if !can_merge {
                    return;
                }
                merge_state.set(MorphState::Busy);
                let finish = {
                    let branch_count = branch_count.clone();
                    let merge_state = merge_state.clone();
                    let notice = notice.clone();
                    move || {
                        merge_state.set(MorphState::Done);
                        let branches = count_of(branch_count, "branch", Some("branches"));
                        notice.set(format!("Merged {branches} into main"));
                    }
                };
                timeouts.schedule(finish, MERGING_MS);
            }
        };
        let replay = {
            let merge_state = merge_state.clone();
            let notice = notice.clone();
            move |()| {
                timeouts.clear_all();
                settlements.set(Settlements::new());
                merge_state.set(MorphState::Idle);
                notice.set(String::new());
                restart.call(());
            }
        };
        div()
            .look(cn([
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .container()
                    .flex()
                    .w_full()
                    .max_w(rems(44.0))
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_1()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Flat fee, three branches"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(WordRoll::new().text(activity)),
                    ),
            )
            .child(
                ConflictMatrix::new(AGENTS, FILES, snapshot, current_settlements).on_settle(settle),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .px_1(),
                    )
                    .when(merged_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mr_auto()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                    merged_presence.look(),
                                ]))
                                .child("main now holds every kept change")
                                .carried(merged_presence),
                        )
                    })
                    .child(
                        ReplayButton::new()
                            .is_shown(is_merged)
                            .on_replay(replay)
                            .label("Run again"),
                    )
                    .child(
                        MorphButton::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(merge_variant_of(can_merge))
                            .state(merge_state())
                            .labels(labels)
                            .disabled(!can_merge)
                            .idle_icon(move || GitMergeIcon::new().into_any_element())
                            .on_click(merge),
                    ),
            )
            .child(LiveRegion::new().message(notice()))
            .child(demo.probe())
            .child(kept.probe())
    }
}
