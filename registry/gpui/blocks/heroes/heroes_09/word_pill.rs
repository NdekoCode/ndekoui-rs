use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::series_color_of;

use super::data::{AGENTS, Agent, AgentId, Change};

fn agent_of(id: AgentId) -> &'static Agent {
    let found = AGENTS.iter().find(|agent| agent.id == id);
    found.unwrap_or(&AGENTS[0])
}

fn chip_style_of(id: AgentId) -> Look {
    let agent = agent_of(id);
    let style = Look::new().var("chip", series_color_of(agent.series));
    style
}

fn wipe_look_of(has_changed: bool) -> Option<Look> {
    if has_changed {
        return Some(Look::new().starting(|look| look.scale_x(0.0)));
    }
    None
}

fn layer_look() -> Look {
    Look::new()
        .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
        .absolute()
        .inset_0()
        .z(-10)
        .rounded_inherit()
}

fn wipe_layer_look() -> Look {
    Look::new()
        .origin(0.0, 0.5)
        .transition(Moves::MOVE, 500, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

pub struct WordPill {
    key: Key,
    change: Change,
}

component!(WordPill);

#[allow(dead_code)]
impl WordPill {
    #[track_caller]
    pub fn new(change: Change) -> Self {
        Self {
            key: Key::here(),
            change,
        }
    }
}

impl RenderOnce for WordPill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { change, .. } = self;

        let agent = agent_of(change.to);
        let has_changed = change.id > 0;
        let style = chip_style_of(change.from);
        let style_2 = chip_style_of(change.to);
        let look = cn([
            layer_look(),
            wipe_layer_look(),
            wipe_look_of(has_changed).unwrap_or_default(),
        ]);
        div()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .w_fit()
                    .overflow_hidden()
                    .rounded(theme().radius_2xl)
                    .px_3()
                    .py_0p5()
                    .at_container(px(672.0), |look| look.px_4()),
            )
            .child(
                div()
                    .id(format!("from-{}", change.id))
                    .look(cn([style, layer_look()]))
                    .data("aria-hidden", true),
            )
            .child(
                div()
                    .id(format!("to-{}", change.id))
                    .look(cn([style_2, look]))
                    .data("aria-hidden", true),
            )
            .child(WordRoll::new().text(agent.role))
    }
}
