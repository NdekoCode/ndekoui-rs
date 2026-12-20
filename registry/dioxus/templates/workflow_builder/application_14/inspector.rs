use dioxus::prelude::*;
use ndekoui_dioxus::icons::MousePointerClickIcon;
use ndekoui_dioxus::{cn, use_id};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use super::flow::step_of;
use super::inspector_fields::{AgentFields, ApprovalFields, LoopFields, ProductFields, WaitFields};
use super::inspector_outputs::BranchFields;
use super::inspector_run::LastRunPanel;
use super::inspector_variables::VariablesPanel;
use super::keys::is_escape_inside;
use super::model::{LoopRounds, Step, WaitDuration, Workflow, kind_word_of};
use super::node_tile::StepTile;
use super::run::{Run, StepStatus};
use super::session::{BuilderAction, InspectorTab};
use super::session_setup::{AgentPatch, ApprovalPatch, differs_from_saved};

const TABS: [InspectorTab; 3] = [
    InspectorTab::Setup,
    InspectorTab::Variables,
    InspectorTab::Run,
];

/// The panel is positioned: a word kept for screen readers inside it would widen the page
/// otherwise.
const PANEL: &str = "relative -mx-1 flex min-h-0 flex-col overflow-y-auto px-1 pb-1";

const HEADING: &str = "focus-visible:ring-ring/25 truncate rounded-sm text-sm font-medium outline-none focus-visible:ring-[3px]";

fn tab_key_of(tab: InspectorTab) -> &'static str {
    match tab {
        InspectorTab::Setup => "setup",
        InspectorTab::Variables => "variables",
        InspectorTab::Run => "run",
    }
}

fn tab_of(value: &str) -> Option<InspectorTab> {
    TABS.into_iter()
        .find(|candidate| tab_key_of(*candidate) == value)
}

/// The dot beside Last run tells the step has something to show there.
fn has_run_mark(run: &Run, step: &Step) -> bool {
    let Some(step_run) = run.steps.get(step.id()) else {
        return false;
    };
    step_run.status != StepStatus::Skipped
}

/// Each kind of step has its own setup. Every change applies at once, and the flow reads as
/// unsaved until it is saved.
#[component]
fn SetupPanel(
    step: Step,
    on_act: EventHandler<BuilderAction>,
    on_mint_id: Callback<(), String>,
) -> Element {
    let id = step.id().to_string();
    match step {
        Step::Agent(agent) => {
            let change = move |patch: AgentPatch| {
                let id = id.clone();
                on_act.call(BuilderAction::AgentChanged { id, patch });
            };
            rsx! {
                AgentFields { step: agent, on_change: change }
            }
        }
        Step::Branch(branch) => {
            let add_id = id.clone();
            let rename_id = id.clone();
            let add = move |_: ()| {
                let output_id = on_mint_id.call(());
                let id = add_id.clone();
                on_act.call(BuilderAction::OutputAdded { id, output_id });
            };
            let rename = move |(output_id, label): (String, String)| {
                let id = rename_id.clone();
                on_act.call(BuilderAction::OutputRenamed {
                    id,
                    output_id,
                    label,
                });
            };
            let remove = move |output_id: String| {
                let id = id.clone();
                on_act.call(BuilderAction::OutputRemoved { id, output_id });
            };
            rsx! {
                BranchFields {
                    step: branch,
                    on_add: add,
                    on_rename: rename,
                    on_remove: remove,
                }
            }
        }
        Step::Approval(approval) => {
            let change = move |patch: ApprovalPatch| {
                let id = id.clone();
                on_act.call(BuilderAction::ApprovalChanged { id, patch });
            };
            rsx! {
                ApprovalFields { step: approval, on_change: change }
            }
        }
        Step::Wait(wait) => {
            let change = move |duration: WaitDuration| {
                let id = id.clone();
                on_act.call(BuilderAction::WaitChanged { id, duration });
            };
            rsx! {
                WaitFields { step: wait, on_change: change }
            }
        }
        Step::Loop(rounds) => {
            let change = move |rounds: LoopRounds| {
                let id = id.clone();
                on_act.call(BuilderAction::LoopChanged { id, rounds });
            };
            rsx! {
                LoopFields { step: rounds, on_change: change }
            }
        }
        Step::Trigger(_) | Step::Tool(_) | Step::Output(_) => {
            let pick_id = id.clone();
            let pick = move |action_id: String| {
                let id = pick_id.clone();
                on_act.call(BuilderAction::ActionPicked { id, action_id });
            };
            let change_field = move |(field_id, value): (String, String)| {
                let id = id.clone();
                on_act.call(BuilderAction::FieldChanged {
                    id,
                    field_id,
                    value,
                });
            };
            rsx! {
                ProductFields {
                    step,
                    on_pick_action: pick,
                    on_change_field: change_field,
                }
            }
        }
    }
}

