use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::CallStatus;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::replay_button::ReplayButton;

use super::data::{REPOSITORY, StepId};
use super::session::{CodingState, Stage};

const STATUS_WORDS: [&str; 12] = [
    "Reading the code",
    "Reproducing the bug",
    "Writing the fix",
    "Running the tests",
    "Checking the page",
    "Ready",
    "Working",
    "Answering",
    "Waiting on you",
    "Opening the pull request",
    "Done",
    "Done",
];

fn dot_look() -> Look {
    Look::new()
        .size_1p5()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn working_word_of(id: StepId) -> &'static str {
    match id {
        StepId::Read => "Reading the code",
        StepId::Reproduce => "Reproducing the bug",
        StepId::Edit => "Writing the fix",
        StepId::Verify => "Running the tests",
        StepId::Preview => "Checking the page",
    }
}

fn stage_word_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "Ready",
        Stage::Working => "Working",
        Stage::Answering => "Answering",
        Stage::Asking => "Waiting on you",
        Stage::Opening => "Opening the pull request",
        Stage::Opened => "Done",
        Stage::Declined => "Done",
    }
}

fn status_dot_of(stage: Stage) -> Look {
    match stage {
        Stage::Idle => Look::new().bg(theme().muted_foreground.opacity(0.45)),
        Stage::Working => Look::new().bg(theme().info),
        Stage::Answering => Look::new().bg(theme().info),
        Stage::Asking => Look::new().bg(theme().warning),
        Stage::Opening => Look::new().bg(theme().info),
        Stage::Opened => Look::new().bg(theme().success),
        Stage::Declined => Look::new().bg(theme().success),
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_WORDS.map(String::from);
    Vec::from(words)
}

fn status_of(state: &CodingState) -> &'static str {
    if state.stage != Stage::Working {
        return stage_word_of(state.stage);
    }
    let running = state
        .steps
        .iter()
        .find(|run| run.status == CallStatus::Running);
    let Some(running) = running else {
        return stage_word_of(Stage::Working);
    };
    working_word_of(running.id)
}

fn pulse_of(stage: Stage) -> Look {
    let is_working = stage == Stage::Working;
    let is_answering = stage == Stage::Answering;
    let is_opening = stage == Stage::Opening;
    let is_live = is_working || is_answering || is_opening;
    if is_live {
        return Look::new().animate(Animation::Pulse);
    }
    Look::new()
}

pub struct AppHeader {
    key: Key,
    state: CodingState,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_open_work: EventHandler<()>,
}

component!(AppHeader);

#[allow(dead_code)]
impl AppHeader {
    #[track_caller]
    pub fn new(state: CodingState) -> Self {
        Self {
            key: Key::here(),
            state,
            can_replay: false,
            on_replay: Callback::new(|_| {}),
            on_open_work: Callback::new(|_| {}),
        }
    }

    pub fn can_replay(mut self, can_replay: bool) -> Self {
        self.can_replay = can_replay;
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Callback::new(on_replay);
        self
    }

    pub fn on_open_work(mut self, on_open_work: impl Fn(()) + 'static) -> Self {
        self.on_open_work = Callback::new(on_open_work);
        self
    }
}

impl RenderOnce for AppHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            state,
            can_replay,
            on_replay,
            on_open_work,
            ..
        } = self;

        let stage = state.stage;
        let status = status_of(&state);
        let own_dot_look = cn([dot_look(), status_dot_of(stage), pulse_of(stage)]);

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_2()
                    .px_4()
                    .py_2p5(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_40()
                            .flex_1()
                            .items_center()
                            .gap_2p5(),
                    )
                    .child(
                        CompanyMark::new()
                            .seed(REPOSITORY.owner)
                            .size(CompanyMarkSize::Lg),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                html::sentence()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(REPOSITORY.owner)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .child(format!(" / {}", REPOSITORY.name)),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(div().look(own_dot_look).data("aria-hidden", true))
                                    .child(WordRoll::new().text(status).labels(status_words())),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        ReplayButton::new()
                            .is_shown(can_replay)
                            .on_replay(move |_| on_replay.call(()))
                            .label("Replay"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().at_container(px(768.0), |look| look.hidden()))
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .data("work-open", true)
                            .aria_haspopup("dialog")
                            .on_click(move |_| on_open_work.call(()))
                            .child("Diff and tests"),
                    ),
            )
    }
}
