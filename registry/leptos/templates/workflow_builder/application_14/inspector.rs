use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::MousePointerClickIcon;
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use super::flow::step_of;
use super::inspector_fields::{AgentFields, ApprovalFields, LoopFields, ProductFields, WaitFields};
use super::inspector_outputs::BranchFields;
use super::inspector_run::LastRunPanel;
use super::inspector_variables::VariablesPanel;
use super::keys::is_escape_inside;
use super::model::{
    AgentStep, ApprovalStep, BranchStep, LoopRounds, LoopStep, Step, WaitDuration, WaitStep,
    Workflow, kind_word_of,
};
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

fn class_of(base: &str, caller: Option<String>) -> String {
    let caller = caller.unwrap_or_default();
    cn(&[base, &caller])
}

fn owned_step_of(workflow: &Workflow, id: &str) -> Option<Step> {
    let step = step_of(workflow, Some(id))?;
    Some(step.clone())
}

fn found_id_of(workflow: &Workflow, id: Option<&str>) -> Option<String> {
    let step = step_of(workflow, id)?;
    Some(step.id().to_string())
}

/// The dot beside Last run tells the step has something to show there.
fn has_run_mark(run: &Run, step: &Step) -> bool {
    let Some(step_run) = run.steps.get(step.id()) else {
        return false;
    };
    step_run.status != StepStatus::Skipped
}

fn agent_in(step: &Step) -> Option<&AgentStep> {
    let Step::Agent(found) = step else {
        return None;
    };
    Some(found)
}

fn branch_in(step: &Step) -> Option<&BranchStep> {
    let Step::Branch(found) = step else {
        return None;
    };
    Some(found)
}

fn approval_in(step: &Step) -> Option<&ApprovalStep> {
    let Step::Approval(found) = step else {
        return None;
    };
    Some(found)
}

fn wait_in(step: &Step) -> Option<&WaitStep> {
    let Step::Wait(found) = step else {
        return None;
    };
    Some(found)
}

fn loop_in(step: &Step) -> Option<&LoopStep> {
    let Step::Loop(found) = step else {
        return None;
    };
    Some(found)
}

fn owned_part_of<T: Clone>(step: &Step, part_of: fn(&Step) -> Option<&T>) -> Option<T> {
    let part = part_of(step)?;
    Some(part.clone())
}

/// The setup of the step as the flow holds it now, or as the panel opened on it for the instant
/// the step is gone and the panel not yet.
fn live_of<T>(step: Memo<Step>, kept: T, part_of: fn(&Step) -> Option<&T>) -> Signal<T>
where
    T: Clone + Send + Sync + 'static,
{
    let kept = StoredValue::new(kept);
    Signal::derive(move || {
        let found = step.with(|step| owned_part_of(step, part_of));
        found.unwrap_or_else(|| kept.get_value())
    })
}

fn agent_setup_of(
    step: Memo<Step>,
    first: AgentStep,
    id: StoredValue<String>,
    on_act: Callback<BuilderAction>,
) -> AnyView {
    let live = live_of(step, first, agent_in);
    let change = Callback::new(move |patch: AgentPatch| {
        let id = id.get_value();
        on_act.run(BuilderAction::AgentChanged { id, patch });
    });
    view! { <AgentFields step=live on_change=change /> }.into_any()
}

fn branch_setup_of(
    step: Memo<Step>,
    first: BranchStep,
    id: StoredValue<String>,
    on_act: Callback<BuilderAction>,
    on_mint_id: Callback<(), String>,
) -> AnyView {
    let live = live_of(step, first, branch_in);
    let add = Callback::new(move |_: ()| {
        let output_id = on_mint_id.run(());
        let id = id.get_value();
        on_act.run(BuilderAction::OutputAdded { id, output_id });
    });
    let rename = Callback::new(move |(output_id, label): (String, String)| {
        let id = id.get_value();
        on_act.run(BuilderAction::OutputRenamed {
            id,
            output_id,
            label,
        });
    });
    let remove = Callback::new(move |output_id: String| {
        let id = id.get_value();
        on_act.run(BuilderAction::OutputRemoved { id, output_id });
    });
    view! { <BranchFields step=live on_add=add on_rename=rename on_remove=remove /> }.into_any()
}

fn approval_setup_of(
    step: Memo<Step>,
    first: ApprovalStep,
    id: StoredValue<String>,
    on_act: Callback<BuilderAction>,
) -> AnyView {
    let live = live_of(step, first, approval_in);
    let change = Callback::new(move |patch: ApprovalPatch| {
        let id = id.get_value();
        on_act.run(BuilderAction::ApprovalChanged { id, patch });
    });
    view! { <ApprovalFields step=live on_change=change /> }.into_any()
}

