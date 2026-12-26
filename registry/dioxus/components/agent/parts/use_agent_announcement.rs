use dioxus::prelude::*;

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

pub fn use_agent_announcement(agents: &[RunAgent], describe: fn(&RunAgent) -> String) -> String {
    let mut seen = use_hook(|| CopyValue::new(agents.to_vec()));
    let mut message = use_hook(|| CopyValue::new(String::new()));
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
