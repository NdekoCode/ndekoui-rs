use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, ChevronDownIcon, GitMergeIcon, TriangleAlertIcon};
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

fn kept_suffix_of(is_kept: bool) -> Option<&'static str> {
    if is_kept {
        return Some(", kept");
    }
    None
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
fn KeptMark(color: &'static str) -> impl IntoView {
    let style = format!("--gem:{color}");
    view! {
        <span
            aria-hidden="true"
            style=style
            class="gem-plate inline-flex size-3.5 items-center justify-center rounded-[4px]"
        >
            <CheckIcon class="size-2.5" stroke_width=3.0 />
        </span>
    }
}

/// The mark of an edit as it stands: a dot while it is written, a square
/// once it changed the file.
fn cell_mark_of(state: EditState, color: &'static str) -> AnyView {
    let style = format!("background-color:{color}");
    match state {
        EditState::Writing => view! {
            <span aria-hidden="true" style=style class="size-2.5 animate-pulse rounded-full"></span>
        }
        .into_any(),
        EditState::Changed => view! {
            <span aria-hidden="true" style=style class="size-2.5 rounded-[3px]"></span>
        }
        .into_any(),
        EditState::Untouched => view! {
            <span aria-hidden="true" class="bg-foreground/15 size-1.5 rounded-full"></span>
        }
        .into_any(),
    }
}

/// An agent's edit of a file, with its words for screen readers.
#[component]
fn EditCell(state: Signal<EditState>, agent: MatrixAgent, is_kept: Signal<bool>) -> impl IntoView {
    let color = series_color_of(agent.series);
    let mark_key = Signal::derive(move || cell_key_of(state.get(), is_kept.get()));
    let mark = move || {
        if is_kept.get() {
            return view! { <KeptMark color=color /> }.into_any();
        }
        cell_mark_of(state.get(), color)
    };
    let word = move || cell_word_of(state.get());
    let suffix = move || kept_suffix_of(is_kept.get());
    view! {
        <span class="flex h-9 items-center justify-center">
            <Swap swap_key=mark_key class="size-3.5 justify-center">
                {mark}
            </Swap>
            <span class="sr-only">{agent.name} ": " {word} {suffix}</span>
        </span>
    }
}

/// One agent's way to write the overlapping lines, with Use.
#[component]
fn ApproachCard(
    agent: MatrixAgent,
    approach: Approach,
    place: &'static str,
    on_use: Callback<()>,
) -> impl IntoView {
    let color = series_color_of(agent.series);
    let code = approach.lines.join("\n");
    let pick = Callback::new(move |_: ev::MouseEvent| on_use.run(()));
    view! {
        <div class=CARD>
            <div class="flex items-center gap-2">
                <MeshTile seed=agent.name color=color />
                <span class="min-w-0 flex-1 truncate text-[13px] font-medium">
                    {agent.name}
                    "\u{2019}s approach"
                </span>
                <span class="text-muted-foreground shrink-0 text-xs">{place}</span>
            </div>
            <p class="text-muted-foreground text-xs leading-5">{approach.summary}</p>
            <pre class=CODE>
                <code>{code}</code>
            </pre>
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=pick
                class="self-start"
            >
                "Use "
                {agent.name}
                "\u{2019}s"
            </Button>
        </div>
    }
}

