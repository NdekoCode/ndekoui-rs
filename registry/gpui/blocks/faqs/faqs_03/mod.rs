pub mod ask_person;
pub mod collapse;
pub mod data;
pub mod hash;
pub mod marked_text;
pub mod question_row;
pub mod search;
pub mod search_field;
pub mod session;
pub mod topic_chips;

use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::words::{count_of, noun_of};
use crate::components::ui::accordion::Accordion;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::ask_person::AskPerson;
use self::collapse::Collapse;
use self::data::{ALL_TOPICS, PERSON, QUESTIONS, Question, SECTION, TOPICS};
use self::hash::{anchor_of, link_of, use_linked_question};
use self::question_row::QuestionRow;
use self::search::{Hit, hits_of, in_topic, topic_counts_of, words_of};
use self::search_field::SearchField;
use self::session::{
    COPIED_MS, FaqAction, LOOP_AFTER_MS, initial, is_pressed_on, reducer, resting, script,
};
use self::topic_chips::TopicChips;

const QUESTION_WORDS: [&str; 2] = ["question", "questions"];

fn row_look() -> Look {
    Look::new().px(px(3.0)).py(px(3.0))
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

fn spoken_line_of(copied_id: Option<&'static str>, shown: usize, is_empty: bool) -> String {
    if copied_id.is_some() {
        return "Link copied".to_string();
    }
    if is_empty {
        let first_name = PERSON.first_name;
        return format!("No question matches. {first_name} can answer by email.");
    }
    let count = count_of(shown, "question", None);
    format!("{count} shown")
}

fn divider_of(is_first_shown: bool) -> Look {
    if is_first_shown {
        return Look::new();
    }
    Look::new().hairline_t().border_color(theme().border)
}

fn row_look_of(is_first_shown: bool) -> Look {
    let divider = divider_of(is_first_shown);
    cn([row_look(), divider])
}

fn topic_label_of(topic: &str) -> &'static str {
    let found = TOPICS.iter().find(|candidate| candidate.id == topic);
    let label = found.map(|topic| topic.label);
    label.unwrap_or("this topic")
}

fn question_words() -> Vec<String> {
    let words = QUESTION_WORDS.iter().map(|word| word.to_string());
    words.collect()
}

fn is_shown_in(visible: &[Hit], question_id: &str) -> bool {
    visible.iter().any(|hit| hit.question.id == question_id)
}

fn first_shown_of(visible: &[Hit]) -> Option<&'static str> {
    let first = visible.first();
    first.map(|hit| hit.question.id)
}

fn hit_in(visible: &[Hit], question: &'static Question) -> Hit {
    let found = visible.iter().find(|hit| hit.question.id == question.id);
    let missing = Hit {
        question,
        in_question: false,
        in_answer: false,
    };
    found.copied().unwrap_or(missing)
}

fn scroll_row_into_view(question_id: &str, should_reduce_motion: bool) {
    let anchor = anchor_of(question_id);
    let behavior = scroll_behavior_of(should_reduce_motion);
    scroll_row_into_view_script(&anchor, behavior);
}

pub struct Faqs03 {
    key: Key,
}

component!(Faqs03);
ndekoui_gpui::default_new!(Faqs03);

