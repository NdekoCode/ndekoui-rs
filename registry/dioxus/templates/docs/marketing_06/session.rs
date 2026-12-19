use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};
use crate::components::lib::words::count_of;

use super::data::{InstallTab, Manager};
use super::pages::{PageId, page_of};
use super::search::search_of;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Home,
    Page(PageId),
}

#[derive(Clone, PartialEq)]
pub struct DocsState {
    pub route: Route,
    pub query: String,
    pub manager: Manager,
    pub install_tab: InstallTab,
    pub is_command_copied: bool,
    /// The heading the frame scrolls to, or the top of the page.
    pub read_to: &'static str,
    /// Counts the requests, so asking twice for the same place still scrolls.
    pub read_request: u32,
    pub is_nav_open: bool,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum DocsAction {
    Searched {
        query: String,
    },
    Opened {
        route: Route,
        heading: Option<&'static str>,
    },
    ManagerPicked {
        manager: Manager,
    },
    TabPicked {
        tab: InstallTab,
    },
    CommandCopied,
    CommandReset,
    ReadTo {
        heading: &'static str,
    },
    Nav {
        is_open: bool,
    },
}

type Step = SessionStep<DocsState, DocsAction>;

pub const TOP: &str = "top";

pub fn initial() -> DocsState {
    DocsState {
        route: Route::Home,
        query: String::new(),
        manager: Manager::Pnpm,
        install_tab: InstallTab::Cli,
        is_command_copied: false,
        read_to: TOP,
        read_request: 0,
        is_nav_open: false,
        spoken: String::new(),
    }
}

fn results_line_of(query: &str) -> String {
    let results = search_of(query);
    let is_blank = query.trim().is_empty();
    if is_blank {
        return String::new();
    }
    if results.is_empty() {
        return "No page matches".to_string();
    }
    count_of(results.len(), "result", None)
}

fn opened_line_of(route: Route) -> &'static str {
    let Route::Page(page_id) = route else {
        return "Docs home";
    };
    page_of(page_id).title
}

fn opened(state: &DocsState, route: Route, heading: Option<&'static str>) -> DocsState {
    let read_to = heading.unwrap_or(TOP);
    DocsState {
        route,
        query: String::new(),
        read_to,
        read_request: state.read_request + 1,
        is_nav_open: false,
        spoken: opened_line_of(route).to_string(),
        ..state.clone()
    }
}

pub fn reducer(state: &DocsState, action: &DocsAction) -> DocsState {
    match action {
        DocsAction::Searched { query } => DocsState {
            query: query.clone(),
            spoken: results_line_of(query),
            ..state.clone()
        },
        DocsAction::Opened { route, heading } => opened(state, *route, *heading),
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
        DocsAction::ReadTo { heading } => DocsState {
            read_to: heading,
            read_request: state.read_request + 1,
            ..state.clone()
        },
        DocsAction::Nav { is_open } => DocsState {
            is_nav_open: *is_open,
            ..state.clone()
        },
    }
}

const KEY_MS: u64 = 110;

fn typing(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let mut steps = Vec::new();
    for (index, query) in prefixes.into_iter().enumerate() {
        let after = key_delay_of(index, start_after, KEY_MS);
        let step = SessionStep::new(after as f64, DocsAction::Searched { query });
        steps.push(step.by(StepBy::Demo));
    }
    steps
}

fn open(after: f64, press: &'static str, route: Route, heading: Option<&'static str>) -> Step {
    SessionStep::new(after, DocsAction::Opened { route, heading })
        .by(StepBy::Demo)
        .press(press)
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

fn nav(after: f64, is_open: bool) -> Step {
    SessionStep::new(after, DocsAction::Nav { is_open }).by(StepBy::Demo)
}

/// A developer searches the home page for install, opens the page, switches to bun and copies the
/// command, reads the manual steps, goes on to the next page, finds the timeout of an approval in
/// the sidebar and goes back home. On a phone the sidebar is the sheet the demonstration opens.
pub fn script() -> Vec<Step> {
    let installation = Route::Page(PageId::Installation);
    let approvals = Route::Page(PageId::Approvals);
    let mut steps = typing("install", 1500);
    let reading = [
        open(1700.0, "result-0", installation, None),
        manager(1700.0, Manager::Bun),
        SessionStep::new(1200.0, DocsAction::CommandCopied)
            .by(StepBy::Demo)
            .press("copy-command"),
        tab(1700.0, InstallTab::Manual),
        read_to(1600.0, "key"),
        open(1800.0, "next-page", approvals, None),
        nav(1400.0, true),
    ];
    steps.extend(reading);
    steps.extend(typing("timeout", 600));
    let ending = [
        open(1700.0, "result-0", approvals, Some("timeout")),
        open(3000.0, "brand", Route::Home, None),
    ];
    steps.extend(ending);
    steps
}

/// Under reduced motion the docs rest on the installation page, with every part of a page in view.
pub fn resting() -> DocsState {
    DocsState {
        route: Route::Page(PageId::Installation),
        ..initial()
    }
}

pub const LOOP_AFTER_MS: f64 = 2400.0;
