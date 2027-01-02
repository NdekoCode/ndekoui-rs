use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::copy_button::CopyButton;

use super::flow::{Placed, upstream_of};
use super::model::{AgentSetup, Step, Workflow, tool_setup_of};
use super::node_tile::{StepTile, TileSize};
use super::tools::{action_of, tool_of};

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

struct TokenGroup {
    key: Key,
    giver: Giver,
}

component!(TokenGroup);

impl TokenGroup {
    #[track_caller]
    pub fn new(giver: Giver) -> Self {
        Self {
            key: Key::here(),
            giver,
        }
    }
}

impl RenderOnce for TokenGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { giver, .. } = self;

        let name = giver.step.name().to_string();
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(StepTile::new(giver.step.clone()).size(TileSize::Md))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(name.clone()),
                    ),
            )
            .when_some(giver.origin.clone(), |parent, origin| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(origin),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .role(Role::List)
                    .aria_label(format!("What {name} gives"))
                    .children(giver.tokens.clone().into_iter().map(|token| {
                        div()
                            .id(token.clone())
                            .look(Look::new().flex().items_center().gap_1())
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().font_family(MONO),
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.05))
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .rounded(theme().radius_md)
                                            .px_2()
                                            .py_1()
                                            .font_family(MONO)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    ]))
                                    .child(token.clone()),
                            )
                            .child(
                                CopyButton::new()
                                    .text(token.clone())
                                    .label(format!("Copy {token}")),
                            )
                    })),
            )
    }
}

pub struct VariablesPanel {
    key: Key,
    workflow: Workflow,
    step: Step,
}

component!(VariablesPanel);

#[allow(dead_code)]
impl VariablesPanel {
    #[track_caller]
    pub fn new(workflow: Workflow, step: Step) -> Self {
        Self {
            key: Key::here(),
            workflow,
            step,
        }
    }
}

impl RenderOnce for VariablesPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { workflow, step, .. } = self;

        let givers = givers_of(&workflow, &step);
        if givers.is_empty() {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_size(px(13.0))
                        .line_height(relative(1.625)),
                )
                .child("Nothing runs before this step, so it has nothing to read yet")
                .into_any_element();
        }
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .role(Role::List)
            .aria_label("Variables this step can read")
            .children(
                givers
                    .into_iter()
                    .map(|giver| TokenGroup::new(giver.clone()).key(giver.step.id().to_string())),
            )
            .into_any_element()
    }
}
