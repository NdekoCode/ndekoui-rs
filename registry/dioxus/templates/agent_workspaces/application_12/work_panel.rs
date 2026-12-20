use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use super::data::PanelTab;
use super::diff_view::DiffView;
use super::preview_view::PreviewView;
use super::session::{PageVersion, TestRun};
use super::tests_view::TestsView;

const RUN_DOT: &str = "size-1.5 rounded-full transition-colors duration-500";

#[derive(Clone, Copy, PartialEq, Eq)]
enum RunMark {
    NoRun,
    Failing,
    Passing,
}

fn run_dot_of(mark: RunMark) -> &'static str {
    match mark {
        RunMark::NoRun => "hidden",
        RunMark::Failing => "bg-destructive",
        RunMark::Passing => "bg-success",
    }
}

fn run_word_of(mark: RunMark) -> &'static str {
    match mark {
        RunMark::NoRun => "",
        RunMark::Failing => ", failing",
        RunMark::Passing => ", passing",
    }
}

/// While the second run streams, the tab still says what the first one
/// found.
fn run_mark_of(test_run: TestRun) -> RunMark {
    if test_run == TestRun::Passed {
        return RunMark::Passing;
    }
    let is_failed = test_run == TestRun::Failed;
    let is_passing = test_run == TestRun::Passing;
    let has_failed = is_failed || is_passing;
    if has_failed {
        return RunMark::Failing;
    }
    RunMark::NoRun
}

fn tab_of(value: &str) -> Option<PanelTab> {
    match value {
        "diff" => Some(PanelTab::Diff),
        "tests" => Some(PanelTab::Tests),
        "preview" => Some(PanelTab::Preview),
        _ => None,
    }
}

/// The diff, the tests and the preview of the page, one tab each.
#[component]
pub fn WorkPanel(
    tab: PanelTab,
    hunks_started: usize,
    hunks_done: usize,
    test_run: TestRun,
    page_version: PageVersion,
    is_active: bool,
    on_tab_change: EventHandler<PanelTab>,
    on_page_version_change: EventHandler<PageVersion>,
    class: &'static str,
) -> Element {
    let run_mark = run_mark_of(test_run);
    let has_hunks = hunks_started > 0;
    let change_tab = move |value: String| {
        if let Some(found) = tab_of(&value) {
            on_tab_change.call(found);
        }
    };
    let classes = cn(&["min-h-0 gap-3", class]);
    let dot_class = cn(&[RUN_DOT, run_dot_of(run_mark)]);
    let run_word = run_word_of(run_mark);
    let can_compare = test_run == TestRun::Passed;

    rsx! {
        Tabs {
            value: tab.as_str(),
            on_value_change: change_tab,
            class: classes,
            TabsList {
                variant: TabsListVariant::Segmented,
                aria_label: "What the agent produced",
                class: "shrink-0",
                TabsTab { value: "diff",
                    "Diff"
                    if has_hunks {
                        span { class: "text-muted-foreground text-xs tabular-nums",
                            "{hunks_started}"
                            span { class: "sr-only", " hunks" }
                        }
                    }
                }
                TabsTab { value: "tests",
                    "Tests"
                    span { class: dot_class,
                        span { class: "sr-only", "{run_word}" }
                    }
                }
                TabsTab { value: "preview", "Preview" }
            }
            TabsPanel { value: "diff", class: "flex min-h-0 flex-col",
                DiffView { hunks_started, hunks_done, is_active }
            }
            TabsPanel { value: "tests", class: "flex min-h-0 flex-col",
                TestsView { test_run, is_active }
            }
            TabsPanel { value: "preview", class: "flex min-h-0 flex-col",
                PreviewView {
                    version: page_version,
                    can_compare,
                    on_version_change: on_page_version_change,
                }
            }
        }
    }
}
