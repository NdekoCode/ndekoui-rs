use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::CallStatus;
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{ARTICLES, Article, CopilotStep, StepId, step_of};
use super::session::StepRun;

fn article_row_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .items_start()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .py_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn article_mark_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .mt_px()
        .flex()
        .h_4()
        .min_w_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .px_1()
        .text_size(px(10.0))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn step_row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .gap_2p5()
        .pb_3()
        .last(|look| look.pb_0())
}

fn subline_of(step: &CopilotStep, status: CallStatus) -> &'static str {
    if status == CallStatus::Done {
        return step.done_summary;
    }
    step.detail
}

fn arrival_of(is_arriving: bool) -> Look {
    if is_arriving {
        return Look::new()
            .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
            .starting(|look| look.translate_y(rems(0.25)).opacity(0.0));
    }
    Look::new()
}

fn articles_of(found: usize) -> Vec<&'static Article> {
    let shown = ARTICLES.iter().take(found);
    shown.collect()
}

struct ArticleRow {
    key: Key,
    article: &'static Article,
    is_arriving: bool,
}

component!(ArticleRow);

impl ArticleRow {
    #[track_caller]
    pub fn new(article: &'static Article) -> Self {
        Self {
            key: Key::here(),
            article,
            is_arriving: false,
        }
    }

    pub fn is_arriving(mut self, is_arriving: bool) -> Self {
        self.is_arriving = is_arriving;
        self
    }
}

impl RenderOnce for ArticleRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            article,
            is_arriving,
            ..
        } = self;

        let row_look = cn([article_row_look(), arrival_of(is_arriving)]);

        div()
            .look(row_look)
            .child(
                div()
                    .look(article_mark_look())
                    .child(article.number.to_string()),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col())
                    .child(
                        div()
                            .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                            .child(article.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .line_height(rems(1.0)),
                            )
                            .child(article.excerpt),
                    ),
            )
    }
}

struct StepRow {
    key: Key,
    run: StepRun,
    is_last: bool,
    articles_found: usize,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    pub fn new(run: StepRun) -> Self {
        Self {
            key: Key::here(),
            run,
            is_last: false,
            articles_found: 0,
        }
    }

    pub fn is_last(mut self, is_last: bool) -> Self {
        self.is_last = is_last;
        self
    }

    pub fn articles_found(mut self, articles_found: usize) -> Self {
        self.articles_found = articles_found;
        self
    }
}

impl RenderOnce for StepRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            run,
            is_last,
            articles_found,
            ..
        } = self;

        let step = step_of(run.id);
        let is_running = run.status == CallStatus::Running;
        let articles = articles_of(articles_found);
        let has_articles = !articles.is_empty();
        let shows_articles = run.id == StepId::Search && has_articles;
        let row_look = cn([step_row_look(), arrival_of(is_running)]);
        let subline = subline_of(step, run.status);
        let subline_key = run.status.name();

        div()
            .look(row_look)
            .when(!is_last, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().border)
                                .absolute()
                                .left_2()
                                .top_6()
                                .bottom_1()
                                .w_px(),
                        )
                        .data("aria-hidden", true),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().h_5().flex_shrink_0().items_center())
                    .child(CallStatusMark::new().status(run.status)),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_5()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(step.title),
                            )
                            .child(
                                LiveDuration::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_10()
                                            .flex_shrink_0()
                                            .text_right()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .item(run.timespan())
                                    .is_running(is_running),
                            ),
                    )
                    .children([subline_key].into_iter().map(|key| {
                        div()
                            .id(key)
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.25))
                                    .transition(Moves::OPACITY, 300, Curve::Default)
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .child(subline)
                    }))
                    .when(shows_articles, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1().pt_1())
                                .role(Role::List)
                                .aria_label("Articles found")
                                .children(articles.into_iter().map(|article| {
                                    ArticleRow::new(article)
                                        .key(article.number.to_string())
                                        .is_arriving(is_running)
                                })),
                        )
                    }),
            )
    }
}

pub struct CopilotSteps {
    key: Key,
    steps: Vec<StepRun>,
    articles_found: usize,
}

component!(CopilotSteps);

#[allow(dead_code)]
impl CopilotSteps {
    #[track_caller]
    pub fn new(steps: Vec<StepRun>) -> Self {
        Self {
            key: Key::here(),
            steps,
            articles_found: 0,
        }
    }

    pub fn articles_found(mut self, articles_found: usize) -> Self {
        self.articles_found = articles_found;
        self
    }
}

impl RenderOnce for CopilotSteps {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            steps,
            articles_found,
            ..
        } = self;

        let last_index = steps.len().saturating_sub(1);

        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .aria_label("What the copilot did")
            .children(steps.iter().enumerate().map(|(index, run)| {
                StepRow::new(*run)
                    .key(format!("{:?}", run.id))
                    .is_last(index == last_index)
                    .articles_found(articles_found)
            }))
    }
}
