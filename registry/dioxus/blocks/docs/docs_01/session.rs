use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::data::Manager;
use super::page_text::TextFormat;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InstallTab {
    Cli,
    Manual,
}

impl InstallTab {
    pub fn id(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Manual => "manual",
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct DocsState {
    pub manager: Manager,
    pub install_tab: InstallTab,
    pub is_command_copied: bool,
    pub is_page_copied: bool,
    pub nav_query: String,
    /// The heading the demonstration scrolls the frame to, or the top of the page.
    pub read_to: &'static str,
    /// Counts the requests, so asking twice for the same place still scrolls.
    pub read_request: u32,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum DocsAction {
    ManagerPicked { manager: Manager },
    TabPicked { tab: InstallTab },
    CommandCopied,
    CommandReset,
    PageCopied { format: TextFormat },
    PageReset,
    NavSearched { query: String },
    ReadTo { heading: &'static str },
}

type Step = SessionStep<DocsState, DocsAction>;

pub const TOP: &str = "top";

pub fn initial() -> DocsState {
    DocsState {
        manager: Manager::Pnpm,
        install_tab: InstallTab::Cli,
        is_command_copied: false,
        is_page_copied: false,
        nav_query: String::new(),
        read_to: TOP,
        read_request: 0,
        spoken: String::new(),
    }
}

fn copied_line_of(format: TextFormat) -> &'static str {
    if format == TextFormat::Markdown {
        return "Page copied as Markdown";
    }
    "Page copied"
}

pub fn reducer(state: &DocsState, action: &DocsAction) -> DocsState {
    match action {
        DocsAction::ManagerPicked { manager } => DocsState {
            manager: *manager,
            is_command_copied: false,
            ..state.clone()
        },
        DocsAction::TabPicked { tab } => DocsState {
            install_tab: *tab,
            ..state.clone()
        },
        DocsAction::CommandCopied => DocsState {
            is_command_copied: true,
            spoken: "Command copied".to_string(),
            ..state.clone()
        },
        DocsAction::CommandReset => DocsState {
            is_command_copied: false,
            ..state.clone()
        },
        DocsAction::PageCopied { format } => DocsState {
            is_page_copied: true,
            spoken: copied_line_of(*format).to_string(),
            ..state.clone()
        },
        DocsAction::PageReset => DocsState {
            is_page_copied: false,
            ..state.clone()
        },
        DocsAction::NavSearched { query } => DocsState {
            nav_query: query.clone(),
            ..state.clone()
        },
        DocsAction::ReadTo { heading } => DocsState {
            read_to: heading,
            read_request: state.read_request + 1,
            ..state.clone()
        },
    }
}

const KEY_MS: u64 = 110;

fn nav_typing(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let mut steps = Vec::new();
    for (index, query) in prefixes.into_iter().enumerate() {
        let after = key_delay_of(index, start_after, KEY_MS);
        let step = SessionStep::new(after as f64, DocsAction::NavSearched { query });
        steps.push(step.by(StepBy::Demo));
    }
    steps
}

fn manager(after: f64, value: Manager) -> Step {
    let control = match value {
        Manager::Pnpm => "pm-pnpm",
        Manager::Npm => "pm-npm",
        Manager::Yarn => "pm-yarn",
        Manager::Bun => "pm-bun",
    };
    SessionStep::new(after, DocsAction::ManagerPicked { manager: value })
        .by(StepBy::Demo)
        .press(control)
}

fn tab(after: f64, value: InstallTab) -> Step {
    let control = match value {
        InstallTab::Cli => "tab-cli",
        InstallTab::Manual => "tab-manual",
    };
    SessionStep::new(after, DocsAction::TabPicked { tab: value })
        .by(StepBy::Demo)
        .press(control)
}

fn read_to(after: f64, heading: &'static str) -> Step {
    SessionStep::new(after, DocsAction::ReadTo { heading }).by(StepBy::Demo)
}

/// A developer switches the command to their package manager, copies it, reads the manual steps
/// further down, looks for the flag pages in the sidebar, and puts everything back as it was.
pub fn script() -> Vec<Step> {
    let mut steps = vec![
        manager(1500.0, Manager::Npm),
        manager(1300.0, Manager::Bun),
        SessionStep::new(1200.0, DocsAction::CommandCopied)
            .by(StepBy::Demo)
            .press("copy-command"),
        tab(1800.0, InstallTab::Manual),
        read_to(1800.0, "keys"),
        read_to(1700.0, "check"),
    ];
    steps.extend(nav_typing("flag", 1400));
    let cleared = DocsAction::NavSearched {
        query: String::new(),
    };
    let tail = [
        SessionStep::new(2400.0, cleared)
            .by(StepBy::Demo)
            .press("nav-clear"),
        read_to(1300.0, TOP),
        tab(1100.0, InstallTab::Cli),
        manager(1000.0, Manager::Pnpm),
    ];
    steps.extend(tail);
    steps
}

pub fn resting() -> DocsState {
    initial()
}

pub const LOOP_AFTER_MS: f64 = 2200.0;
