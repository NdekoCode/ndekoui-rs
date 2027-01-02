use gpui::Empty;
use ndekoui_gpui::icons::{
    CircleCheckIcon, CircleDashedIcon, CircleXIcon, HandIcon, LoaderCircleIcon,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;

use crate::components::lib::agent_run::format_duration;
use crate::components::ui::chat_motion::Swap;

use super::run::{StepRun, StepStatus};

fn turning_glyph_look() -> Look {
    Look::new().text_color(theme().primary_ink).size_4()
}

fn turn_start_look() -> Look {
    Look::new()
}

fn one_turn_look() -> Look {
    Look::new()
        .rotate(360.0)
        .transition(Moves::MOVE, 800, Curve::Bezier(0.77, 0.0, 0.175, 1.0))
}

fn status_word_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Running => "running",
        StepStatus::Retrying => "trying again",
        StepStatus::Failed => "failed",
        StepStatus::Waiting => "waiting for you",
        StepStatus::Done => "done",
        StepStatus::Denied => "denied by you",
        StepStatus::Skipped => "skipped",
    }
}

fn status_key_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Running => "running",
        StepStatus::Retrying => "retrying",
        StepStatus::Failed => "failed",
        StepStatus::Waiting => "waiting",
        StepStatus::Done => "done",
        StepStatus::Denied => "denied",
        StepStatus::Skipped => "skipped",
    }
}

fn turn_style_of(is_turned: bool) -> Look {
    if is_turned {
        return one_turn_look();
    }
    turn_start_look()
}

async fn turn_after_drawn(is_turned: Signal<bool>) {
    let mut frames = Frames::start();
    let _ = frames.next().await;
    let _ = frames.next().await;
    is_turned.set(true);
}

struct TurningMark {
    key: Key,
}

component!(TurningMark);

impl TurningMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TurningMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_turned = use_signal(window, cx, || false);
        use_effect(window, cx, {
            let is_turned = is_turned.clone();
            move || {
                spawn(turn_after_drawn(is_turned));
            }
        });
        if should_reduce_motion() {
            return LoaderCircleIcon::new()
                .look(turning_glyph_look())
                .into_any_element();
        }
        let style = turn_style_of(is_turned());
        div()
            .look(cn([style, Look::new().flex()]))
            .child(LoaderCircleIcon::new().look(turning_glyph_look()))
            .into_any_element()
    }
}

struct StatusGlyph {
    key: Key,
    status: StepStatus,
}

component!(StatusGlyph);

impl StatusGlyph {
    #[track_caller]
    pub fn new(status: StepStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        match status {
            StepStatus::Running | StepStatus::Retrying => TurningMark::new().into_any_element(),
            StepStatus::Failed => CircleXIcon::new()
                .look(Look::new().text_color(theme().destructive_ink).size_4())
                .into_any_element(),
            StepStatus::Waiting => HandIcon::new()
                .look(Look::new().text_color(theme().warning_foreground).size_4())
                .into_any_element(),
            StepStatus::Done => CircleCheckIcon::new()
                .look(Look::new().text_color(theme().success_foreground).size_4())
                .into_any_element(),
            StepStatus::Denied => CircleXIcon::new()
                .look(Look::new().text_color(theme().muted_foreground).size_4())
                .into_any_element(),
            StepStatus::Skipped => CircleDashedIcon::new()
                .look(Look::new().text_color(theme().muted_foreground).size_4())
                .into_any_element(),
        }
    }
}

fn caption_of(step_run: &StepRun) -> Option<String> {
    if step_run.status == StepStatus::Skipped {
        return Some("Skipped".to_string());
    }
    let is_done = step_run.status == StepStatus::Done;
    let has_duration = is_done && step_run.ms > 0.0;
    if has_duration {
        let duration = format_duration(step_run.ms);
        return Some(duration);
    }
    None
}

pub struct StateMark {
    key: Key,
    step_run: Option<StepRun>,
}

component!(StateMark);
ndekoui_gpui::default_new!(StateMark);

#[allow(dead_code)]
impl StateMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            step_run: None,
        }
    }

    pub fn step_run(mut self, step_run: StepRun) -> Self {
        self.step_run = Some(step_run);
        self
    }
}

impl RenderOnce for StateMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { step_run, .. } = self;

        let Some(step_run) = step_run else {
            return Empty.into_any_element();
        };
        let caption = caption_of(&step_run);
        let status = step_run.status;
        let swap_key = status_key_of(status);
        div()
            .look(Look::new().flex().flex_shrink_0().items_center().gap_1())
            .when_some(caption, |parent, caption| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(11.0))
                                .line_height(rems(1.0))
                                .tabular(),
                        )
                        .child(caption),
                )
            })
            .child(
                Swap::new()
                    .look(Look::new().size_4())
                    .swap_key(swap_key)
                    .content(move || StatusGlyph::new(status)),
            )
            .into_any_element()
    }
}

fn timed_word_of(word: &str, ms: f64) -> String {
    if ms <= 0.0 {
        return word.to_string();
    }
    let duration = format_duration(ms);
    format!("{word} in {duration}")
}

pub fn state_words_of<'a>(step_run: impl Into<Option<&'a StepRun>>) -> String {
    let Some(step_run) = step_run.into() else {
        return "not run yet".to_string();
    };
    let word = status_word_of(step_run.status);
    if step_run.status == StepStatus::Failed {
        let note = step_run.note.as_deref();
        let reason = note.unwrap_or("no answer");
        return format!("{word}: {reason}");
    }
    if step_run.status != StepStatus::Done {
        return word.to_string();
    }
    let timed = timed_word_of(word, step_run.ms);
    if let Some(note) = &step_run.note {
        return format!("{timed}. {note}");
    }
    timed
}
