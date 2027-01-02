use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};

use super::data::PERSON;

fn heading_of(query: &str, topic_label: &str, is_in_other_topics: bool) -> String {
    if is_in_other_topics {
        return format!("Nothing in {topic_label} matches “{query}”");
    }
    format!("Nothing matches “{query}”")
}

pub struct AskPerson {
    key: Key,
    query: String,
    topic_label: &'static str,
    is_in_other_topics: bool,
    is_clear_pressed: bool,
    on_clear: EventHandler<()>,
    on_all_topics: EventHandler<()>,
}

component!(AskPerson);
ndekoui_gpui::default_new!(AskPerson);

#[allow(dead_code)]
impl AskPerson {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            query: String::new(),
            topic_label: "",
            is_in_other_topics: false,
            is_clear_pressed: false,
            on_clear: Callback::new(|_| {}),
            on_all_topics: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn topic_label(mut self, topic_label: &'static str) -> Self {
        self.topic_label = topic_label;
        self
    }

    pub fn is_in_other_topics(mut self, is_in_other_topics: bool) -> Self {
        self.is_in_other_topics = is_in_other_topics;
        self
    }

    pub fn is_clear_pressed(mut self, is_clear_pressed: bool) -> Self {
        self.is_clear_pressed = is_clear_pressed;
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }

    pub fn on_all_topics(mut self, on_all_topics: impl Fn(()) + 'static) -> Self {
        self.on_all_topics = Callback::new(on_all_topics);
        self
    }
}

impl RenderOnce for AskPerson {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            query,
            topic_label,
            is_in_other_topics,
            is_clear_pressed,
            on_clear,
            on_all_topics,
            ..
        } = self;

        let heading = heading_of(&query, topic_label, is_in_other_topics);
        let clear_look = pressed_quiet_of(is_clear_pressed);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .at_container(px(448.0), |look| look.flex_row().items_center().p_5()),
            )
            .child(Avatar::new().look(Look::new().size_10()).seed(PERSON.name))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(heading),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(format!(
                                "{}, {}, answers by email within a day.",
                                PERSON.name, PERSON.role
                            )),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_2())
                    .child(
                        Button::new()
                            .href(PERSON.href)
                            .child(format!("Ask {}", PERSON.first_name)),
                    )
                    .when(is_in_other_topics, |parent| {
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| on_all_topics.call(()))
                                .child("Search all topics"),
                        )
                    })
                    .child(
                        Button::new()
                            .look(clear_look)
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| on_clear.call(()))
                            .child("Clear search"),
                    ),
            )
    }
}
