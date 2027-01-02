#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    App,
    Email,
    Phone,
}

pub const CHANNELS: [Channel; 3] = [Channel::App, Channel::Email, Channel::Phone];

impl Channel {
    pub fn label(self) -> &'static str {
        match self {
            Self::App => "In the app",
            Self::Email => "Email",
            Self::Phone => "Phone",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Self::App => "App",
            Self::Email => "Email",
            Self::Phone => "Phone",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::App => 0,
            Self::Email => 1,
            Self::Phone => 2,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Event {
    pub group: &'static str,
    pub label: &'static str,
    pub hint: &'static str,
    pub is_required: bool,
}

const fn event(group: &'static str, label: &'static str, hint: &'static str) -> Event {
    Event {
        group,
        label,
        hint,
        is_required: false,
    }
}

pub const GROUPS: [&str; 3] = ["For you", "Your projects", "Account"];

pub static EVENTS: [Event; 8] = [
    event("For you", "Someone mentions you", "In a comment or a page"),
    event("For you", "A task is given to you", "Or taken back"),
    event(
        "For you",
        "A reply to your comment",
        "In any project you follow",
    ),
    event(
        "Your projects",
        "A project changes status",
        "Started, paused or finished",
    ),
    event(
        "Your projects",
        "A due date is near",
        "The day before, at 9 in the morning",
    ),
    event(
        "Your projects",
        "A new file arrives",
        "One message for each hour",
    ),
    event("Account", "Monthly summary", "On the first Monday"),
    Event {
        group: "Account",
        label: "A new device signs in",
        hint: "Email stays on to keep your account safe",
        is_required: true,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    None,
    Some,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Everything,
    Essentials,
    Quiet,
}

pub const PRESETS: [Preset; 3] = [Preset::Everything, Preset::Essentials, Preset::Quiet];

type Grid = [[bool; 3]; 8];

const FULL: Grid = [[true; 3]; 8];

const ESSENTIAL: Grid = [
    [true, true, true],
    [true, true, true],
    [true, true, false],
    [true, false, false],
    [true, true, false],
    [true, false, false],
    [false, false, false],
    [true, true, false],
];

const SILENT: Grid = [
    [true, false, false],
    [true, false, false],
    [true, false, false],
    [false, false, false],
    [true, false, false],
    [false, false, false],
    [false, false, false],
    [false, true, false],
];

impl Preset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Everything => "Everything",
            Self::Essentials => "Essentials",
            Self::Quiet => "Only in the app",
        }
    }

    pub fn named(label: &str) -> Option<Self> {
        let mut presets = PRESETS.into_iter();
        presets.find(|preset| preset.label() == label)
    }

    fn grid(self) -> Grid {
        match self {
            Self::Everything => FULL,
            Self::Essentials => ESSENTIAL,
            Self::Quiet => SILENT,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    grid: Grid,
    saved: Grid,
    pub is_paused: bool,
    pub spoken: String,
}

fn is_locked(row: usize, channel: Channel) -> bool {
    let is_required = EVENTS[row].is_required;
    is_required && channel == Channel::Email
}

fn reach_of(states: &[bool]) -> Reach {
    let is_full = states.iter().all(|is_on| *is_on);
    let is_empty = !states.iter().any(|is_on| *is_on);
    if is_full {
        return Reach::All;
    }
    if is_empty {
        return Reach::None;
    }
    Reach::Some
}

impl Matrix {
    pub fn new() -> Self {
        let mut grid = ESSENTIAL;
        grid[3][1] = true;
        Self {
            grid,
            saved: grid,
            is_paused: false,
            spoken: String::new(),
        }
    }

    pub fn is_on(&self, row: usize, channel: Channel) -> bool {
        self.grid[row][channel.index()]
    }

    pub fn can_change(&self, row: usize, channel: Channel) -> bool {
        let is_open = !self.is_paused;
        is_open && !is_locked(row, channel)
    }

    pub fn toggle(&mut self, row: usize, channel: Channel) {
        if is_locked(row, channel) {
            return;
        }
        let cell = &mut self.grid[row][channel.index()];
        *cell = !*cell;
    }

    fn free_cells(&self, channel: Channel) -> Vec<bool> {
        let rows = 0..EVENTS.len();
        let free = rows.filter(|row| !is_locked(*row, channel));
        free.map(|row| self.is_on(row, channel)).collect()
    }

    pub fn column(&self, channel: Channel) -> Reach {
        reach_of(&self.free_cells(channel))
    }

    pub fn toggle_column(&mut self, channel: Channel) {
        let is_on = self.column(channel) != Reach::All;
        for (row, cells) in self.grid.iter_mut().enumerate() {
            if !is_locked(row, channel) {
                cells[channel.index()] = is_on;
            }
        }
    }

    pub fn preset(&self) -> String {
        let mut presets = PRESETS.into_iter();
        let found = presets.find(|preset| preset.grid() == self.grid);
        found.map_or("", Preset::label).to_string()
    }

    pub fn apply(&mut self, preset: Preset) {
        self.grid = preset.grid();
        self.spoken = format!("{} applied", preset.label());
    }

    pub fn is_changed(&self) -> bool {
        self.grid != self.saved
    }

    pub fn save(&mut self) {
        self.saved = self.grid;
        self.spoken = "Notifications saved".to_string();
    }

    pub fn discard(&mut self) {
        self.grid = self.saved;
        self.spoken = "Changes discarded".to_string();
    }

    pub fn reach_text(&self) -> String {
        let silent = self
            .grid
            .iter()
            .filter(|row| reach_of(&row[..]) == Reach::None);
        let count = silent.count();
        if self.is_paused {
            return "Everything is paused until you turn it on again".to_string();
        }
        if count == 0 {
            return "Every event reaches you somewhere".to_string();
        }
        if count == 1 {
            return "1 event never reaches you".to_string();
        }
        format!("{count} events never reach you")
    }
}

pub fn rows_in(group: &str) -> Vec<usize> {
    let rows = 0..EVENTS.len();
    rows.filter(|row| EVENTS[*row].group == group).collect()
}
