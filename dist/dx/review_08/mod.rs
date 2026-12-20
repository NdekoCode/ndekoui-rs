use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, ChevronDownIcon, GitMergeIcon, TriangleAlertIcon};
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::motion_word_roll::WordRoll;
use crate::components::use_agent_run::RunScriptStep;
use crate::components::use_demo_run::{DemoRunOptions, use_demo_run};
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_timeouts::use_timeouts;
use crate::components::agent_run::{
    CallStatus, RunEvent, RunOutcome, RunSnapshot, RunStatus, SeriesSlot, ToolCall, ToolCallPatch,
    series_color_of,
};
use crate::components::motion_presets::rise_presence_of;
use crate::components::words::count_of;
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::{Fold, Swap};
use crate::components::live_region::LiveRegion;
use crate::components::mesh_tile::MeshTile;
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::replay_button::ReplayButton;

use self::parts::path_parts::path_parts_of;

/// An agent working on its own branch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatrixAgent {
    pub id: &'static str,
    pub name: &'static str,
    pub series: SeriesSlot,
}

/// A file the agents may edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatrixFile {
    pub id: &'static str,
    pub path: &'static str,
}

/// Where an agent's edit of a file stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditState {
    Untouched,
    Writing,
    Changed,
}

/// One way to write the overlapping lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Approach {
    pub summary: &'static str,
    pub lines: &'static [&'static str],
}

/// Two agents changed the same lines of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub file_id: &'static str,
    /// Where the two edits overlap: "lines 16 to 19".
    pub place: &'static str,
    pub agents: [&'static str; 2],
    pub approaches: &'static [(&'static str, Approach)],
    pub combined: Approach,
}

/// How a conflict was settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settlement {
    /// The agent whose approach was kept, or "combined".
    pub choice: &'static str,
}

/// The settlement of each file, by file id.
type Settlements = Vec<(&'static str, Settlement)>;

const COMBINED: &str = "combined";

const CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

const FILE_BUTTON: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex h-9 w-full min-w-0 cursor-pointer items-center gap-1.5 rounded-md px-2 text-start outline-none focus-visible:ring-[3px]";

const CARD: &str =
    "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex min-w-0 flex-col gap-2 rounded-lg p-3";

const CODE: &str =
    "bg-card hairline-ring ring-border overflow-x-auto rounded-md p-2 font-mono text-xs leading-5";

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

/// Two agents changed the same lines once both of their edits have landed.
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

/// The agents of a conflict with their approaches.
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
    format!("{shown}\u{2019}s kept")
}

fn status_words_of(settlement: Option<Settlement>, agents: &[MatrixAgent]) -> String {
    let Some(kept) = settlement else {
        return "Conflict".to_string();
    };
    kept_words_of(kept, agents)
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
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

fn row_tone_of(is_open_conflict: bool) -> &'static str {
    if is_open_conflict {
        return "bg-warning/[0.07]";
    }
    ""
}

fn is_kept_by(settlement: Option<Settlement>, agent_id: &str) -> bool {
    let Some(settlement) = settlement else {
        return false;
    };
    let is_chosen = settlement.choice == agent_id;
    let is_combined = settlement.choice == COMBINED;
    is_chosen || is_combined
}

/// The mark of a kept edit, in the agent's colour.
#[component]
fn KeptMark(color: &'static str) -> Element {
    rsx! {
        span {
            "aria-hidden": "true",
            style: "--gem:{color}",
            class: "gem-plate inline-flex size-3.5 items-center justify-center rounded-[4px]",
            CheckIcon { class: "size-2.5", stroke_width: 3.0 }
        }
    }
}

/// The mark of an edit as it stands: a dot while it is written, a square
/// once it changed the file.
fn cell_mark_of(state: EditState, color: &'static str) -> Element {
    match state {
        EditState::Writing => rsx! {
            span {
                "aria-hidden": "true",
                style: "background-color:{color}",
                class: "size-2.5 animate-pulse rounded-full",
            }
        },
        EditState::Changed => rsx! {
            span {
                "aria-hidden": "true",
                style: "background-color:{color}",
                class: "size-2.5 rounded-[3px]",
            }
        },
        EditState::Untouched => rsx! {
            span {
                "aria-hidden": "true",
                class: "bg-foreground/15 size-1.5 rounded-full",
            }
        },
    }
}