/// Both approaches side by side, or the two combined, to keep one.
#[component]
fn ConflictPanel(
    conflict: Conflict,
    agents: &'static [MatrixAgent],
    on_settle: Callback<&'static str>,
) -> impl IntoView {
    let is_combining = RwSignal::new(false);
    let sides = sides_of(&conflict, agents);
    let combined_code = StoredValue::new(conflict.combined.lines.join("\n"));
    let combine = Callback::new(move |_: ev::MouseEvent| is_combining.set(true));
    let back = Callback::new(move |_: ev::MouseEvent| is_combining.set(false));
    let keep_combined = Callback::new(move |_: ev::MouseEvent| on_settle.run(COMBINED));
    let both = move || {
        let cards = sides
            .iter()
            .map(|(agent, approach)| {
                let agent_id = agent.id;
                let pick = Callback::new(move |()| on_settle.run(agent_id));
                view! { <ApproachCard agent=*agent approach=*approach place=conflict.place on_use=pick /> }
            })
            .collect_view();
        view! {
            <div class="grid grid-cols-1 gap-2 @xl:grid-cols-2">{cards}</div>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=combine
                class="self-start"
            >
                <GitMergeIcon />
                "Combine"
            </Button>
        }
    };
    let combined = move || {
        view! {
            <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col gap-2 rounded-lg p-3 transition-opacity duration-200 starting:opacity-0">
                <span class="text-[13px] font-medium">"Combined"</span>
                <p class="text-muted-foreground text-xs leading-5">{conflict.combined.summary}</p>
                <pre class=CODE>
                    <code>{combined_code.get_value()}</code>
                </pre>
                <span class="flex flex-wrap items-center gap-2">
                    <Button r#type="button" size=ButtonSize::Sm on_click=keep_combined>
                        "Keep combined"
                    </Button>
                    <Button r#type="button" variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=back>
                        "Back to both"
                    </Button>
                </span>
            </div>
        }
    };
    view! {
        <AnimatedSize>
            <div class="flex flex-col gap-3 px-1 pt-1 pb-3">
                <Show when=move || is_combining.get() fallback=both>
                    {combined}
                </Show>
            </div>
        </AnimatedSize>
    }
}

/// The path of a file, its folder hidden on narrow screens.
fn path_of(path: &'static str) -> impl IntoView {
    let parts = path_parts_of(path);
    view! {
        <span class="min-w-0 truncate font-mono text-xs">
            <span class="text-muted-foreground hidden @md:inline">{parts.folder}</span>
            {parts.name}
        </span>
    }
}

/// The file's cell: its path, and once its conflict shows, a button that
/// opens it.
#[component]
fn FileCell(
    file: MatrixFile,
    is_conflict_shown: Signal<bool>,
    settlement: Signal<Option<Settlement>>,
    agents: &'static [MatrixAgent],
    is_open: Signal<bool>,
    panel_id: String,
    on_toggle: Callback<()>,
) -> impl IntoView {
    let has_conflict = conflict_of(file.id).is_some();
    let is_selectable = Memo::new(move |_| has_conflict && is_conflict_shown.get());
    let is_open_conflict = Signal::derive(move || {
        let is_unsettled = settlement.with(Option::is_none);
        is_selectable.get() && is_unsettled
    });
    let swap_key = Signal::derive(move || is_open_conflict.get().to_string());
    let status_icon = move || {
        if is_open_conflict.get() {
            return view! { <TriangleAlertIcon class="text-warning-foreground size-3.5" /> }
                .into_any();
        }
        view! { <CheckIcon class="text-success-foreground size-3.5" /> }.into_any()
    };
    let status_words = move || {
        let Some(kept) = settlement.get() else {
            return "Conflict".to_string();
        };
        kept_words_of(kept, agents)
    };
    let chevron_class = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[CHEVRON, turn])
    });
    let expanded = move || is_open.get().to_string();
    let toggle = move |_: ev::MouseEvent| on_toggle.run(());
    let controls = StoredValue::new(panel_id);
    move || {
        if !is_selectable.get() {
            return view! {
                <span class="flex h-9 min-w-0 items-center px-2">{path_of(file.path)}</span>
            }
            .into_any();
        }
        view! {
            <button
                r#type="button"
                aria-expanded=expanded
                aria-controls=controls.get_value()
                on:click=toggle
                class=FILE_BUTTON
            >
                <Swap swap_key=swap_key class="size-3.5 shrink-0">
                    {status_icon}
                </Swap>
                {path_of(file.path)}
                <span class="text-muted-foreground ms-auto hidden shrink-0 text-[11px] @sm:inline">
                    {status_words}
                </span>
                <ChevronDownIcon class=chevron_class />
            </button>
        }
        .into_any()
    }
}

