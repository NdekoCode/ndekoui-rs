use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::data::OptionalCategoryId;

/// What each kind of cookie the visitor may refuse is set to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ConsentDraft {
    pub preferences: bool,
    pub analytics: bool,
    pub marketing: bool,
}

impl ConsentDraft {
    pub fn is_on(self, id: OptionalCategoryId) -> bool {
        match id {
            OptionalCategoryId::Preferences => self.preferences,
            OptionalCategoryId::Analytics => self.analytics,
            OptionalCategoryId::Marketing => self.marketing,
        }
    }

    fn with(self, id: OptionalCategoryId, is_on: bool) -> Self {
        match id {
            OptionalCategoryId::Preferences => Self {
                preferences: is_on,
                ..self
            },
            OptionalCategoryId::Analytics => Self {
                analytics: is_on,
                ..self
            },
            OptionalCategoryId::Marketing => Self {
                marketing: is_on,
                ..self
            },
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct ConsentState {
    /// The saved choice, or none while the visitor has not answered. Necessary cookies are always
    /// on, so the choice keeps the kinds the visitor may refuse.
    pub consent: Option<ConsentDraft>,
    pub draft: ConsentDraft,
    pub is_dialog_open: bool,
    pub spoken: String,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ConsentAction {
    DialogOpened,
    DialogClosed,
    CategorySwitched { id: OptionalCategoryId, is_on: bool },
    AcceptedAll,
    RejectedAll,
    ChoicesSaved,
}

type Step = SessionStep<ConsentState, ConsentAction>;

const NOTHING_OPTIONAL: ConsentDraft = ConsentDraft {
    preferences: false,
    analytics: false,
    marketing: false,
};

const EVERYTHING: ConsentDraft = ConsentDraft {
    preferences: true,
    analytics: true,
    marketing: true,
};

pub fn initial() -> ConsentState {
    ConsentState {
        consent: None,
        draft: NOTHING_OPTIONAL,
        is_dialog_open: false,
        spoken: String::new(),
    }
}

fn allowed_count_of(draft: ConsentDraft) -> usize {
    let kinds = [draft.preferences, draft.analytics, draft.marketing];
    let allowed = kinds.into_iter().filter(|is_on| *is_on);
    allowed.count()
}

fn saved_line_of(draft: ConsentDraft) -> String {
    let count = allowed_count_of(draft);
    if count == 0 {
        return "Saved: only necessary cookies".to_string();
    }
    if count == 1 {
        return "Saved: necessary cookies and 1 more kind".to_string();
    }
    format!("Saved: necessary cookies and {count} more kinds")
}

/// The dialog opens on the choice already saved, or on nothing but the necessary ones.
fn dialog_opened(state: &ConsentState) -> ConsentState {
    ConsentState {
        is_dialog_open: true,
        draft: state.consent.unwrap_or(NOTHING_OPTIONAL),
        spoken: "Cookie preferences opened".to_string(),
        ..state.clone()
    }
}

fn decided(draft: ConsentDraft, spoken: String) -> ConsentState {
    ConsentState {
        consent: Some(draft),
        draft,
        is_dialog_open: false,
        spoken,
    }
}

pub fn reducer(state: &ConsentState, action: &ConsentAction) -> ConsentState {
    match *action {
        ConsentAction::DialogOpened => dialog_opened(state),
        ConsentAction::DialogClosed => ConsentState {
            is_dialog_open: false,
            spoken: String::new(),
            ..state.clone()
        },
        ConsentAction::CategorySwitched { id, is_on } => ConsentState {
            draft: state.draft.with(id, is_on),
            ..state.clone()
        },
        ConsentAction::AcceptedAll => decided(EVERYTHING, "Saved: all cookies".to_string()),
        ConsentAction::RejectedAll => decided(
            NOTHING_OPTIONAL,
            "Saved: only necessary cookies".to_string(),
        ),
        ConsentAction::ChoicesSaved => decided(state.draft, saved_line_of(state.draft)),
    }
}

fn demo(after: f64, control: &'static str, action: ConsentAction) -> Step {
    SessionStep::new(after, action)
        .by(StepBy::Demo)
        .press(control)
}

fn switched_on(id: OptionalCategoryId) -> ConsentAction {
    ConsentAction::CategorySwitched { id, is_on: true }
}

/// A visitor opens Customize, allows two kinds and saves, then comes back from Cookie settings and
/// refuses everything with one press: rejecting takes no more than accepting.
pub fn script() -> Vec<Step> {
    vec![
        demo(1600.0, "customize", ConsentAction::DialogOpened),
        demo(
            1300.0,
            "switch-analytics",
            switched_on(OptionalCategoryId::Analytics),
        ),
        demo(
            900.0,
            "switch-preferences",
            switched_on(OptionalCategoryId::Preferences),
        ),
        demo(1300.0, "save", ConsentAction::ChoicesSaved),
        demo(2600.0, "settings", ConsentAction::DialogOpened),
        demo(1700.0, "reject-in-dialog", ConsentAction::RejectedAll),
    ]
}

/// Under reduced motion the banner waits with its three answers, as a visitor first sees it.
pub fn resting() -> ConsentState {
    initial()
}

pub const LOOP_AFTER_MS: f64 = 3000.0;
