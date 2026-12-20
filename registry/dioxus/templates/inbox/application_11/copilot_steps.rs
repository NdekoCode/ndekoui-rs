use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::agent_run::CallStatus;
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{ARTICLES, Article, CopilotStep, StepId, step_of};
use super::session::StepRun;

const ARTICLE_ROW: &str =
    "bg-foreground/[0.04] flex items-start gap-2 rounded-md px-2 py-1.5 text-xs";

const ARTICLE_MARK: &str = "keycap-3d text-muted-foreground mt-px inline-flex h-4 min-w-4 shrink-0 items-center justify-center rounded-[4px] px-1 text-[10px] leading-none font-medium tabular-nums";

const STEP_ROW: &str = "relative flex gap-2.5 pb-3 last:pb-0";

fn subline_of(step: &CopilotStep, status: CallStatus) -> &'static str {
    if status == CallStatus::Done {
        return step.done_summary;
    }
    step.detail
}

/// A row rises in while the copilot is at that step. Coming back to the
/// ticket shows what is already there, still.
fn arrival_of(is_arriving: bool) -> &'static str {
    if is_arriving {
        return "transition-[opacity,translate] duration-300 ease-(--ease-out-strong) starting:translate-y-1 starting:opacity-0";
    }
    ""
}

fn articles_of(found: usize) -> Vec<&'static Article> {
    let shown = ARTICLES.iter().take(found);
    shown.collect()
}

#[component]
fn ArticleRow(article: &'static Article, is_arriving: bool) -> Element {
    let row_class = cn(&[ARTICLE_ROW, arrival_of(is_arriving)]);

    rsx! {
        li { class: row_class,
            span { class: ARTICLE_MARK, "{article.number}" }
            span { class: "flex min-w-0 flex-col",
                span { class: "truncate font-medium", "{article.title}" }
                span { class: "text-muted-foreground leading-4", "{article.excerpt}" }
            }
        }
    }
}

#[component]
fn StepRow(run: StepRun, is_last: bool, articles_found: usize) -> Element {
    let step = step_of(run.id);
    let is_running = run.status == CallStatus::Running;
    let articles = articles_of(articles_found);
    let has_articles = !articles.is_empty();
    let shows_articles = run.id == StepId::Search && has_articles;
    let row_class = cn(&[STEP_ROW, arrival_of(is_running)]);
    let subline = subline_of(step, run.status);
    let subline_key = run.status.name();

    rsx! {
        li { class: row_class,
            if !is_last {
                span {
                    "aria-hidden": "true",
                    class: "bg-border absolute start-2 top-6 bottom-1 w-px",
                }
            }
            span { class: "flex h-5 shrink-0 items-center",
                CallStatusMark { status: run.status }
            }
            div { class: "flex min-w-0 flex-1 flex-col",
                p { class: "flex h-5 items-center gap-2 text-[13px]",
                    span { class: "min-w-0 flex-1 truncate font-medium", "{step.title}" }
                    LiveDuration {
                        item: run.timespan(),
                        is_running,
                        class: "text-muted-foreground w-10 shrink-0 text-end text-xs",
                    }
                }
                // Keyed by status in React: the line comes back and fades in
                // when the step is done.
                for key in [subline_key] {
                    p {
                        key: "{key}",
                        class: "text-muted-foreground text-xs leading-5 transition-opacity duration-300 starting:opacity-0",
                        "{subline}"
                    }
                }
                if shows_articles {
                    ul {
                        "aria-label": "Articles found",
                        class: "flex flex-col gap-1 pt-1",
                        for article in articles {
                            ArticleRow {
                                key: "{article.number}",
                                article,
                                is_arriving: is_running,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Rows arrive at the end of the list, where nothing sits under them, so a
/// fade is enough and nothing is resized by script.
#[component]
pub fn CopilotSteps(steps: Vec<StepRun>, articles_found: usize) -> Element {
    let last_index = steps.len().saturating_sub(1);

    rsx! {
        ol { "aria-label": "What the copilot did", class: "flex flex-col",
            for (index, run) in steps.iter().enumerate() {
                StepRow {
                    key: "{run.id:?}",
                    run: *run,
                    is_last: index == last_index,
                    articles_found,
                }
            }
        }
    }
}