/// The setup of the selected step, what it can read, and what it did in the last run. Escape
/// gives the focus back to the step on the canvas; with no step selected it says how to pick one.
#[component]
pub fn Inspector(
    workflow: Workflow,
    saved_workflow: Workflow,
    #[props(!optional)] selected_id: Option<String>,
    tab: InspectorTab,
    run: Run,
    /// False off screen: a text that streams holds its place.
    is_active: bool,
    on_act: EventHandler<BuilderAction>,
    on_mint_id: Callback<(), String>,
    /// Escape gives the focus back to the step on the canvas.
    on_leave: EventHandler<()>,
    #[props(into)] class: Option<String>,
) -> Element {
    let heading_id = use_id();
    let leave_on_escape = move |event: KeyboardEvent| {
        if is_escape_inside(&event) {
            on_leave.call(());
        }
    };
    let caller = class.unwrap_or_default();
    let Some(step) = step_of(&workflow, selected_id.as_deref()) else {
        let empty_class = cn(&["flex min-h-0 flex-col", &caller]);
        return rsx! {
            section {
                aria_labelledby: heading_id.clone(),
                onkeydown: leave_on_escape,
                class: empty_class,
                div { class: "m-auto flex max-w-56 flex-col items-center gap-3 py-6 text-center",
                    span {
                        aria_hidden: "true",
                        class: "keycap-3d text-muted-foreground inline-flex size-9 items-center justify-center rounded-lg",
                        MousePointerClickIcon { class: "size-4" }
                    }
                    h2 {
                        id: heading_id,
                        tabindex: "-1",
                        "data-inspector-heading": "true",
                        class: "text-sm font-medium outline-none",
                        "No step selected"
                    }
                    p { class: "text-muted-foreground text-[13px] leading-relaxed",
                        "Pick a step on the canvas to set it up, see what it can read and what it did in the last run"
                    }
                }
            }
        };
    };
    let step = step.clone();
    let saved_step = step_of(&saved_workflow, Some(step.id()));
    let can_reset = differs_from_saved(&step, saved_step);
    let shows_run_mark = has_run_mark(&run, &step);
    let kind_word = kind_word_of(step.kind());
    let name = step.name().to_string();
    let reset_label = format!("Reset {name} to its saved values");
    let reset_id = step.id().to_string();
    let tab_value = tab_key_of(tab);
    let change_tab = move |next: String| {
        let Some(found) = tab_of(&next) else {
            return;
        };
        on_act.call(BuilderAction::TabPicked { tab: found });
    };
    let reset = move |_: MouseEvent| {
        let id = reset_id.clone();
        on_act.call(BuilderAction::StepReset { id });
    };
    let step_class = cn(&["flex min-h-0 flex-col gap-3", &caller]);
    // A keyed list of one setup: another step mounts a new setup, as React does with `key`.
    let setups = std::iter::once(step.clone());
    rsx! {
        section {
            aria_labelledby: heading_id.clone(),
            onkeydown: leave_on_escape,
            class: step_class,
            header { class: "flex min-h-9 shrink-0 items-center gap-2.5",
                StepTile { step: step.clone() }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    span { class: "text-muted-foreground text-[11px]", "{kind_word}" }
                    h2 {
                        id: heading_id,
                        tabindex: "-1",
                        "data-inspector-heading": "true",
                        class: HEADING,
                        "{name}"
                    }
                }
                if can_reset {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Link,
                        size: ButtonSize::Sm,
                        aria_label: reset_label,
                        onclick: reset,
                        class: "shrink-0 px-1 transition-opacity duration-200 starting:opacity-0",
                        "Reset"
                    }
                }
            }
            Tabs {
                value: tab_value,
                on_value_change: change_tab,
                class: "min-h-0 flex-1 gap-3",
                TabsList {
                    variant: TabsListVariant::Segmented,
                    aria_label: "About this step",
                    class: "w-full shrink-0",
                    TabsTab { value: "setup", class: "flex-1", "Setup" }
                    TabsTab { value: "variables", class: "flex-1", "Variables" }
                    TabsTab { value: "run", class: "flex-1",
                        "Last run"
                        if shows_run_mark {
                            span { class: "bg-primary size-1.5 rounded-full",
                                span { class: "sr-only", ", has a result" }
                            }
                        }
                    }
                }
                TabsPanel { value: "setup", class: PANEL,
                    for setup in setups {
                        SetupPanel {
                            key: "{setup.id()}",
                            step: setup.clone(),
                            on_act,
                            on_mint_id,
                        }
                    }
                }
                TabsPanel { value: "variables", class: PANEL,
                    VariablesPanel { workflow: workflow.clone(), step: step.clone() }
                }
                TabsPanel { value: "run", class: PANEL,
                    LastRunPanel { step: step.clone(), run: run.clone(), is_active }
                }
            }
        }
    }
}
