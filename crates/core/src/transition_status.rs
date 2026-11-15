//! The transition status of Base UI 1.9.0, without a DOM: whether an element
//! that a condition shows is in the page, and whether it carries
//! `data-starting-style` or `data-ending-style`, as Base UI's
//! `useTransitionStatus` gives them to a checkbox indicator, a field error, a
//! collapsible panel or a popup.
//!
//! An element shown when its part is created draws at rest, unless the part
//! asks for its entry. Shown later, it enters with `data-starting-style` for
//! the frame it first draws, so its CSS transition plays from that look once
//! the attribute goes. Hidden, it takes `data-ending-style`, at once or a
//! frame late, and stays in the page until the part takes it out, which Base
//! UI's parts do once `useOpenChangeComplete` tells them its animations have
//! finished.

const PRESENT: &str = "";

/// The step of an element's entry or exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionStatus {
    /// It has just appeared and draws its starting look.
    Starting,
    /// It is shown and at rest, for a part that asks for this step.
    Idle,
    /// It is leaving and draws its ending look.
    Ending,
}

/// How a part walks its element's entry and exit: the options of Base UI's
/// `useTransitionStatus`, all off by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TransitionOptions {
    /// Base UI's `enableIdleState`: a shown element at rest has the `Idle`
    /// status in place of none, and one shown again while it leaves enters
    /// over, as a collapsible panel needs.
    pub enable_idle_state: bool,
    /// Base UI's `deferEndingState`: a hidden element takes its ending look a
    /// frame late, so the part can measure it first.
    pub defer_ending_state: bool,
    /// Base UI's `animateInitialOpen`: an element shown when its part is
    /// created enters with its starting look, as a popup can.
    pub animate_initial_open: bool,
}

/// Where an element stands in its entry or exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransitionState {
    options: TransitionOptions,
    mounted: bool,
    status: Option<TransitionStatus>,
}

impl TransitionState {
    /// The state of an element shown or not when its part is created, with
    /// the default options: shown from the start, it draws at rest.
    pub fn new(is_open: bool) -> Self {
        let options = TransitionOptions::default();
        Self::with_options(is_open, options)
    }

    /// The state of an element shown or not when its part is created, walked
    /// with `options`.
    pub fn with_options(is_open: bool, options: TransitionOptions) -> Self {
        let starts_idle = is_open && options.enable_idle_state;
        let status = idle_when(starts_idle);
        let mounted = is_open && !options.animate_initial_open;
        let created = Self {
            options,
            mounted,
            status,
        };
        created.toggled(is_open)
    }

    /// Whether the element is in the page: while it is shown, and while it
    /// leaves.
    pub fn is_mounted(self) -> bool {
        self.mounted
    }

    /// The step of its entry or exit, if one is under way, or `Idle` at rest
    /// for a part that asks for that step.
    pub fn status(self) -> Option<TransitionStatus> {
        self.status
    }

    /// The value of `data-starting-style`: present while it enters.
    pub fn starting_style(self) -> Option<&'static str> {
        let is_starting = self.status == Some(TransitionStatus::Starting);
        presence(is_starting)
    }

    /// The value of `data-ending-style`: present while it leaves.
    pub fn ending_style(self) -> Option<&'static str> {
        let is_ending = self.status == Some(TransitionStatus::Ending);
        presence(is_ending)
    }

    /// The state once the element is shown or hidden, as Base UI renders it:
    /// shown while out of the page, it comes in with its starting look;
    /// hidden while in the page, it takes its ending look, unless the part
    /// defers it; out of the page, it drops its ending look. With the idle
    /// step, a shown element that is not at rest starts its entry over.
    pub fn toggled(self, is_open: bool) -> Self {
        let appears = is_open && !self.mounted;
        if appears {
            return Self {
                mounted: true,
                status: Some(TransitionStatus::Starting),
                ..self
            };
        }
        let is_ending = self.status == Some(TransitionStatus::Ending);
        let is_leaving = !is_open && self.mounted && !is_ending;
        let defers_ending = self.options.defer_ending_state;
        let ends_at_once = is_leaving && !defers_ending;
        if ends_at_once {
            return self.with_status(Some(TransitionStatus::Ending));
        }
        let has_left = !is_open && !self.mounted && is_ending;
        if has_left {
            return self.with_status(None);
        }
        let restarts = self.restarts_entry(is_open);
        if restarts {
            return self.with_status(Some(TransitionStatus::Starting));
        }
        self
    }

    /// The state once the part puts the element in the page or takes it out,
    /// as Base UI's `setMounted` does, rendered with `is_open`: taken out
    /// while still shown, it comes back in with its starting look.
    pub fn mounted_set(self, is_open: bool, mounted: bool) -> Self {
        let changed = Self { mounted, ..self };
        changed.toggled(is_open)
    }

    /// Whether the part waits for the next frame, which moves the step on.
    pub fn waits_for_frame(self, is_open: bool) -> bool {
        let drawn = self.frame_drawn(is_open);
        drawn != self
    }

    /// The state once a frame has been drawn: a shown element takes its rest
    /// look, so its transition plays, and a hidden one whose ending look the
    /// part defers takes it.
    pub fn frame_drawn(self, is_open: bool) -> Self {
        if is_open {
            let rest = self.rest_status();
            return self.with_status(rest);
        }
        let is_ending = self.status == Some(TransitionStatus::Ending);
        let defers_ending = self.options.defer_ending_state;
        let ends_late = defers_ending && self.mounted && !is_ending;
        if ends_late {
            return self.with_status(Some(TransitionStatus::Ending));
        }
        self
    }

    /// Whether a hidden element waits for its animations before it leaves the
    /// page.
    pub fn waits_for_animations(self, is_open: bool) -> bool {
        !is_open && self.mounted
    }

    /// The state once a hidden element's animations have finished: it leaves
    /// the page, as Base UI's parts take it out then.
    pub fn animations_finished(self, is_open: bool) -> Self {
        let waits = self.waits_for_animations(is_open);
        if !waits {
            return self;
        }
        self.mounted_set(is_open, false)
    }

    fn with_status(self, status: Option<TransitionStatus>) -> Self {
        Self { status, ..self }
    }

    /// The status of a shown element at rest: `Idle` with the idle step,
    /// else none.
    fn rest_status(self) -> Option<TransitionStatus> {
        idle_when(self.options.enable_idle_state)
    }

    /// Whether a shown element in the page starts its entry over: with the
    /// idle step, one that is not at rest, such as one shown again while it
    /// leaves, takes its starting look back.
    fn restarts_entry(self, is_open: bool) -> bool {
        let is_shown = is_open && self.mounted;
        let uses_idle_step = self.options.enable_idle_state;
        let is_idle = self.status == Some(TransitionStatus::Idle);
        is_shown && uses_idle_step && !is_idle
    }
}

fn idle_when(is_idle: bool) -> Option<TransitionStatus> {
    if is_idle {
        return Some(TransitionStatus::Idle);
    }
    None
}

fn presence(is_present: bool) -> Option<&'static str> {
    if is_present {
        return Some(PRESENT);
    }
    None
}
