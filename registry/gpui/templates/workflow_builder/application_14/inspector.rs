use gpui::{ClickEvent, KeyDownEvent};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::MousePointerClickIcon;
use ndekoui_gpui::prelude::*;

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

fn panel_look() -> Look {
    Look::new()
        .relative()
        .mx_neg_1()
        .flex()
        .min_h_0()
        .flex_col()
        .overflow_y_scroll()
        .px_1()
        .pb_1()
}

fn heading_look() -> Look {
    Look::new()
        .truncate()
        .rounded(theme().radius_sm)
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::MEDIUM)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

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

fn has_run_mark(run: &Run, step: &Step) -> bool {
    let Some(step_run) = run.steps.get(step.id()) else {
        return false;
    };
    step_run.status != StepStatus::Skipped
}

struct SetupPanel {
    key: Key,
    step: Step,
    on_act: EventHandler<BuilderAction>,
    on_mint_id: Callback<(), String>,
}

component!(SetupPanel);

impl SetupPanel {
    #[track_caller]
    pub fn new(step: Step, on_mint_id: impl Fn(()) -> String + 'static) -> Self {
        Self {
            key: Key::here(),
            step,
            on_act: Callback::new(|_| {}),
            on_mint_id: Callback::new(on_mint_id),
        }
    }

    pub fn on_act(mut self, on_act: impl Fn(BuilderAction) + 'static) -> Self {
        self.on_act = Callback::new(on_act);
        self
    }
}

impl RenderOnce for SetupPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            step,
            on_act,
            on_mint_id,
            ..
        } = self;

        let id = step.id().to_string();
        match step {
            Step::Agent(agent) => {
                let change = move |patch: AgentPatch| {
                    let id = id.clone();
                    on_act.call(BuilderAction::AgentChanged { id, patch });
                };
                AgentFields::new(agent).on_change(change).into_any_element()
            }
            Step::Branch(branch) => {
                let add_id = id.clone();
                let rename_id = id.clone();
                let add = {
                    let on_act = on_act.clone();
                    move |_: ()| {
                        let output_id = on_mint_id.call(());
                        let id = add_id.clone();
                        on_act.call(BuilderAction::OutputAdded { id, output_id });
                    }
                };
                let rename = {
                    let on_act = on_act.clone();
                    move |(output_id, label): (String, String)| {
                        let id = rename_id.clone();
                        on_act.call(BuilderAction::OutputRenamed {
                            id,
                            output_id,
                            label,
                        });
                    }
                };
                let remove = move |output_id: String| {
                    let id = id.clone();
                    on_act.call(BuilderAction::OutputRemoved { id, output_id });
                };
                BranchFields::new(branch)
                    .on_add(add)
                    .on_rename(rename)
                    .on_remove(remove)
                    .into_any_element()
            }
            Step::Approval(approval) => {
                let change = move |patch: ApprovalPatch| {
                    let id = id.clone();
                    on_act.call(BuilderAction::ApprovalChanged { id, patch });
                };
                ApprovalFields::new(approval)
                    .on_change(change)
                    .into_any_element()
            }
            Step::Wait(wait) => {
                let change = move |duration: WaitDuration| {
                    let id = id.clone();
                    on_act.call(BuilderAction::WaitChanged { id, duration });
                };
                WaitFields::new(wait).on_change(change).into_any_element()
            }
            Step::Loop(rounds) => {
                let change = move |rounds: LoopRounds| {
                    let id = id.clone();
                    on_act.call(BuilderAction::LoopChanged { id, rounds });
                };
                LoopFields::new(rounds).on_change(change).into_any_element()
            }
            Step::Trigger(_) | Step::Tool(_) | Step::Output(_) => {
                let pick_id = id.clone();
                let pick = {
                    let on_act = on_act.clone();
                    move |action_id: String| {
                        let id = pick_id.clone();
                        on_act.call(BuilderAction::ActionPicked { id, action_id });
                    }
                };
                let change_field = move |(field_id, value): (String, String)| {
                    let id = id.clone();
                    on_act.call(BuilderAction::FieldChanged {
                        id,
                        field_id,
                        value,
                    });
                };
                ProductFields::new(step)
                    .on_pick_action(pick)
                    .on_change_field(change_field)
                    .into_any_element()
            }
        }
    }
}

pub struct Inspector {
    key: Key,
    workflow: Workflow,
    saved_workflow: Workflow,
    selected_id: Option<String>,
    tab: InspectorTab,
    run: Run,
    is_active: bool,
    on_act: EventHandler<BuilderAction>,
    on_mint_id: Callback<(), String>,
    on_leave: EventHandler<()>,
    look: Option<Look>,
}

component!(Inspector);

#[allow(dead_code)]
impl Inspector {
    #[track_caller]
    pub fn new(
        workflow: Workflow,
        saved_workflow: Workflow,
        tab: InspectorTab,
        run: Run,
        on_mint_id: impl Fn(()) -> String + 'static,
    ) -> Self {
        Self {
            key: Key::here(),
            workflow,
            saved_workflow,
            selected_id: None,
            tab,
            run,
            is_active: false,
            on_act: Callback::new(|_| {}),
            on_mint_id: Callback::new(on_mint_id),
            on_leave: Callback::new(|_| {}),
            look: None,
        }
    }