#[allow(dead_code)]
impl Faqs03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Faqs03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let kept = use_kept_height(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let list_id = use_id(window, cx);
        let linked_from_address = use_linked_question(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let words = words_of(&state.query);
        let hits = hits_of(&state.query);
        let counts = topic_counts_of(&hits);
        let visible = in_topic(&hits, state.topic);
        let first_shown_id = first_shown_of(&visible);
        let is_empty = visible.is_empty();
        let has_hits = !hits.is_empty();
        let is_in_other_topics = is_empty && has_hits;
        let topic_label = topic_label_of(state.topic);
        let copied_id = state.copied_id;
        let shown_line = spoken_line_of(copied_id, visible.len(), is_empty);
        let message = spoken_unless(is_autoplaying, &shown_line).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let shown_value = visible.len() as f64;
        let question_word = noun_of(visible.len(), "question", None);
        let is_clear_pressed = pressed == Some("clear");
        let is_clear_search_pressed = pressed == Some("clear-search");
        let copied_memo = use_memo(window, cx, {
            let session = session.clone();
            move || session.state().copied_id
        });
        use_reactive_effect(window, cx, (linked_from_address,), {
            let session = session.clone();
            move |(linked,)| {
                let Some(id) = linked else {
                    return;
                };
                session.take_over();
                session.act(FaqAction::Linked { id });
            }
        });
        let is_still = should_reduce_motion();
        use_reactive_effect(
            window,
            cx,
            (state.linked_id, is_still),
            move |(linked_id, is_still)| {
                let Some(linked_id) = linked_id else {
                    return;
                };
                scroll_row_into_view(linked_id, is_still);
            },
        );
        use_cleanup_effect(window, cx, {
            let session = session.clone();
            move || {
                let copied = copied_memo();
                if copied.is_none() {
                    return;
                }
                let timer = start_timeout(
                    {
                        let session = session.clone();
                        move || session.act(FaqAction::CopyCleared)
                    },
                    COPIED_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });

        let copy_link = {
            let session = session.clone();
            move |question_id: &'static str| {
                spawn({
                    let session = session.clone();
                    async move {
                        let Some(link) = link_of(question_id).await else {
                            return;
                        };
                        let has_written = write_text(link).await;
                        if !has_written {
                            return;
                        }
                        session.act(FaqAction::Copied { id: question_id });
                    }
                });
            }
        };

        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new().container().min_h(rems(58.0)),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(48.0))
                                    .flex_col()
                                    .gap_8(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance()
                                                    .at_container(px(672.0), |look| {
                                                        look.text_3xl().line_height(rems(2.25))
                                                    }),
                                            )
                                            .child(SECTION.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .max_w(rems(36.0))
                                                    .text_base()
                                                    .line_height(rems(1.5)),
                                            )
                                            .child(SECTION.description),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_3())
                                    .child(
                                        SearchField::new()
                                            .query(state.query.clone())
                                            .list_id(list_id.clone())
                                            .is_clear_pressed(is_clear_pressed)
                                            .on_type({
                                                let session = session.clone();
                                                move |value: String| {
                                                    session.act(FaqAction::Typed { value })
                                                }
                                            })
                                            .on_clear({
                                                let session = session.clone();
                                                move |_| session.act(FaqAction::Cleared)
                                            }),
                                    )
                                    .child(
                                        TopicChips::new(counts)
                                            .topic(state.topic)
                                            .when_some(pressed, |parent, pressed| {
                                                parent.pressed(pressed)
                                            })
                                            .on_pick({
                                                let session = session.clone();
                                                move |topic: &'static str| {
                                                    session.act(FaqAction::TopicPicked { topic })
                                                }
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(page::name_place(list_id))
                                    .child(
                                        Accordion::new()
                                            .value(state.open_ids.clone())
                                            .on_value_change({
                                                let session = session.clone();
                                                move |ids: Vec<String>| {
                                                    session.act(FaqAction::Opened { ids })
                                                }
                                            })
                                            .children(QUESTIONS.iter().map(|question| {
                                                Collapse::new()
                                                    .key(question.id)
                                                    .is_shown(is_shown_in(&visible, question.id))
                                                    .child(
                                                        div()
                                                            .look(row_look_of(
                                                                first_shown_id == Some(question.id),
                                                            ))
                                                            .child(
                                                                QuestionRow::new(
                                                                    hit_in(&visible, question),
                                                                    words.clone(),
                                                                )
                                                                .is_trigger_pressed(is_pressed_on(
                                                                    pressed,
                                                                    "trigger-",
                                                                    question.id,
                                                                ))
                                                                .is_copy_pressed(is_pressed_on(
                                                                    pressed,
                                                                    "copy-",
                                                                    question.id,
                                                                ))
                                                                .is_copied(
                                                                    copied_id == Some(question.id),
                                                                )
                                                                .on_copy(copy_link),
                                                            ),
                                                    )
                                            })),
                                    )
                                    .child(
                                        Collapse::new().is_shown(is_empty).child(
                                            div().look(Look::new().p(px(3.0))).child(
                                                AskPerson::new()
                                                    .query(state.query.clone())
                                                    .topic_label(topic_label)
                                                    .is_in_other_topics(is_in_other_topics)
                                                    .is_clear_pressed(is_clear_search_pressed)
                                                    .on_clear({
                                                        let session = session.clone();
                                                        move |_| session.act(FaqAction::Cleared)
                                                    })
                                                    .on_all_topics({
                                                        let session = session.clone();
                                                        move |_| {
                                                            session.act(FaqAction::TopicPicked {
                                                                topic: ALL_TOPICS,
                                                            })
                                                        }
                                                    }),
                                            ),
                                        ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_h_8()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap_3(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .items_baseline()
                                                            .gap_1()
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .tabular(),
                                                    )
                                                    .child(MotionNumber::new().value(shown_value))
                                                    .child(
                                                        WordRoll::new()
                                                            .text(question_word)
                                                            .labels(question_words()),
                                                    ),
                                            )
                                            .child(
                                                ReplayButton::new()
                                                    .is_shown(can_replay)
                                                    .on_replay({
                                                        let session = session.clone();
                                                        move |_| session.restart()
                                                    })
                                                    .label("Replay"),
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(session.probe())
            .child(kept.probe())
    }
}

fn scroll_row_into_view_script(anchor: &str, _: &str) {
    page::reveal_id(anchor);
}
