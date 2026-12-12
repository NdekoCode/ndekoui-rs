use leptos::prelude::*;

use crate::components::lib::agent_run::RunAgent;

/// The first agent that is new, or whose state moved, since `previous`.
fn changed_agent_of<'a>(previous: &[RunAgent], next: &'a [RunAgent]) -> Option<&'a RunAgent> {
    next.iter().find(|agent| {
        let before = previous.iter().find(|candidate| candidate.id == agent.id);
        let Some(before) = before else {
            return true;
        };
        before.status != agent.status
    })
}

/// The sentence a live region says when an agent's state moves: the last
/// agent that moved, described by `describe`. It keeps the last sentence
/// while no state moves.
pub fn use_agent_announcement(
    agents: Signal<Vec<RunAgent>>,
    describe: fn(&RunAgent) -> String,
) -> Signal<String> {
    let first = agents.get_untracked();
    let seen = StoredValue::new(first);
    let message = Memo::new(move |previous: Option<&String>| {
        let kept = previous.cloned().unwrap_or_default();
        let next = agents.get();
        let changed = seen.with_value(|before| changed_agent_of(before, &next).map(describe));
        seen.set_value(next);
        changed.unwrap_or(kept)
    });
    message.into()
}
