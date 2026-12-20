use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::data::{GROUP_COUNT, LICENSES, License, LicenseId, next_keys_of};

/// Keys made per license since the page loaded.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Made {
    pub desktop: u32,
    pub server: u32,
}

impl Made {
    /// The keys made so far for one license.
    pub fn of(self, id: LicenseId) -> u32 {
        match id {
            LicenseId::Desktop => self.desktop,
            LicenseId::Server => self.server,
        }
    }

    fn after(self, id: LicenseId) -> Self {
        match id {
            LicenseId::Desktop => Self {
                desktop: self.desktop + 1,
                ..self
            },
            LicenseId::Server => Self {
                server: self.server + 1,
                ..self
            },
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct LicenseState {
    pub licenses: [License; 2],
    pub revealed_ids: Vec<LicenseId>,
    pub copied_id: Option<LicenseId>,
    /// The license whose Regenerate waits for a confirm, in place under its key.
    pub confirming_id: Option<LicenseId>,
    pub regenerating_id: Option<LicenseId>,
    /// Licenses whose key was made since the page loaded: their line says the old key stopped.
    pub fresh_ids: Vec<LicenseId>,
    /// Keys made per license since the page loaded. A sign-in counted for an older key is
    /// ignored.
    pub made: Made,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum LicenseAction {
    RevealToggled {
        id: LicenseId,
    },
    Copied {
        id: LicenseId,
    },
    CopyFaded,
    CopyFailed,
    RegenerateToggled {
        id: LicenseId,
    },
    RegenerateCancelled,
    RegenerateConfirmed {
        id: LicenseId,
    },
    Regenerated {
        id: LicenseId,
    },
    Activated {
        id: LicenseId,
        used: u32,
        round: u32,
    },
}

type Step = SessionStep<LicenseState, LicenseAction>;

/// How long a new key takes to be issued.
pub const REGENERATE_MS: u64 = 900;

/// How long Copy shows its check.
pub const COPIED_MS: u64 = 1600;

/// The waits between the machines that come back with a new key: a third, two thirds, then all.
pub const RETURN_GAPS_MS: [u64; 3] = [1500, 1300, 1200];

pub const LOOP_AFTER_MS: f64 = 3200.0;

pub fn initial() -> LicenseState {
    LicenseState {
        licenses: LICENSES,
        revealed_ids: Vec::new(),
        copied_id: None,
        confirming_id: None,
        regenerating_id: None,
        fresh_ids: Vec::new(),
        made: Made::default(),
        spoken: String::new(),
    }
}

pub fn license_of(state: &LicenseState, id: LicenseId) -> Option<License> {
    let found = state.licenses.iter().find(|license| license.id == id);
    found.copied()
}

pub fn key_text_of(groups: &[&str]) -> String {
    groups.join("-")
}

pub fn returns_of(used: u32) -> [u32; 3] {
    let first = used.div_ceil(3);
    let doubled = used * 2;
    let second = doubled.div_ceil(3);
    [first, second, used]
}

fn with_license(
    state: &LicenseState,
    id: LicenseId,
    change: impl Fn(&mut License),
) -> LicenseState {
    let mut next = state.clone();
    for license in next.licenses.iter_mut() {
        if license.id == id {
            change(license);
        }
    }
    next
}

fn without(ids: &[LicenseId], id: LicenseId) -> Vec<LicenseId> {
    ids.iter().copied().filter(|other| *other != id).collect()
}

/// The ids with `id` moved, or added, to the end.
fn with_last(ids: &[LicenseId], id: LicenseId) -> Vec<LicenseId> {
    let mut next = without(ids, id);
    next.push(id);
    next
}

fn reveal_toggled(state: &LicenseState, id: LicenseId) -> LicenseState {
    let Some(license) = license_of(state, id) else {
        return state.clone();
    };
    let is_revealed = state.revealed_ids.contains(&id);
    if is_revealed {
        return LicenseState {
            revealed_ids: without(&state.revealed_ids, id),
            spoken: format!("Key for {} hidden", license.product),
            ..state.clone()
        };
    }
    LicenseState {
        revealed_ids: with_last(&state.revealed_ids, id),
        spoken: format!("Key for {} shown", license.product),
        ..state.clone()
    }
}

fn regenerate_toggled(state: &LicenseState, id: LicenseId) -> LicenseState {
    let is_busy = state.regenerating_id.is_some();
    if is_busy {
        return state.clone();
    }
    if state.confirming_id == Some(id) {
        return LicenseState {
            confirming_id: None,
            spoken: String::new(),
            ..state.clone()
        };
    }
    LicenseState {
        confirming_id: Some(id),
        spoken: "The old key stops working once a new one is made. Confirm below".to_string(),
        ..state.clone()
    }
}

fn regenerate_confirmed(state: &LicenseState, id: LicenseId) -> LicenseState {
    if state.confirming_id != Some(id) {
        return state.clone();
    }
    LicenseState {
        confirming_id: None,
        regenerating_id: Some(id),
        spoken: "Making a new key".to_string(),
        ..state.clone()
    }
}

fn next_groups_of(id: LicenseId, made: u32) -> [&'static str; GROUP_COUNT] {
    let keys = next_keys_of(id);
    let made = made as usize;
    let index = made % keys.len();
    keys[index]
}

/// Every machine signs in again with the new key, so the places in use start from none.
fn regenerated(state: &LicenseState, id: LicenseId) -> LicenseState {
    let Some(license) = license_of(state, id) else {
        return state.clone();
    };
    let is_making = state.regenerating_id == Some(id);
    if !is_making {
        return state.clone();
    }
    let groups = next_groups_of(id, state.made.of(id));
    let next = with_license(state, id, |license| {
        license.groups = groups;
        license.used = 0;
    });
    LicenseState {
        regenerating_id: None,
        revealed_ids: with_last(&state.revealed_ids, id),
        fresh_ids: with_last(&state.fresh_ids, id),
        made: state.made.after(id),
        spoken: format!(
            "New key for {}. The old one no longer works",
            license.product
        ),
        ..next
    }
}

fn activated(state: &LicenseState, id: LicenseId, used: u32, round: u32) -> LicenseState {
    let Some(license) = license_of(state, id) else {
        return state.clone();
    };
    let is_current_key = state.made.of(id) == round;
    if !is_current_key {
        return state.clone();
    }
    let capped = used.min(license.limit);
    with_license(state, id, |license| license.used = capped)
}

pub fn reducer(state: &LicenseState, action: &LicenseAction) -> LicenseState {
    match action {
        LicenseAction::RevealToggled { id } => reveal_toggled(state, *id),
        LicenseAction::Copied { id } => LicenseState {
            copied_id: Some(*id),
            spoken: "Key copied".to_string(),
            ..state.clone()
        },
        LicenseAction::CopyFaded => LicenseState {
            copied_id: None,
            ..state.clone()
        },
        LicenseAction::CopyFailed => LicenseState {
            spoken: "Copy did not work. Show the key and copy it by hand".to_string(),
            ..state.clone()
        },
        LicenseAction::RegenerateToggled { id } => regenerate_toggled(state, *id),
        LicenseAction::RegenerateCancelled => LicenseState {
            confirming_id: None,
            spoken: "The key stays as it is".to_string(),
            ..state.clone()
        },
        LicenseAction::RegenerateConfirmed { id } => regenerate_confirmed(state, *id),
        LicenseAction::Regenerated { id } => regenerated(state, *id),
        LicenseAction::Activated { id, used, round } => activated(state, *id, *used, *round),
    }
}

/// The key is hidden again while the last machines are still coming back.
const HIDE_AFTER_MS: u64 = 600;

fn desktop_returned(index: usize) -> LicenseAction {
    let start = initial();
    let found = license_of(&start, LicenseId::Desktop);
    let desktop_used = found.map_or(0, |license| license.used);
    let returns = returns_of(desktop_used);
    LicenseAction::Activated {
        id: LicenseId::Desktop,
        used: returns[index],
        round: 1,
    }
}

/// The key is shown and copied, then Regenerate asks first. That is where the page rests under
/// reduced motion: the key in full and the warning that the old one stops.
fn before_confirm() -> Vec<Step> {
    let desktop = LicenseId::Desktop;
    vec![
        SessionStep::new(1200.0, LicenseAction::RevealToggled { id: desktop })
            .by(StepBy::Demo)
            .press("reveal-desktop"),
        SessionStep::new(1300.0, LicenseAction::Copied { id: desktop })
            .by(StepBy::Demo)
            .press("copy-desktop"),
        SessionStep::new(COPIED_MS as f64, LicenseAction::CopyFaded),
        SessionStep::new(700.0, LicenseAction::RegenerateToggled { id: desktop })
            .by(StepBy::Demo)
            .press("regenerate-desktop"),
    ]
}

pub fn script() -> Vec<Step> {
    let desktop = LicenseId::Desktop;
    let [first_gap, second_gap, last_gap] = RETURN_GAPS_MS;
    let after_hide = last_gap - HIDE_AFTER_MS;
    [
        before_confirm(),
        vec![
            SessionStep::new(1900.0, LicenseAction::RegenerateConfirmed { id: desktop })
                .by(StepBy::Demo)
                .press("confirm-desktop"),
            SessionStep::new(
                REGENERATE_MS as f64,
                LicenseAction::Regenerated { id: desktop },
            ),
            SessionStep::new(first_gap as f64, desktop_returned(0)),
            SessionStep::new(second_gap as f64, desktop_returned(1)),
            SessionStep::new(
                HIDE_AFTER_MS as f64,
                LicenseAction::RevealToggled { id: desktop },
            )
            .by(StepBy::Demo)
            .press("reveal-desktop"),
            SessionStep::new(after_hide as f64, desktop_returned(2)),
        ],
    ]
    .concat()
}

fn end_of(steps: &[Step]) -> LicenseState {
    let mut state = initial();
    for step in steps {
        state = reducer(&state, &step.action);
    }
    state
}

pub fn resting() -> LicenseState {
    let steps = before_confirm();
    let end = end_of(&steps);
    LicenseState {
        spoken: String::new(),
        ..end
    }
}
