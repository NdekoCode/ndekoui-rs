const PRESENT: &str = "";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionStatus {
    Starting,
    Idle,
    Ending,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TransitionOptions {
    pub enable_idle_state: bool,
    pub defer_ending_state: bool,
    pub animate_initial_open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransitionState {
    options: TransitionOptions,
    mounted: bool,
    status: Option<TransitionStatus>,
}

impl TransitionState {
    pub fn new(is_open: bool) -> Self {
        let options = TransitionOptions::default();
        Self::with_options(is_open, options)
    }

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

    pub fn is_mounted(self) -> bool {
        self.mounted
    }

    pub fn status(self) -> Option<TransitionStatus> {
        self.status
    }

    pub fn starting_style(self) -> Option<&'static str> {
        let is_starting = self.status == Some(TransitionStatus::Starting);
        presence(is_starting)
    }

    pub fn ending_style(self) -> Option<&'static str> {
        let is_ending = self.status == Some(TransitionStatus::Ending);
        presence(is_ending)
    }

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

    pub fn mounted_set(self, is_open: bool, mounted: bool) -> Self {
        let changed = Self { mounted, ..self };
        changed.toggled(is_open)
    }

    pub fn waits_for_frame(self, is_open: bool) -> bool {
        let drawn = self.frame_drawn(is_open);
        drawn != self
    }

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

    pub fn waits_for_animations(self, is_open: bool) -> bool {
        !is_open && self.mounted
    }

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

    fn rest_status(self) -> Option<TransitionStatus> {
        idle_when(self.options.enable_idle_state)
    }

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