    pub fn selected_id(mut self, selected_id: Option<String>) -> Self {
        self.selected_id = selected_id;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_act(mut self, on_act: impl Fn(BuilderAction) + 'static) -> Self {
        self.on_act = Callback::new(on_act);
        self
    }

    pub fn on_leave(mut self, on_leave: impl Fn(()) + 'static) -> Self {
        self.on_leave = Callback::new(on_leave);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for Inspector {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            workflow,
            saved_workflow,
            selected_id,
            tab,
            run,
            is_active,
            on_act,
            on_mint_id,
            on_leave,
            look,
            ..
        } = self;

        let heading_id = use_id(window, cx);
        let leave_on_escape = move |event: KeyDownEvent| {
            if is_escape_inside(&event) {
                on_leave.call(());
            }
        };
        let caller = look.unwrap_or_default();
        let Some(step) = step_of(&workflow, selected_id.as_deref()) else {
            let empty_look = cn([Look::new().flex().min_h_0().flex_col(), caller]);
            return html::tag()
                .look(empty_look)
                .on_key_down(leave_on_escape)
                .child(
                    div()
                        .look(
                            Look::new()
                                .m_auto()
                                .flex()
                                .max_w_56()
                                .flex_col()
                                .items_center()
                                .gap_3()
                                .py_6()
                                .text_center(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .keycap_3d()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .size_9()
                                        .items_center()
                                        .justify_center()
                                        .rounded(theme().radius_lg),
                                )
                                .child(
                                    MousePointerClickIcon::new().look(Look::new().size_4()),
                                ),
                        )
                        .child(
                            html::tag()
                                .look(
                                    Look::new()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .id(heading_id)
                                .tabindex(-1)
                                .data("inspector-heading", true)
                                .child("No step selected"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0))
                                        .line_height(relative(1.625)),
                                )
                                .child(
                                    "Pick a step on the canvas to set it up, see what it can read and what it did in the last run",
                                ),
                        ),
                )
                .into_any_element();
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
        let change_tab = {
            let on_act = on_act.clone();
            move |next: String| {
                let Some(found) = tab_of(&next) else {
                    return;
                };
                on_act.call(BuilderAction::TabPicked { tab: found });
            }
        };
        let reset = {
            let on_act = on_act.clone();
            move |_: ClickEvent| {
                let id = reset_id.clone();
                on_act.call(BuilderAction::StepReset { id });
            }
        };
        let step_look = cn([Look::new().flex().min_h_0().flex_col().gap_3(), caller]);
        let setups = std::iter::once(step.clone());
        html::tag()
            .look(step_look)
            .on_key_down(leave_on_escape)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_9()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2p5(),
                    )
                    .child(StepTile::new(step.clone()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(11.0)),
                                    )
                                    .child(kind_word),
                            )
                            .child(
                                html::tag()
                                    .look(heading_look())
                                    .id(heading_id)
                                    .tabindex(-1)
                                    .data("inspector-heading", true)
                                    .child(name),
                            ),
                    )
                    .when(can_reset, |parent| {
                        parent.child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .flex_shrink_0()
                                        .px_1()
                                        .transition(Moves::OPACITY, 200, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .r#type("button")
                                .variant(ButtonVariant::Link)
                                .size(ButtonSize::Sm)
                                .aria_label(reset_label)
                                .on_click(reset)
                                .child("Reset"),
                        )
                    }),
            )
            .child(
                Tabs::new()
                    .look(Look::new().min_h_0().flex_1().gap_3())
                    .value(tab_value)
                    .on_value_change(change_tab)
                    .child(
                        TabsList::new()
                            .look(Look::new().w_full().flex_shrink_0())
                            .variant(TabsListVariant::Segmented)
                            .aria_label("About this step")
                            .child(
                                TabsTab::new()
                                    .look(Look::new().flex_1())
                                    .value("setup")
                                    .child("Setup"),
                            )
                            .child(
                                TabsTab::new()
                                    .look(Look::new().flex_1())
                                    .value("variables")
                                    .child("Variables"),
                            )
                            .child(
                                TabsTab::new()
                                    .look(Look::new().flex_1())
                                    .value("run")
                                    .child("Last run")
                                    .when(shows_run_mark, |parent| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .bg(theme().primary)
                                                        .size_1p5()
                                                        .rounded_full(),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().sr_only())
                                                        .child(", has a result"),
                                                ),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        TabsPanel::new()
                            .look(panel_look())
                            .value("setup")
                            .children(setups.map(|setup| {
                                SetupPanel::new(setup.clone(), {
                                    let on_mint_id = on_mint_id.clone();
                                    move |event| on_mint_id.call(event)
                                })
                                .key(setup.id().to_string())
                                .on_act({
                                    let on_act = on_act.clone();
                                    move |event| on_act.call(event)
                                })
                            })),
                    )
                    .child(
                        TabsPanel::new()
                            .look(panel_look())
                            .value("variables")
                            .child(VariablesPanel::new(workflow.clone(), step.clone())),
                    )
                    .child(
                        TabsPanel::new()
                            .look(panel_look())
                            .value("run")
                            .child(LastRunPanel::new(step.clone(), run).is_active(is_active)),
                    ),
            )
            .into_any_element()
    }
}
