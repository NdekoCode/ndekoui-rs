//! The transition status of Base UI 1.9.0, without a DOM: whether an element
//! that a condition shows is in the page, and whether it carries
//! `data-starting-style` or `data-ending-style`, as Base UI's
//! `useTransitionStatus` and `useOpenChangeComplete` give them to a checkbox
//! indicator, a field error or a popup.
//!
//! An element shown when its part is created draws at rest. Shown later, it
//! enters with `data-starting-style` for the frame it first draws, so its CSS
//! transition plays from that look once the attribute goes. Hidden, it takes
//! `data-ending-style` and stays in the page until its animations finish.

const PRESENT: &str = "";

/// The step of an element's entry or exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionStatus {
    /// It has just appeared and draws its starting look.
    Starting,
    /// It is leaving and draws its ending look.
    Ending,
}

/// Where an element stands in its entry or exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransitionState {
    mounted: bool,
    status: Option<TransitionStatus>,
}

impl TransitionState {
    /// The state of an element shown or not when its part is created: shown
    /// from the start, it draws at rest.
    pub fn new(is_open: bool) -> Self {
        Self {
            mounted: is_open,
            status: None,
        }
    }

    /// Whether the element is in the page: while it is shown, and while it
    /// leaves.
    pub fn is_mounted(self) -> bool {
        self.mounted
    }

    /// The step of its entry or exit, if one is under way.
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

    /// The state once the element is shown or hidden.
    pub fn toggled(self, is_open: bool) -> Self {
        let appears = is_open && !self.mounted;
        if appears {
            return Self {
                mounted: true,
                status: Some(TransitionStatus::Starting),
            };
        }
        let is_ending = self.status == Some(TransitionStatus::Ending);
        let starts_leaving = !is_open && self.mounted && !is_ending;
        if starts_leaving {
            return Self {
                mounted: true,
                status: Some(TransitionStatus::Ending),
            };
        }
        self
    }

    /// Whether the part waits for the next frame: an element shown with a
    /// starting or an ending look drops it once a frame has been drawn.
    pub fn waits_for_frame(self, is_open: bool) -> bool {
        is_open && self.status.is_some()
    }

    /// The state once a frame has been drawn: a shown element takes its rest
    /// look, so its transition plays.
    pub fn frame_drawn(self, is_open: bool) -> Self {
        if !self.waits_for_frame(is_open) {
            return self;
        }
        Self {
            mounted: self.mounted,
            status: None,
        }
    }

    /// Whether the part waits for the element's animations: a hidden element
    /// leaves the page once they have finished.
    pub fn waits_for_animations(self, is_open: bool) -> bool {
        !is_open && self.mounted
    }

    /// The state once the element's animations have finished: a hidden
    /// element leaves the page.
    pub fn animations_finished(self, is_open: bool) -> Self {
        if !self.waits_for_animations(is_open) {
            return self;
        }
        Self {
            mounted: false,
            status: None,
        }
    }
}

fn presence(is_present: bool) -> Option<&'static str> {
    if is_present {
        return Some(PRESENT);
    }
    None
}