/// An agent's edit of a file, with its words for screen readers.
#[component]
fn EditCell(state: EditState, agent: MatrixAgent, is_kept: bool) -> Element {
    let color = series_color_of(agent.series);
    let mark_key = cell_key_of(state, is_kept);
    let word = cell_word_of(state);
    rsx! {
        span { class: "flex h-9 items-center justify-center",
            Swap { swap_key: mark_key, class: "size-3.5 justify-center",
                if is_kept {
                    KeptMark { color }
                } else {
                    {cell_mark_of(state, color)}
                }
            }
            span { class: "sr-only",
                "{agent.name}"
                ": "
                "{word}"
                if is_kept {
                    ", kept"
                }
            }
        }
    }
}

/// One agent's way to write the overlapping lines, with Use.
#[component]
fn ApproachCard(
    agent: MatrixAgent,
    approach: Approach,
    place: &'static str,
    on_use: EventHandler<()>,
) -> Element {
    let color = series_color_of(agent.series);
    let code = approach.lines.join("\n");
    rsx! {
        div { class: CARD,
            div { class: "flex items-center gap-2",
                MeshTile { seed: agent.name, color }
                span { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                    "{agent.name}"
                    "\u{2019}s approach"
                }
                span { class: "text-muted-foreground shrink-0 text-xs", "{place}" }
            }
            p { class: "text-muted-foreground text-xs leading-5", "{approach.summary}" }
            pre { class: CODE,
                code { "{code}" }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| on_use.call(()),
                class: "self-start",
                "Use "
                "{agent.name}"
                "\u{2019}s"
            }
        }
    }
}

