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

use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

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

const ROW: &str = "px-[3px] py-[3px]";

/// Scrolls the question's row into view on the next frame, once the page has drawn it open: the
/// block's autoplay mark, the row's anchor and the behaviour.
const SCROLL_ROW_INTO_VIEW: &str = r#"
const [mark, anchor, behavior] = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  const row = root?.querySelector(`[id="${anchor}"]`);
  row?.scrollIntoView({ block: "nearest", behavior });
});
"#;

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

fn divider_of(is_first_shown: bool) -> &'static str {
    if is_first_shown {
        return "";
    }
    "hairline-t border-border"
}

fn row_class_of(is_first_shown: bool) -> String {
    let divider = divider_of(is_first_shown);
    cn(&[ROW, divider])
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

/// The question's hit while the list shows it, else a hit that matches nothing.
fn hit_in(visible: &[Hit], question: &'static Question) -> Hit {
    let found = visible.iter().find(|hit| hit.question.id == question.id);
    let missing = Hit {
        question,
        in_question: false,
        in_answer: false,
    };
    found.copied().unwrap_or(missing)
}

/// Scrolls the question's row into view through a script, since Dioxus desktop and mobile run
/// Rust outside the webview.
fn scroll_row_into_view(mark: String, question_id: &str, should_reduce_motion: bool) {
    let anchor = anchor_of(question_id);
    let behavior = scroll_behavior_of(should_reduce_motion);
    let script = document::eval(SCROLL_ROW_INTO_VIEW);
    let _ = script.send((mark, anchor, behavior));
}

/// A searchable FAQ: words matched with or without their accents and marked in the questions and
/// answers, topics that count what the search leaves, a link to copy for every answer, an address
/// hash that opens the question it names, and the person to ask when nothing matches.
#[component]
pub fn Faqs03() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let kept = use_kept_height();
    let should_reduce_motion = use_prefers_reduced_motion();
    let list_id = use_id();
    let linked_from_address = use_linked_question();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let mark = session.mark();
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
    let copied_memo = use_memo(move || session.state().copied_id);

    // Effects run once the page has the render, and never on the server.
    let follow_link = use_reactive((&linked_from_address,), move |(linked,)| {
        let Some(id) = linked else {
            return;
        };
        session.take_over();
        session.act(FaqAction::Linked { id });
    });
    use_effect(follow_link);
    let is_still = should_reduce_motion();
    let scroll = use_reactive(
        (&state.linked_id, &is_still, &mark),
        move |(linked_id, is_still, mark)| {
            let Some(linked_id) = linked_id else {
                return;
            };
            let Some(mark) = mark else {
                return;
            };
            scroll_row_into_view(mark, linked_id, is_still);
        },
    );
    use_effect(scroll);
    use_cleanup_effect(move || {
        let copied = copied_memo();
        if copied.is_none() {
            return;
        }
        let timer = start_timeout(move || session.act(FaqAction::CopyCleared), COPIED_MS);
        on_cleanup(move || timer.clear());
    });

    let copy_link = move |question_id: &'static str| {
        spawn(async move {
            let Some(link) = link_of(question_id).await else {
                return;
            };
            let has_written = write_text(link).await;
            if !has_written {
                return;
            }
            session.act(FaqAction::Copied { id: question_id });
        });
    };

    rsx! {
        div {
            "data-ndekoui-autoplay": mark,
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "@container min-h-[58rem]",
            section { class: "px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8",
                div { class: "mx-auto flex max-w-3xl flex-col gap-8",
                    header { class: "flex flex-col gap-3",
                        h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                            "{SECTION.title}"
                        }
                        p { class: "text-muted-foreground max-w-xl text-base text-pretty",
                            "{SECTION.description}"
                        }
                    }
                    div { class: "flex flex-col gap-3",
                        SearchField {
                            query: state.query.clone(),
                            list_id: list_id.clone(),
                            is_clear_pressed,
                            on_type: move |value: String| session.act(FaqAction::Typed { value }),
                            on_clear: move |_| session.act(FaqAction::Cleared),
                        }
                        TopicChips {
                            topic: state.topic,
                            counts,
                            pressed,
                            on_pick: move |topic: &'static str| session.act(FaqAction::TopicPicked { topic }),
                        }
                    }
                    div { id: "{list_id}", class: "flex flex-col gap-4",
                        Accordion {
                            value: state.open_ids.clone(),
                            on_value_change: move |ids: Vec<String>| session.act(FaqAction::Opened { ids }),
                            for question in QUESTIONS.iter() {
                                Collapse {
                                    key: "{question.id}",
                                    is_shown: is_shown_in(&visible, question.id),
                                    div { class: row_class_of(first_shown_id == Some(question.id)),
                                        QuestionRow {
                                            hit: hit_in(&visible, question),
                                            words: words.clone(),
                                            is_trigger_pressed: is_pressed_on(pressed, "trigger-", question.id),
                                            is_copy_pressed: is_pressed_on(pressed, "copy-", question.id),
                                            is_copied: copied_id == Some(question.id),
                                            on_copy: copy_link,
                                        }
                                    }
                                }
                            }
                        }
                        Collapse { is_shown: is_empty,
                            div { class: "p-[3px]",
                                AskPerson {
                                    query: state.query.clone(),
                                    topic_label,
                                    is_in_other_topics,
                                    is_clear_pressed: is_clear_search_pressed,
                                    on_clear: move |_| session.act(FaqAction::Cleared),
                                    on_all_topics: move |_| {
                                        session
                                            .act(FaqAction::TopicPicked {
                                                topic: ALL_TOPICS,
                                            })
                                    },
                                }
                            }
                        }
                        div { class: "flex min-h-8 items-center justify-between gap-3",
                            p { class: "text-muted-foreground flex items-baseline gap-1 text-xs tabular-nums",
                                MotionNumber { value: shown_value }
                                WordRoll {
                                    text: question_word,
                                    labels: question_words(),
                                }
                            }
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: move |_| session.restart(),
                                label: "Replay",
                            }
                        }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
