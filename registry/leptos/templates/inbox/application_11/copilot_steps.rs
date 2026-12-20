use leptos::prelude::*;
use ndekoui_leptos::cn;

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

/// The run of the step `id`, or `first` once it left the list.
fn run_in(steps: &[StepRun], id: StepId, first: StepRun) -> StepRun {
    let found = steps.iter().find(|run| run.id == id);
    let run = found.copied();
    run.unwrap_or(first)
}

#[component]
fn ArticleRow(article: &'static Article, #[prop(into)] is_arriving: Signal<bool>) -> impl IntoView {
    let row_class = move || cn(&[ARTICLE_ROW, arrival_of(is_arriving.get())]);

    view! {
        <li class=row_class>
            <span class=ARTICLE_MARK>{article.number}</span>
            <span class="flex min-w-0 flex-col">
                <span class="truncate font-medium">{article.title}</span>
                <span class="text-muted-foreground leading-4">{article.excerpt}</span>
            </span>
        </li>
    }
}

#[component]
fn StepRow(
    #[prop(into)] run: Signal<StepRun>,
    #[prop(into)] is_last: Signal<bool>,
    #[prop(into)] articles_found: Signal<usize>,
) -> impl IntoView {
    let id = run.with_untracked(|run| run.id);
    let step = step_of(id);
    let status = Memo::new(move |_| run.with(|run| run.status));
    let is_running = Signal::derive(move || status.get() == CallStatus::Running);
    let timespan = Signal::derive(move || run.with(StepRun::timespan));
    let articles = Memo::new(move |_| articles_of(articles_found.get()));
    let shows_articles = move || {
        let has_articles = articles.with(|articles| !articles.is_empty());
        id == StepId::Search && has_articles
    };
    let row_class = move || cn(&[STEP_ROW, arrival_of(is_running.get())]);
    // Keyed by status in React: the line comes back and fades in when the
    // step is done.
    let subline = move || {
        let current = status.get();
        view! {
            <p class="text-muted-foreground text-xs leading-5 transition-opacity duration-300 starting:opacity-0">
                {subline_of(step, current)}
            </p>
        }
    };

    view! {
        <li class=row_class>
            <Show when=move || !is_last.get()>
                <span aria-hidden="true" class="bg-border absolute start-2 top-6 bottom-1 w-px"></span>
            </Show>
            <span class="flex h-5 shrink-0 items-center">
                <CallStatusMark status=status />
            </span>
            <div class="flex min-w-0 flex-1 flex-col">
                <p class="flex h-5 items-center gap-2 text-[13px]">
                    <span class="min-w-0 flex-1 truncate font-medium">{step.title}</span>
                    <LiveDuration
                        item=timespan
                        is_running=is_running
                        class="text-muted-foreground w-10 shrink-0 text-end text-xs"
                    />
                </p>
                {subline}
                <Show when=shows_articles>
                    <ul aria-label="Articles found" class="flex flex-col gap-1 pt-1">
                        <For each=move || articles.get() key=|article| article.number let:article>
                            <ArticleRow article=article is_arriving=is_running />
                        </For>
                    </ul>
                </Show>
            </div>
        </li>
    }
}

/// Rows arrive at the end of the list, where nothing sits under them, so a
/// fade is enough and nothing is resized by script.
#[component]
pub fn CopilotSteps(
    #[prop(into)] steps: Signal<Vec<StepRun>>,
    #[prop(into)] articles_found: Signal<usize>,
) -> impl IntoView {
    let row = move |first: StepRun| {
        let id = first.id;
        let run = Signal::derive(move || steps.with(|steps| run_in(steps, id, first)));
        let is_last = Signal::derive(move || {
            let last = steps.with(|steps| steps.last().map(|run| run.id));
            last == Some(id)
        });
        view! { <StepRow run=run is_last=is_last articles_found=articles_found /> }
    };

    view! {
        <ol aria-label="What the copilot did" class="flex flex-col">
            <For each=move || steps.get() key=|run| run.id children=row />
        </ol>
    }
}