/// A file's row of edits, and under it the panel of its conflict once it
/// shows.
#[component]
fn FileRows(
    file: MatrixFile,
    agents: &'static [MatrixAgent],
    run: Signal<RunSnapshot>,
    settlements: Signal<Settlements>,
    open_file_id: RwSignal<Option<&'static str>>,
    panel_id: String,
    on_settle: Callback<(&'static str, &'static str)>,
) -> impl IntoView {
    let conflict = conflict_of(file.id);
    let is_shown = Memo::new(move |_| run.with(|current| conflict_shown_of(conflict, current)));
    let settlement = Memo::new(move |_| settlements.with(|all| settlement_of(all, file.id)));
    let is_open = Signal::derive(move || open_file_id.get() == Some(file.id));
    let is_open_conflict = move || {
        let is_unsettled = settlement.with(Option::is_none);
        is_shown.get() && is_unsettled
    };
    let row_class = move || {
        let tone = row_tone_of(is_open_conflict());
        cn(&["transition-colors duration-200", tone])
    };
    let toggle = Callback::new(move |()| {
        open_file_id.update(|current| {
            let is_this = *current == Some(file.id);
            if is_this {
                *current = None;
                return;
            }
            *current = Some(file.id);
        });
    });
    let settle = Callback::new(move |choice: &'static str| {
        on_settle.run((file.id, choice));
        open_file_id.set(None);
    });
    let cells = move || {
        agents
            .iter()
            .map(|agent| {
                let agent = *agent;
                let state = Signal::derive(move || {
                    run.with(|current| edit_state_of(current, agent.id, file.id))
                });
                let is_kept = Signal::derive(move || is_kept_by(settlement.get(), agent.id));
                view! {
                    <td class="p-0">
                        <EditCell state=state agent=agent is_kept=is_kept />
                    </td>
                }
            })
            .collect_view()
    };
    let column_count = agents.len() + 1;
    let fold_id = StoredValue::new(panel_id.clone());
    let panel = move || {
        let shown = conflict.filter(|_| is_shown.get());
        shown.map(|current| {
            view! {
                <tr>
                    <td colspan=column_count class="p-0">
                        <Fold open=is_open id=fold_id.get_value()>
                            <ConflictPanel conflict=current agents=agents on_settle=settle />
                        </Fold>
                    </td>
                </tr>
            }
        })
    };
    view! {
        <tr class=row_class>
            <th scope="row" class="p-0 text-start font-normal">
                <FileCell
                    file=file
                    is_conflict_shown=is_shown.into()
                    settlement=settlement.into()
                    agents=agents
                    is_open=is_open
                    panel_id=panel_id
                    on_toggle=toggle
                />
            </th>
            {cells}
        </tr>
        {panel}
    }
}