fn wait_setup_of(
    step: Memo<Step>,
    first: WaitStep,
    id: StoredValue<String>,
    on_act: Callback<BuilderAction>,
) -> AnyView {
    let live = live_of(step, first, wait_in);
    let change = Callback::new(move |duration: WaitDuration| {
        let id = id.get_value();
        on_act.run(BuilderAction::WaitChanged { id, duration });
    });
    view! { <WaitFields step=live on_change=change /> }.into_any()
}

fn loop_setup_of(
    step: Memo<Step>,
    first: LoopStep,
    id: StoredValue<String>,
    on_act: Callback<BuilderAction>,
) -> AnyView {
    let live = live_of(step, first, loop_in);
    let change = Callback::new(move |rounds: LoopRounds| {
        let id = id.get_value();
        on_act.run(BuilderAction::LoopChanged { id, rounds });
    });
    view! { <LoopFields step=live on_change=change /> }.into_any()
}

fn product_setup_of(
    step: Memo<Step>,
    id: StoredValue<String>,
    on_act: Callback<BuilderAction>,
) -> AnyView {
    let pick = Callback::new(move |action_id: String| {
        let id = id.get_value();
        on_act.run(BuilderAction::ActionPicked { id, action_id });
    });
    let change_field = Callback::new(move |(field_id, value): (String, String)| {
        let id = id.get_value();
        on_act.run(BuilderAction::FieldChanged {
            id,
            field_id,
            value,
        });
    });
    view! { <ProductFields step=step on_pick_action=pick on_change_field=change_field /> }
        .into_any()
}

/// Each kind of step has its own setup. Every change applies at once, and the flow reads as
/// unsaved until it is saved. The kind of a step never changes, so the setup is picked once.
fn setup_panel_of(
    step: Memo<Step>,
    on_act: Callback<BuilderAction>,
    on_mint_id: Callback<(), String>,
) -> AnyView {
    let first = step.get_untracked();
    let id = StoredValue::new(first.id().to_string());
    match first {
        Step::Agent(agent) => agent_setup_of(step, agent, id, on_act),
        Step::Branch(branch) => branch_setup_of(step, branch, id, on_act, on_mint_id),
        Step::Approval(approval) => approval_setup_of(step, approval, id, on_act),
        Step::Wait(wait) => wait_setup_of(step, wait, id, on_act),
        Step::Loop(rounds) => loop_setup_of(step, rounds, id, on_act),
        Step::Trigger(_) | Step::Tool(_) | Step::Output(_) => product_setup_of(step, id, on_act),
    }
}

fn empty_view_of(
    heading_id: String,
    class: Signal<String>,
    on_key_down: Callback<ev::KeyboardEvent>,
) -> AnyView {
    let leave_on_escape = move |event: ev::KeyboardEvent| on_key_down.run(event);
    let labelled_by = heading_id.clone();
    view! {
        <section
            aria-labelledby=labelled_by
            on:keydown=leave_on_escape
            class=move || class.get()
        >
            <div class="m-auto flex max-w-56 flex-col items-center gap-3 py-6 text-center">
                <span
                    aria-hidden="true"
                    class="keycap-3d text-muted-foreground inline-flex size-9 items-center justify-center rounded-lg"
                >
                    <MousePointerClickIcon class="size-4" />
                </span>
                <h2
                    id=heading_id
                    tabindex="-1"
                    data-inspector-heading="true"
                    class="text-sm font-medium outline-none"
                >
                    "No step selected"
                </h2>
                <p class="text-muted-foreground text-[13px] leading-relaxed">
                    "Pick a step on the canvas to set it up, see what it can read and what it did in the last run"
                </p>
            </div>
        </section>
    }
    .into_any()
}

