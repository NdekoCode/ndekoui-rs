use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::streamed_text::StreamedInk;

use super::data::{SUGGESTIONS, SuggestionId, answer_text_of};
use super::session::AnswerId;

const WORD_MS: u32 = 38;

pub struct AskBar {
    key: Key,
    question: String,
    answer_id: Option<AnswerId>,
    is_streaming: bool,
    is_ask_pressed: bool,
    on_type: EventHandler<String>,
    on_ask: EventHandler<()>,
    on_pick: EventHandler<SuggestionId>,
}

component!(AskBar);
ndekoui_gpui::default_new!(AskBar);

#[allow(dead_code)]
impl AskBar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            question: String::new(),
            answer_id: None,
            is_streaming: false,
            is_ask_pressed: false,
            on_type: Callback::new(|_| {}),
            on_ask: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn question(mut self, question: impl Into<String>) -> Self {
        self.question = question.into();
        self
    }

    pub fn answer_id(mut self, answer_id: Option<AnswerId>) -> Self {
        self.answer_id = answer_id;
        self
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn is_ask_pressed(mut self, is_ask_pressed: bool) -> Self {
        self.is_ask_pressed = is_ask_pressed;
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_ask(mut self, on_ask: impl Fn(()) + 'static) -> Self {
        self.on_ask = Callback::new(on_ask);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(SuggestionId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for AskBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            question,
            answer_id,
            is_streaming,
            is_ask_pressed,
            on_type,
            on_ask,
            on_pick,
            ..
        } = self;

        let field_id = use_id(window, cx);
        let answer_region_id = use_id(window, cx);
        let has_answer = answer_id.is_some();
        let answer_text = answer_id.map(answer_text_of);
        let ask_look = cn([
            Look::new().h_10().flex_shrink_0(),
            pressed_solid_of(is_ask_pressed),
        ]);
        let ask = move |_: FormEvent| {
            prevent_default();
            on_ask.call(());
        };
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::Region)
            .aria_label("Ask")
            .child(control::form(
                ask,
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        div()
                            .look(Look::new().relative().min_w_0().flex_1())
                            .child(
                                html::label()
                                    .look(Look::new().sr_only())
                                    .r#for(field_id.clone())
                                    .child("Ask about your runs, tasks and spend"),
                            )
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .left_3()
                                        .top_1_2()
                                        .size_4()
                                        .translate_y(relative(-0.5)),
                                ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().h_10().rounded(theme().radius_lg).pl_9())
                                    .id(field_id.clone())
                                    .placeholder("Ask about your runs, tasks and spend")
                                    .value(question)
                                    .on_value_change(move |event| on_type.call(event)),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(ask_look)
                            .r#type("submit")
                            .size(ButtonSize::Lg)
                            .child("Ask"),
                    ),
            ))
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .role(Role::List)
                    .aria_label("Suggested questions")
                    .children(SUGGESTIONS.iter().map(|suggestion| {
                        div().id(suggestion.label).child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let on_pick = on_pick.clone();
                                    let suggestion = suggestion.clone();
                                    move |_| on_pick.call(suggestion.id)
                                })
                                .child(suggestion.label),
                        )
                    })),
            )
            .child(Fold::new().open(has_answer).id(answer_region_id).children(
                answer_text.into_iter().map(|text| {
                    div()
                        .id(text)
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.04))
                                .flex()
                                .flex_col()
                                .gap_1()
                                .rounded(theme().radius_lg)
                                .p_3(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Answer"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .max_w(rems(35.0))
                                        .text_size(px(13.0))
                                        .line_height(relative(1.625)),
                                )
                                .child(
                                    StreamedInk::new()
                                        .text(text)
                                        .is_streaming(is_streaming)
                                        .word_ms(WORD_MS),
                                ),
                        )
                }),
            ))
    }
}
