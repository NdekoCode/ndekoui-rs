use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BrainIcon, ChevronDownIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{Timespan, elapsed_of, format_duration};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::streamed_text::StreamedText;

use super::data::{Effort, effort_word_of};
use super::session::{TurnStage, WORD_MS};

fn toggle_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct OpenChoice {
    made_while_thinking: bool,
    is_open: bool,
}

fn headline_of(is_thinking: bool, duration: &str, effort: Effort) -> String {
    if is_thinking {
        return "Thinking".to_string();
    }
    let word = effort_word_of(effort);
    let word = word.to_lowercase();
    format!("Thought for {duration}, {word} effort")
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn is_open_of(choice: Option<OpenChoice>, is_thinking: bool) -> bool {
    let Some(choice) = choice else {
        return is_thinking;
    };
    if choice.made_while_thinking != is_thinking {
        return is_thinking;
    }
    choice.is_open
}

pub struct ThinkingRow {
    key: Key,
    text: &'static str,
    stage: TurnStage,
    effort: Effort,
    is_active: bool,
    started_at: f64,
    thought_ended_at: Option<f64>,
}

component!(ThinkingRow);

#[allow(dead_code)]
impl ThinkingRow {
    #[track_caller]
    pub fn new(stage: TurnStage) -> Self {
        Self {
            key: Key::here(),
            text: "",
            stage,
            effort: 0,
            is_active: false,
            started_at: 0.0,
            thought_ended_at: None,
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }

    pub fn effort(mut self, effort: Effort) -> Self {
        self.effort = effort;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn started_at(mut self, started_at: f64) -> Self {
        self.started_at = started_at;
        self
    }

    pub fn thought_ended_at(mut self, thought_ended_at: Option<f64>) -> Self {
        self.thought_ended_at = thought_ended_at;
        self
    }
}

impl RenderOnce for ThinkingRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            stage,
            effort,
            is_active,
            started_at,
            thought_ended_at,
            ..
        } = self;

        let choice = use_signal(window, cx, || None::<OpenChoice>);
        let panel_id = use_id(window, cx);
        let is_thinking = stage == TurnStage::Thinking;
        let span = Timespan {
            started_at: Some(started_at),
            ended_at: thought_ended_at,
        };
        let end = thought_ended_at.unwrap_or_default();
        let elapsed = elapsed_of(span, end);
        let duration = format_duration(elapsed);
        let headline = headline_of(is_thinking, &duration, effort);
        let is_open = is_open_of(choice(), is_thinking);
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(is_open)]);
        let toggle = {
            let is_open = is_open.clone();
            let is_thinking = is_thinking.clone();
            move |_| {
                let next = OpenChoice {
                    made_while_thinking: is_thinking,
                    is_open: !is_open,
                };
                choice.set(Some(next));
            }
        };

        let fold_id = panel_id.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .rounded(theme().radius_xl)
                    .p_1p5()
                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
            )
            .child(
                html::button()
                    .look(toggle_look())
                    .aria_expanded(is_open)
                    .on_click(toggle)
                    .child(
                        BrainIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(WordRoll::new().text(headline)),
                    )
                    .when(is_thinking, |parent| {
                        parent.child(
                            LiveDuration::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .w_10()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .item(span)
                                .is_running(true),
                        )
                    })
                    .child(ChevronDownIcon::new().look(own_chevron_look)),
            )
            .child(
                Fold::new().open(is_open).id(fold_id).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_2()
                                .pt_1p5()
                                .pb_2()
                                .text_size(px(13.0))
                                .line_height(relative(1.625)),
                        )
                        .child(
                            StreamedText::new()
                                .text(text)
                                .is_streaming(is_thinking)
                                .is_active(is_active)
                                .word_ms(WORD_MS),
                        ),
                ),
            )
    }
}