/// The inspector of one step, from the moment it is picked until another one is: `first` is the
/// step as it was picked, kept for the instant it is gone and the inspector not yet.
#[component]
fn StepInspector(
    first: Step,
    workflow: Signal<Workflow>,
    saved_workflow: Signal<Workflow>,
    tab: Signal<InspectorTab>,
    run: Signal<Run>,
    is_active: Signal<bool>,
    on_act: Callback<BuilderAction>,
    on_mint_id: Callback<(), String>,
    heading_id: String,
    class: Signal<String>,
    on_key_down: Callback<ev::KeyboardEvent>,
) -> impl IntoView {
    let id = StoredValue::new(first.id().to_string());
    let kept = StoredValue::new(first);
    let step = Memo::new(move |_| {
        let found = id.with_value(|id| workflow.with(|workflow| owned_step_of(workflow, id)));
        found.unwrap_or_else(|| kept.get_value())
    });
    let saved_step = Memo::new(move |_| {
        id.with_value(|id| saved_workflow.with(|saved| owned_step_of(saved, id)))
    });
    let can_reset = Signal::derive(move || {
        let current = step.get();
        saved_step.with(|saved| differs_from_saved(&current, saved.as_ref()))
    });
    let shows_run_mark = Signal::derive(move || {
        let current = step.get();
        run.with(|run| has_run_mark(run, &current))
    });
    let kind_word = move || step.with(|step| kind_word_of(step.kind()));
    let name = move || step.with(|step| step.name().to_string());
    let reset_label =
        move || step.with(|step| format!("Reset {} to its saved values", step.name()));
    let reset = move |_: ev::MouseEvent| {
        let id = id.get_value();
        on_act.run(BuilderAction::StepReset { id });
    };
    let tab_value = Signal::derive(move || tab_key_of(tab.get()).to_string());
    let change_tab = move |next: String| {
        let Some(found) = tab_of(&next) else {
            return;
        };
        on_act.run(BuilderAction::TabPicked { tab: found });
    };
    let setup = move || setup_panel_of(step, on_act, on_mint_id);
    let leave_on_escape = move |event: ev::KeyboardEvent| on_key_down.run(event);
    let labelled_by = heading_id.clone();
    view! {
        <section
            aria-labelledby=labelled_by
            on:keydown=leave_on_escape
            class=move || class.get()
        >
            <header class="flex min-h-9 shrink-0 items-center gap-2.5">
                <StepTile step=step />
                <div class="flex min-w-0 flex-1 flex-col leading-tight">
                    <span class="text-muted-foreground text-[11px]">{kind_word}</span>
                    <h2 id=heading_id tabindex="-1" data-inspector-heading="true" class=HEADING>
                        {name}
                    </h2>
                </div>
                <Show when=move || can_reset.get()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Link
                        size=ButtonSize::Sm
                        on_click=reset
                        class="shrink-0 px-1 transition-opacity duration-200 starting:opacity-0"
                        attr:aria-label=reset_label
                    >
                        "Reset"
                    </Button>
                </Show>
            </header>
            <Tabs value=tab_value on_value_change=change_tab class="min-h-0 flex-1 gap-3">
                <TabsList
                    variant=TabsListVariant::Segmented
                    class="w-full shrink-0"
                    attr:aria-label="About this step"
                >
                    <TabsTab value="setup" class="flex-1">
                        "Setup"
                    </TabsTab>
                    <TabsTab value="variables" class="flex-1">
                        "Variables"
                    </TabsTab>
                    <TabsTab value="run" class="flex-1">
                        "Last run"
                        <Show when=move || shows_run_mark.get()>
                            <span class="bg-primary size-1.5 rounded-full">
                                <span class="sr-only">", has a result"</span>
                            </span>
                        </Show>
                    </TabsTab>
                </TabsList>
                <TabsPanel value="setup" class=PANEL>
                    {setup}
                </TabsPanel>
                <TabsPanel value="variables" class=PANEL>
                    <VariablesPanel workflow=workflow step=step />
                </TabsPanel>
                <TabsPanel value="run" class=PANEL>
                    <LastRunPanel step=step run=run is_active=is_active />
                </TabsPanel>
            </Tabs>
        </section>
    }
}

/// The setup of the selected step, what it can read, and what it did in the last run. Escape
/// gives the focus back to the step on the canvas; with no step selected it says how to pick one.
#[component]
pub fn Inspector(
    #[prop(into)] workflow: Signal<Workflow>,
    #[prop(into)] saved_workflow: Signal<Workflow>,
    #[prop(into)] selected_id: Signal<Option<String>>,
    #[prop(into)] tab: Signal<InspectorTab>,
    #[prop(into)] run: Signal<Run>,
    /// False off screen: a text that streams holds its place.
    #[prop(into)]
    is_active: Signal<bool>,
    #[prop(into)] on_act: Callback<BuilderAction>,
    #[prop(into)] on_mint_id: Callback<(), String>,
    /// Escape gives the focus back to the step on the canvas.
    #[prop(into)]
    on_leave: Callback<()>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let heading_id = use_id();
    // The inspector draws again when another step is picked, never while the same one is edited.
    let shown_id = Memo::new(move |_| {
        let id = selected_id.get();
        workflow.with(|workflow| found_id_of(workflow, id.as_deref()))
    });
    let empty_class = Signal::derive(move || class_of("flex min-h-0 flex-col", class.get()));
    let step_class = Signal::derive(move || class_of("flex min-h-0 flex-col gap-3", class.get()));
    let leave_on_escape = Callback::new(move |event: ev::KeyboardEvent| {
        if is_escape_inside(&event) {
            on_leave.run(());
        }
    });
    move || {
        let heading_id = heading_id.clone();
        let Some(id) = shown_id.get() else {
            return empty_view_of(heading_id, empty_class, leave_on_escape);
        };
        let first = workflow.with_untracked(|workflow| owned_step_of(workflow, &id));
        let Some(first) = first else {
            return empty_view_of(heading_id, empty_class, leave_on_escape);
        };
        view! {
            <StepInspector
                first=first
                workflow=workflow
                saved_workflow=saved_workflow
                tab=tab
                run=run
                is_active=is_active
                on_act=on_act
                on_mint_id=on_mint_id
                heading_id=heading_id
                class=step_class
                on_key_down=leave_on_escape
            />
        }
        .into_any()
    }
}
