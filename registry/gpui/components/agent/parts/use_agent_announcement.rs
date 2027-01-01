use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::RunAgent;

fn changed_agent_of<'a>(previous: &[RunAgent], next: &'a [RunAgent]) -> Option<&'a RunAgent> {
    next.iter().find(|agent| {
        let before = previous.iter().find(|candidate| candidate.id == agent.id);
        let Some(before) = before else {
            return true;
        };
        before.status != agent.status
    })
}

#[track_caller]
pub fn use_agent_announcement(
    window: &mut Window,
    cx: &mut App,
    agents: &[RunAgent],
    describe: fn(&RunAgent) -> String,
) -> String {
    let seen = use_hook(window, cx, || CopyValue::new(agents.to_vec()));
    let message = use_hook(window, cx, || CopyValue::new(String::new()));
    let is_new = seen.read().as_slice() != agents;
    if is_new {
        let changed = changed_agent_of(&seen.read(), agents).map(describe);
        seen.set(agents.to_vec());
        if let Some(changed) = changed {
            message.set(changed);
        }
    }
    message.cloned()
}
