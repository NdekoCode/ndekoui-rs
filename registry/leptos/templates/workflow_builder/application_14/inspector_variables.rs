use leptos::prelude::*;

use crate::components::ui::copy_button::CopyButton;

use super::flow::{Placed, upstream_of};
use super::model::{AgentSetup, Step, Workflow, tool_setup_of};
use super::node_tile::{StepTile, TileSize};
use super::tools::{action_of, tool_of};

/// A step that runs before the inspected one and leaves something to read.
#[derive(Clone, PartialEq)]
struct Giver {
    step: Step,
    origin: Option<String>,
    tokens: Vec<String>,
}

fn token_of(path: &str) -> String {
    format!("{{{{{path}}}}}")
}

fn part_token_of(name: &str, part: &str) -> String {
    let path = format!("{name}.{part}");
    token_of(&path)
}

/// An agent that writes plain text gives its answer whole, a structured one gives each part.
fn agent_tokens_of(agent: &AgentSetup) -> Vec<String> {
    let name = &agent.output_name;
    if agent.output_parts.is_empty() {
        return vec![token_of(name)];
    }
    let tokens = agent
        .output_parts
        .iter()
        .map(|part| part_token_of(name, part));
    tokens.collect()
}

/// What a step leaves for the ones after it: the result of its action, the answer of its agent,
/// the decision of a person.
fn tokens_of(step: &Step) -> Vec<String> {
    if let Some(setup) = tool_setup_of(step) {
        let tool = tool_of(setup.tool_id);
        let action = action_of(tool, &setup.action_id);
        let namespace = &action.namespace;
        let tokens = action
            .outputs
            .iter()
            .map(|part| part_token_of(namespace, part));
        return tokens.collect();
    }
    match step {
        Step::Agent(agent_step) => agent_tokens_of(&agent_step.agent),
        Step::Approval(_) => vec![token_of("approval.decision")],
        Step::Branch(_) => vec![token_of("branch.taken")],
        Step::Loop(_) => vec![token_of("loop.round")],
        _ => Vec::new(),
    }
}

/// A step of a branch only ran when its branch was taken: what it gives may be empty.
fn origin_of(placed: &Placed) -> Option<String> {
    let label = placed.branch_label.as_ref()?;
    Some(format!("Only when {label} ran"))
}

fn giver_of(placed: &Placed) -> Option<Giver> {
    let tokens = tokens_of(&placed.step);
    if tokens.is_empty() {
        return None;
    }
    let origin = origin_of(placed);
    let step = placed.step.clone();
    Some(Giver {
        step,
        origin,
        tokens,
    })
}

fn givers_of(workflow: &Workflow, step: &Step) -> Vec<Giver> {
    let upstream = upstream_of(workflow, step.id());
    let givers = upstream.iter().filter_map(giver_of);
    givers.collect()
}

fn token_row_of(token: String) -> impl IntoView {
    let shown = token.clone();
    let label = format!("Copy {token}");
    view! {
        <li class="flex items-center gap-1">
            <code class="bg-foreground/[0.05] min-w-0 flex-1 truncate rounded-md px-2 py-1 font-mono text-xs leading-4">
                {shown}
            </code>
            <CopyButton text=token label=label />
        </li>
    }
}

fn origin_line_of(origin: String) -> impl IntoView {
    view! { <p class="text-muted-foreground text-xs">{origin}</p> }
}

fn token_group_of(giver: Giver) -> impl IntoView {
    let name = giver.step.name().to_string();
    let list_label = format!("What {name} gives");
    let origin_line = giver.origin.map(origin_line_of);
    let tokens = giver.tokens;
    let rows = move || {
        let rows = tokens.clone().into_iter().map(token_row_of);
        rows.collect_view()
    };
    view! {
        <li class="flex flex-col gap-1.5">
            <div class="flex items-center gap-2">
                <StepTile step=giver.step size=TileSize::Md />
                <span class="min-w-0 truncate text-[13px] font-medium">{name}</span>
            </div>
            {origin_line}
            <ul aria-label=list_label class="flex flex-col gap-1">
                {rows}
            </ul>
        </li>
    }
}

/// The variables the inspected step can read: what each step that runs before it gives, ready
/// to copy as `{{name.part}}`.
#[component]
pub fn VariablesPanel(
    #[prop(into)] workflow: Signal<Workflow>,
    #[prop(into)] step: Signal<Step>,
) -> impl IntoView {
    let givers = Memo::new(move |_| {
        let current = step.get();
        workflow.with(|workflow| givers_of(workflow, &current))
    });
    move || {
        let found = givers.get();
        if found.is_empty() {
            return view! {
                <p class="text-muted-foreground text-[13px] leading-relaxed">
                    "Nothing runs before this step, so it has nothing to read yet"
                </p>
            }
            .into_any();
        }
        let groups = found.into_iter().map(token_group_of);
        let groups = groups.collect_view();
        view! {
            <ul aria-label="Variables this step can read" class="flex flex-col gap-4">
                {groups}
            </ul>
        }
        .into_any()
    }
}
