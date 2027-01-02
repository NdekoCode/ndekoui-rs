use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::data::{AGENTS, AgentId, HERO};

fn lit_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn agent_item_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .h_9()
        .rounded_full()
        .pl_1()
        .pr_3()
}

fn is_agent_id(value: AgentId) -> bool {
    AGENTS.iter().any(|agent| agent.id == value)
}

fn agent_id_text(agent_id: AgentId) -> &'static str {
    match agent_id {
        AgentId::Planner => "planner",
        AgentId::Researcher => "researcher",
        AgentId::Writer => "writer",
        AgentId::Reviewer => "reviewer",
        AgentId::Coder => "coder",
    }
}

fn agent_id_from_text(text: &str) -> Option<AgentId> {
    match text {
        "planner" => Some(AgentId::Planner),
        "researcher" => Some(AgentId::Researcher),
        "writer" => Some(AgentId::Writer),
        "reviewer" => Some(AgentId::Reviewer),
        "coder" => Some(AgentId::Coder),
        _ => None,
    }
}

pub struct AgentRow {
    key: Key,
    lit: AgentId,
    pressed: Option<AgentId>,
    on_pick: EventHandler<AgentId>,
}

component!(AgentRow);

#[allow(dead_code)]
impl AgentRow {
    #[track_caller]
    pub fn new(lit: AgentId) -> Self {
        Self {
            key: Key::here(),
            lit,
            pressed: None,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: AgentId) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(AgentId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for AgentRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lit,
            pressed,
            on_pick,
            ..
        } = self;

        let lit_values = vec![agent_id_text(lit).to_string()];
        let change = move |values: Vec<String>| {
            let next = values.first().cloned().unwrap_or_default();
            let next = agent_id_from_text(&next).filter(|next| is_agent_id(*next));
            if let Some(next) = next {
                on_pick.call(next);
            }
        };
        ToggleGroup::new()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .flex_wrap()
                    .justify_center()
                    .gap_1p5(),
            )
            .aria_label(HERO.agents_label)
            .value(lit_values)
            .on_value_change(change)
            .travel(true)
            .indicator_look(lit_card_look())
            .children(AGENTS.iter().map(|agent| {
                ToggleGroupItem::new()
                    .key(agent_id_text(agent.id))
                    .look(cn([
                        agent_item_look(),
                        pressed_quiet_of(pressed == Some(agent.id)),
                    ]))
                    .value(agent_id_text(agent.id))
                    .child(
                        MeshTile::new()
                            .seed(agent.role)
                            .color(series_color_of(agent.series))
                            .size(MeshTileSize::Lg),
                    )
                    .child(agent.role)
            }))
    }
}
