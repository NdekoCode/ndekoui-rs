use leptos::prelude::*;
use ndekoui_leptos::cn;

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

fn run_word_of(mark: RunMark) -> Option<&'static str> {
    match mark {
        RunMark::NoRun => None,
        RunMark::Failing => Some(", failing"),
        RunMark::Passing => Some(", passing"),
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
    #[prop(into)] tab: Signal<PanelTab>,
    #[prop(into)] hunks_started: Signal<usize>,
    #[prop(into)] hunks_done: Signal<usize>,
    #[prop(into)] test_run: Signal<TestRun>,
    #[prop(into)] page_version: Signal<PageVersion>,
    #[prop(into)] is_active: Signal<bool>,
    on_tab_change: Callback<PanelTab>,
    on_page_version_change: Callback<PageVersion>,
    class: &'static str,
) -> impl IntoView {
    let run_mark = Memo::new(move |_| run_mark_of(test_run.get()));
    let has_hunks = move || hunks_started.get() > 0;
    let tab_value = Signal::derive(move || {
        let current = tab.get();
        current.as_str().to_string()
    });
    let change_tab = move |value: String| {
        if let Some(found) = tab_of(&value) {
            on_tab_change.run(found);
        }
    };
    let classes = cn(&["min-h-0 gap-3", class]);
    let dot_class = move || cn(&[RUN_DOT, run_dot_of(run_mark.get())]);
    let run_word = move || run_word_of(run_mark.get());
    let can_compare = Signal::derive(move || test_run.get() == TestRun::Passed);

    view! {
        <Tabs value=tab_value on_value_change=change_tab class=classes>
            <TabsList
                variant=TabsListVariant::Segmented
                attr:aria-label="What the agent produced"
                class="shrink-0"
            >
                <TabsTab value="diff">
                    "Diff"
                    <Show when=has_hunks>
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {move || hunks_started.get()}
                            <span class="sr-only">" hunks"</span>
                        </span>
                    </Show>
                </TabsTab>
                <TabsTab value="tests">
                    "Tests"
                    <span class=dot_class>
                        <span class="sr-only">{run_word}</span>
                    </span>
                </TabsTab>
                <TabsTab value="preview">"Preview"</TabsTab>
            </TabsList>
            <TabsPanel value="diff" class="flex min-h-0 flex-col">
                <DiffView hunks_started=hunks_started hunks_done=hunks_done is_active=is_active />
            </TabsPanel>
            <TabsPanel value="tests" class="flex min-h-0 flex-col">
                <TestsView test_run=test_run is_active=is_active />
            </TabsPanel>
            <TabsPanel value="preview" class="flex min-h-0 flex-col">
                <PreviewView
                    version=page_version
                    can_compare=can_compare
                    on_version_change=on_page_version_change
                />
            </TabsPanel>
        </Tabs>
    }
}