/// Which agent edits which file, each conflict between two of them opening
/// into their two approaches to keep one or both.
#[component]
fn ConflictMatrix(
    agents: &'static [MatrixAgent],
    files: &'static [MatrixFile],
    run: Signal<RunSnapshot>,
    settlements: Signal<Settlements>,
    on_settle: Callback<(&'static str, &'static str)>,
) -> impl IntoView {
    let open_file_id = RwSignal::new(None::<&'static str>);
    let base_id = use_id();
    let columns = agents
        .iter()
        .map(|_| view! { <col class="w-11 @md:w-20" /> })
        .collect_view();
    let heads = move || {
        agents
            .iter()
            .map(|agent| {
                let color = series_color_of(agent.series);
                view! {
                    <th scope="col" class="h-8 font-normal">
                        <span class="flex items-center justify-center gap-1.5">
                            <MeshTile seed=agent.name color=color />
                            <span class="hidden truncate @md:inline">{agent.name}</span>
                            <span class="sr-only @md:hidden">{agent.name}</span>
                        </span>
                    </th>
                }
            })
            .collect_view()
    };
    let rows = move || {
        files
            .iter()
            .map(|file| {
                let panel_id = format!("{base_id}-{}", file.id);
                view! {
                    <FileRows
                        file=*file
                        agents=agents
                        run=run
                        settlements=settlements
                        open_file_id=open_file_id
                        panel_id=panel_id
                        on_settle=on_settle
                    />
                }
            })
            .collect_view()
    };
    view! {
        <table class="w-full table-fixed border-separate border-spacing-0">
            <caption class="sr-only">"Files each agent is editing, with conflicts between them"</caption>
            <colgroup>
                <col />
                {columns}
            </colgroup>
            <thead>
                <tr class="text-muted-foreground text-xs">
                    <th scope="col" class="h-8 px-2 text-start font-normal">
                        "File"
                    </th>
                    {heads}
                </tr>
            </thead>
            <tbody>{rows}</tbody>
        </table>
    }
    .into_any()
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
pub fn Review08() -> impl IntoView {
    let settlements = RwSignal::new(Settlements::new());
    let merge_state = RwSignal::new(MorphState::Idle);
    let notice = RwSignal::new(String::new());
    let should_reduce_motion = use_prefers_reduced_motion();
    let rise = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let timeouts = use_timeouts();
    let demo = use_demo_run::<Div>(script(), DemoRunOptions::new(initial_run()));
    let snapshot = demo.snapshot;
    let restart = demo.restart;
    let writing_count = Memo::new(move |_| snapshot.with(writing_count_of));
    let open_count = Memo::new(move |_| {
        let current = settlements.get();
        snapshot.with(|run| open_count_of(run, &current))
    });
    let branch_count = AGENTS.len();
    let can_merge = Memo::new(move |_| {
        let is_quiet = writing_count.get() == 0;
        let has_no_conflict = open_count.get() == 0;
        let is_run_done = snapshot.with(|run| run.status == RunStatus::Done);
        let is_ready = is_quiet && has_no_conflict;
        is_ready && is_run_done
    });
    let is_merged = Signal::derive(move || merge_state.get() == MorphState::Done);
    let activity = Signal::derive(move || activity_words_of(writing_count.get(), open_count.get()));
    let labels = Signal::derive(move || {
        merge_labels_of(writing_count.get(), open_count.get(), branch_count)
    });
    let variant = Signal::derive(move || merge_variant_of(can_merge.get()));
    let is_blocked = Signal::derive(move || !can_merge.get());
    let merged_presence = use_presence(is_merged, rise);
    let settle = Callback::new(move |(file_id, choice): (&'static str, &'static str)| {
        let settlement = Settlement { choice };
        settlements.update(|current| {
            current.retain(|(id, _)| *id != file_id);
            current.push((file_id, settlement));
        });
        notice.set(settle_notice_of(file_id, choice));
    });
    let merge = Callback::new(move |_: ev::MouseEvent| {
        if !can_merge.get_untracked() {
            return;
        }
        merge_state.set(MorphState::Busy);
        let finish = move || {
            merge_state.set(MorphState::Done);
            let branches = count_of(branch_count, "branch", Some("branches"));
            notice.set(format!("Merged {branches} into main"));
        };
        timeouts.schedule(finish, MERGING_MS);
    });
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        settlements.set(Settlements::new());
        merge_state.set(MorphState::Idle);
        notice.set(String::new());
        restart.run(());
    });
    use_kept_height(demo.node_ref);
    view! {
        <div
            node_ref=demo.node_ref
            class="bg-card hairline-ring ring-border @container flex w-full max-w-[44rem] flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 px-1">
                <span class="text-[13px] font-medium">"Flat fee, three branches"</span>
                <span class="text-muted-foreground text-xs">
                    <WordRoll text=activity />
                </span>
            </header>
            <ConflictMatrix
                agents=AGENTS
                files=FILES
                run=snapshot
                settlements=settlements.into()
                on_settle=settle
            />
            <footer class="flex flex-wrap items-center justify-end gap-2 px-1">
                <Show when=move || merged_presence.is_mounted()>
                    <p
                        class="text-muted-foreground me-auto text-xs"
                        style=move || merged_presence.style()
                        node_ref=merged_presence.node()
                    >
                        "main now holds every kept change"
                    </p>
                </Show>
                <ReplayButton is_shown=is_merged on_replay=replay label="Run again" />
                <MorphButton
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=variant
                    state=merge_state
                    labels=labels
                    disabled=is_blocked
                    idle_icon=ViewFn::from(|| view! { <GitMergeIcon /> })
                    on_click=merge
                />
            </footer>
            <LiveRegion message=notice />
        </div>
    }
}
