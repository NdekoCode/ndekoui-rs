use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use super::data::PanelTab;
use super::diff_view::DiffView;
use super::preview_view::PreviewView;
use super::session::{PageVersion, TestRun};
use super::tests_view::TestsView;

fn run_dot_look() -> Look {
    Look::new()
        .size_1p5()
        .rounded_full()
        .transition(Moves::COLORS, 500, Curve::Default)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RunMark {
    NoRun,
    Failing,
    Passing,
}

fn run_dot_of(mark: RunMark) -> Look {
    match mark {
        RunMark::NoRun => Look::new().hidden(),
        RunMark::Failing => Look::new().bg(theme().destructive),
        RunMark::Passing => Look::new().bg(theme().success),
    }
}

fn run_word_of(mark: RunMark) -> &'static str {
    match mark {
        RunMark::NoRun => "",
        RunMark::Failing => ", failing",
        RunMark::Passing => ", passing",
    }
}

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

pub struct WorkPanel {
    key: Key,
    tab: PanelTab,
    hunks_started: usize,
    hunks_done: usize,
    test_run: TestRun,
    page_version: PageVersion,
    is_active: bool,
    on_tab_change: EventHandler<PanelTab>,
    on_page_version_change: EventHandler<PageVersion>,
    look: Look,
}

component!(WorkPanel);

#[allow(dead_code)]
impl WorkPanel {
    #[track_caller]
    pub fn new(tab: PanelTab, test_run: TestRun, page_version: PageVersion) -> Self {
        Self {
            key: Key::here(),
            tab,
            hunks_started: 0,
            hunks_done: 0,
            test_run,
            page_version,
            is_active: false,
            on_tab_change: Callback::new(|_| {}),
            on_page_version_change: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn hunks_started(mut self, hunks_started: usize) -> Self {
        self.hunks_started = hunks_started;
        self
    }

    pub fn hunks_done(mut self, hunks_done: usize) -> Self {
        self.hunks_done = hunks_done;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_tab_change(mut self, on_tab_change: impl Fn(PanelTab) + 'static) -> Self {
        self.on_tab_change = Callback::new(on_tab_change);
        self
    }

    pub fn on_page_version_change(
        mut self,
        on_page_version_change: impl Fn(PageVersion) + 'static,
    ) -> Self {
        self.on_page_version_change = Callback::new(on_page_version_change);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for WorkPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tab,
            hunks_started,
            hunks_done,
            test_run,
            page_version,
            is_active,
            on_tab_change,
            on_page_version_change,
            look,
            ..
        } = self;

        let run_mark = run_mark_of(test_run);
        let has_hunks = hunks_started > 0;
        let change_tab = move |value: String| {
            if let Some(found) = tab_of(&value) {
                on_tab_change.call(found);
            }
        };
        let looks = cn([Look::new().min_h_0().gap_3(), look]);
        let dot_look = cn([run_dot_look(), run_dot_of(run_mark)]);
        let run_word = run_word_of(run_mark);
        let can_compare = test_run == TestRun::Passed;

        Tabs::new()
            .look(looks)
            .value(tab.as_str())
            .on_value_change(change_tab)
            .child(
                TabsList::new()
                    .look(Look::new().flex_shrink_0())
                    .variant(TabsListVariant::Segmented)
                    .aria_label("What the agent produced")
                    .child(
                        TabsTab::new()
                            .value("diff")
                            .child("Diff")
                            .when(has_hunks, |parent| {
                                parent.child(
                                    html::inline()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(hunks_started.to_string())
                                        .child(div().look(Look::new().sr_only()).child(" hunks")),
                                )
                            }),
                    )
                    .child(
                        TabsTab::new().value("tests").child("Tests").child(
                            div()
                                .look(dot_look)
                                .child(div().look(Look::new().sr_only()).child(run_word)),
                        ),
                    )
                    .child(TabsTab::new().value("preview").child("Preview")),
            )
            .child(
                TabsPanel::new()
                    .look(Look::new().flex().min_h_0().flex_col())
                    .value("diff")
                    .child(
                        DiffView::new()
                            .hunks_started(hunks_started)
                            .hunks_done(hunks_done)
                            .is_active(is_active),
                    ),
            )
            .child(
                TabsPanel::new()
                    .look(Look::new().flex().min_h_0().flex_col())
                    .value("tests")
                    .child(TestsView::new(test_run).is_active(is_active)),
            )
            .child(
                TabsPanel::new()
                    .look(Look::new().flex().min_h_0().flex_col())
                    .value("preview")
                    .child(
                        PreviewView::new(page_version)
                            .can_compare(can_compare)
                            .on_version_change(move |event| on_page_version_change.call(event)),
                    ),
            )
    }
}