/// Both approaches side by side, or the two combined, to keep one.
#[component]
fn ConflictPanel(
    conflict: Conflict,
    agents: &'static [MatrixAgent],
    on_settle: EventHandler<&'static str>,
) -> Element {
    let mut is_combining = use_signal(|| false);
    let sides = sides_of(&conflict, agents);
    let combined_code = conflict.combined.lines.join("\n");
    rsx! {
        AnimatedSize {
            div { class: "flex flex-col gap-3 px-1 pt-1 pb-3",
                if !is_combining() {
                    div { class: "grid grid-cols-1 gap-2 @xl:grid-cols-2",
                        for (agent, approach) in sides {
                            ApproachCard {
                                key: "{agent.id}",
                                agent,
                                approach,
                                place: conflict.place,
                                on_use: move |()| on_settle.call(agent.id),
                            }
                        }
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| is_combining.set(true),
                        class: "self-start",
                        GitMergeIcon {}
                        "Combine"
                    }
                }
                if is_combining() {
                    div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col gap-2 rounded-lg p-3 transition-opacity duration-200 starting:opacity-0",
                        span { class: "text-[13px] font-medium", "Combined" }
                        p { class: "text-muted-foreground text-xs leading-5",
                            "{conflict.combined.summary}"
                        }
                        pre { class: CODE,
                            code { "{combined_code}" }
                        }
                        span { class: "flex flex-wrap items-center gap-2",
                            Button {
                                r#type: "button",
                                size: ButtonSize::Sm,
                                onclick: move |_| on_settle.call(COMBINED),
                                "Keep combined"
                            }
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: move |_| is_combining.set(false),
                                "Back to both"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The path of a file, its folder hidden on narrow screens.
fn path_of(path: &'static str) -> Element {
    let parts = path_parts_of(path);
    let folder = parts.folder;
    let name = parts.name;
    rsx! {
        span { class: "min-w-0 truncate font-mono text-xs",
            span { class: "text-muted-foreground hidden @md:inline", "{folder}" }
            "{name}"
        }
    }
}

/// The file's cell: its path, and once its conflict shows, a button that
/// opens it.
#[component]
fn FileCell(
    file: MatrixFile,
    is_conflict_shown: bool,
    settlement: Option<Settlement>,
    agents: &'static [MatrixAgent],
    is_open: bool,
    panel_id: String,
    on_toggle: EventHandler<()>,
) -> Element {
    let has_conflict = conflict_of(file.id).is_some();
    let is_selectable = has_conflict && is_conflict_shown;
    let is_unsettled = settlement.is_none();
    let is_open_conflict = is_selectable && is_unsettled;
    if !is_selectable {
        return rsx! {
            span { class: "flex h-9 min-w-0 items-center px-2", {path_of(file.path)} }
        };
    }
    let status_words = status_words_of(settlement, agents);
    let turn = chevron_turn_of(is_open);
    let chevron_class = cn(&[CHEVRON, turn]);
    rsx! {
        button {
            r#type: "button",
            "aria-expanded": "{is_open}",
            "aria-controls": panel_id,
            onclick: move |_| on_toggle.call(()),
            class: FILE_BUTTON,
            Swap {
                swap_key: is_open_conflict.to_string(),
                class: "size-3.5 shrink-0",
                if is_open_conflict {
                    TriangleAlertIcon { class: "text-warning-foreground size-3.5" }
                } else {
                    CheckIcon { class: "text-success-foreground size-3.5" }
                }
            }
            {path_of(file.path)}
            span { class: "text-muted-foreground ms-auto hidden shrink-0 text-[11px] @sm:inline",
                "{status_words}"
            }
            ChevronDownIcon { class: chevron_class }
        }
    }
}

/// A file's row of edits, and under it the panel of its conflict once it
/// shows.
#[component]
fn FileRows(
    file: MatrixFile,
    agents: &'static [MatrixAgent],
    run: RunSnapshot,
    settlement: Option<Settlement>,
    is_open: bool,
    panel_id: String,
    on_toggle: EventHandler<()>,
    on_settle: EventHandler<&'static str>,
) -> Element {
    let conflict = conflict_of(file.id);
    let is_shown = conflict_shown_of(conflict, &run);
    let is_unsettled = settlement.is_none();
    let is_open_conflict = is_shown && is_unsettled;
    let tone = row_tone_of(is_open_conflict);
    let row_class = cn(&["transition-colors duration-200", tone]);
    let panel_conflict = conflict.filter(|_| is_shown);
    let column_count = agents.len() + 1;
    let fold_id = panel_id.clone();
    rsx! {
        tr { class: row_class,
            th { scope: "row", class: "p-0 text-start font-normal",
                FileCell {
                    file,
                    is_conflict_shown: is_shown,
                    settlement,
                    agents,
                    is_open,
                    panel_id,
                    on_toggle,
                }
            }
            for agent in agents.iter() {
                td { key: "{agent.id}", class: "p-0",
                    EditCell {
                        state: edit_state_of(&run, agent.id, file.id),
                        agent: *agent,
                        is_kept: is_kept_by(settlement, agent.id),
                    }
                }
            }
        }
        if let Some(current) = panel_conflict {
            tr {
                td { colspan: "{column_count}", class: "p-0",
                    Fold { open: is_open, id: fold_id,
                        ConflictPanel { conflict: current, agents, on_settle }
                    }
                }
            }
        }
    }
}

/// Which agent edits which file, each conflict between two of them opening
/// into their two approaches to keep one or both.
#[component]
fn ConflictMatrix(
    agents: &'static [MatrixAgent],
    files: &'static [MatrixFile],
    run: RunSnapshot,
    settlements: Settlements,
    on_settle: EventHandler<(&'static str, &'static str)>,
) -> Element {
    let mut open_file_id = use_signal(|| None::<&'static str>);
    let base_id = use_id();
    let current_open = open_file_id();
    rsx! {
        table { class: "w-full table-fixed border-separate border-spacing-0",
            caption { class: "sr-only", "Files each agent is editing, with conflicts between them" }
            colgroup {
                col {}
                for agent in agents.iter() {
                    col { key: "{agent.id}", class: "w-11 @md:w-20" }
                }
            }
            thead {
                tr { class: "text-muted-foreground text-xs",
                    th {
                        scope: "col",
                        class: "h-8 px-2 text-start font-normal",
                        "File"
                    }
                    for agent in agents.iter() {
                        th {
                            key: "{agent.id}",
                            scope: "col",
                            class: "h-8 font-normal",
                            span { class: "flex items-center justify-center gap-1.5",
                                MeshTile {
                                    seed: agent.name,
                                    color: series_color_of(agent.series),
                                }
                                span { class: "hidden truncate @md:inline", "{agent.name}" }
                                span { class: "sr-only @md:hidden", "{agent.name}" }
                            }
                        }
                    }
                }
            }
            tbody {
                for file in files.iter() {
                    FileRows {
                        key: "{file.id}",
                        file: *file,
                        agents,
                        run: run.clone(),
                        settlement: settlement_of(&settlements, file.id),
                        is_open: current_open == Some(file.id),
                        panel_id: format!("{base_id}-{}", file.id),
                        on_toggle: {
                            let file_id = file.id;
                            move |()| {
                                let is_this = open_file_id() == Some(file_id);
                                if is_this {
                                    open_file_id.set(None);
                                    return;
                                }
                                open_file_id.set(Some(file_id));
                            }
                        },
                        on_settle: {
                            let file_id = file.id;
                            move |choice: &'static str| {
                                on_settle.call((file_id, choice));
                                open_file_id.set(None);
                            }
                        },
                    }
                }
            }
        }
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

/// Three agents edit files on their own branches: each conflict between
/// two of them opens into both approaches, to keep one or combine them,
/// and Merge waits until the agents finish and every conflict is settled.
#[component]
pub fn Review08() -> Element {
    let mut settlements = use_signal(Settlements::new);
    let mut merge_state = use_signal(|| MorphState::Idle);
    let mut notice = use_signal(String::new);
    let should_reduce_motion = use_prefers_reduced_motion();
    let rise = rise_presence_of(should_reduce_motion());
    let timeouts = use_timeouts();
    let demo = use_demo_run(script(), DemoRunOptions::new(initial_run()));
    let kept = use_kept_height();
    let snapshot = demo.snapshot.clone();
    let restart = demo.restart;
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
    let merged_presence = use_presence(is_merged, rise);
    let settle = move |(file_id, choice): (&'static str, &'static str)| {
        let settlement = Settlement { choice };
        let mut current = settlements.write();
        current.retain(|(id, _)| *id != file_id);
        current.push((file_id, settlement));
        notice.set(settle_notice_of(file_id, choice));
    };
    let merge = move |_: MouseEvent| {
        if !can_merge {
            return;
        }
        merge_state.set(MorphState::Busy);
        let finish = move || {
            merge_state.set(MorphState::Done);
            let branches = count_of(branch_count, "branch", Some("branches"));
            notice.set(format!("Merged {branches} into main"));
        };
        timeouts.schedule(finish, MERGING_MS);
    };
    let replay = move |()| {
        timeouts.clear_all();
        settlements.set(Settlements::new());
        merge_state.set(MorphState::Idle);
        notice.set(String::new());
        restart.call(());
    };
    rsx! {
        div {
            class: "bg-card hairline-ring ring-border @container flex w-full max-w-[44rem] flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            header { class: "flex flex-wrap items-center justify-between gap-x-3 gap-y-1 px-1",
                span { class: "text-[13px] font-medium", "Flat fee, three branches" }
                span { class: "text-muted-foreground text-xs",
                    WordRoll { text: activity }
                }
            }
            ConflictMatrix {
                agents: AGENTS,
                files: FILES,
                run: snapshot,
                settlements: current_settlements,
                on_settle: settle,
            }
            footer { class: "flex flex-wrap items-center justify-end gap-2 px-1",
                if merged_presence.is_mounted() {
                    p {
                        class: "text-muted-foreground me-auto text-xs",
                        style: merged_presence.style(),
                        "data-ndekoui-presence": merged_presence.mark(),
                        onmounted: move |event| merged_presence.on_mounted(event),
                        "main now holds every kept change"
                    }
                }
                ReplayButton {
                    is_shown: is_merged,
                    on_replay: replay,
                    label: "Run again",
                }
                MorphButton {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: merge_variant_of(can_merge),
                    state: merge_state(),
                    labels,
                    disabled: !can_merge,
                    idle_icon: rsx! {
                        GitMergeIcon {}
                    },
                    onclick: merge,
                }
            }
            LiveRegion { message: notice() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
