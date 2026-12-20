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

use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::web_sys::{ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition};
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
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

/// Scrolls the question's row into view, once the page has drawn it open.
fn scroll_row_into_view(root: NodeRef<Div>, question_id: &str, should_reduce_motion: bool) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let anchor = anchor_of(question_id);
    let selector = format!("[id=\"{anchor}\"]");
    let found = root.query_selector(&selector).ok().flatten();
    let Some(row) = found else {
        return;
    };
    let behavior = scroll_behavior_of(should_reduce_motion);
    let options = ScrollIntoViewOptions::new();
    options.set_block(ScrollLogicalPosition::Nearest);
    options.set_behavior(behavior);
    row.scroll_into_view_with_scroll_into_view_options(&options);
}

fn question_of(
    question: &'static Question,
    visible: Memo<Vec<Hit>>,
    words: Memo<Vec<String>>,
    first_shown_id: Memo<Option<&'static str>>,
    copied_id: Memo<Option<&'static str>>,
    pressed: Signal<Option<&'static str>>,
    on_copy: Callback<&'static str>,
) -> impl IntoView + use<> {
    let id = question.id;
    let is_shown = Signal::derive(move || visible.with(|visible| is_shown_in(visible, id)));
    let hit = Signal::derive(move || visible.with(|visible| hit_in(visible, question)));
    let row_class = move || {
        let is_first_shown = first_shown_id.get() == Some(id);
        let divider = divider_of(is_first_shown);
        cn(&[ROW, divider])
    };
    let is_trigger_pressed = Signal::derive(move || is_pressed_on(pressed.get(), "trigger-", id));
    let is_copy_pressed = Signal::derive(move || is_pressed_on(pressed.get(), "copy-", id));
    let is_copied = Signal::derive(move || copied_id.get() == Some(id));
    view! {
        <Collapse is_shown=is_shown>
            <div class=row_class>
                <QuestionRow
                    hit=hit
                    words=words
                    is_trigger_pressed=is_trigger_pressed
                    is_copy_pressed=is_copy_pressed
                    is_copied=is_copied
                    on_copy=on_copy
                />
            </div>
        </Collapse>
    }
}

/// A searchable FAQ: words matched with or without their accents and marked in the questions and
/// answers, topics that count what the search leaves, a link to copy for every answer, an address
/// hash that opens the question it names, and the person to ask when nothing matches.
#[component]
pub fn Faqs03() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let take_over = session.take_over;
    let root = session.node_ref;
    let should_reduce_motion = use_prefers_reduced_motion();
    let list_id = use_id();
    let linked_from_address = use_linked_question();
    let query = Memo::new(move |_| state.with(|state| state.query.clone()));
    let topic = Memo::new(move |_| state.with(|state| state.topic));
    let words = Memo::new(move |_| query.with(|query| words_of(query)));
    let hits = Memo::new(move |_| query.with(|query| hits_of(query)));
    let counts = Memo::new(move |_| hits.with(|hits| topic_counts_of(hits)));
    let visible = Memo::new(move |_| {
        let topic = topic.get();
        hits.with(|hits| in_topic(hits, topic))
    });
    let shown_count = Memo::new(move |_| visible.with(Vec::len));
    let first_shown_id = Memo::new(move |_| visible.with(|visible| first_shown_of(visible)));
    let is_empty = Memo::new(move |_| visible.with(Vec::is_empty));
    let is_in_other_topics = Signal::derive(move || {
        let has_hits = hits.with(|hits| !hits.is_empty());
        is_empty.get() && has_hits
    });
    let topic_label = Signal::derive(move || topic_label_of(topic.get()));
    let copied_id = Memo::new(move |_| state.with(|state| state.copied_id));
    let linked_id = Memo::new(move |_| state.with(|state| state.linked_id));
    let open_ids = Signal::derive(move || state.with(|state| state.open_ids.clone()));
    let message = Signal::derive(move || {
        let line = spoken_line_of(copied_id.get(), shown_count.get(), is_empty.get());
        spoken_unless(is_autoplaying.get(), &line).to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        has_finished && !is_autoplaying.get()
    });
    let shown_value = Signal::derive(move || shown_count.get() as f64);
    let question_word = Signal::derive(move || noun_of(shown_count.get(), "question", None));
    let is_clear_pressed = Signal::derive(move || pressed.get() == Some("clear"));
    let is_clear_search_pressed = Signal::derive(move || pressed.get() == Some("clear-search"));

    use_kept_height(root);

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(id) = linked_from_address.get() else {
            return;
        };
        take_over.run(());
        act.run(FaqAction::Linked { id });
    });
    Effect::new(move |_| {
        let Some(id) = linked_id.get() else {
            return;
        };
        let is_still = should_reduce_motion.get();
        let scroll = move || scroll_row_into_view(root, id, is_still);
        let handle = request_animation_frame_with_handle(scroll).ok();
        on_cleanup(move || {
            if let Some(handle) = handle {
                handle.cancel();
            }
        });
    });
    Effect::new(move |_| {
        let copied = copied_id.get();
        if copied.is_none() {
            return;
        }
        let timer = start_timeout(move || act.run(FaqAction::CopyCleared), COPIED_MS);
        on_cleanup(move || timer.clear());
    });

    let copy_link = Callback::new(move |question_id: &'static str| {
        let link = link_of(question_id);
        spawn_local(async move {
            let has_written = write_text(&link).await;
            if !has_written {
                return;
            }
            act.run(FaqAction::Copied { id: question_id });
        });
    });
    let type_query = Callback::new(move |value: String| act.run(FaqAction::Typed { value }));
    let clear = Callback::new(move |()| act.run(FaqAction::Cleared));
    let pick_topic =
        Callback::new(move |topic: &'static str| act.run(FaqAction::TopicPicked { topic }));
    let all_topics = Callback::new(move |()| {
        let topic = ALL_TOPICS;
        act.run(FaqAction::TopicPicked { topic });
    });
    let change_open = Callback::new(move |ids: Vec<String>| act.run(FaqAction::Opened { ids }));
    let rows = move || {
        let rows = QUESTIONS.iter().map(|question| {
            question_of(
                question,
                visible,
                words,
                first_shown_id,
                copied_id,
                pressed,
                copy_link,
            )
        });
        rows.collect_view()
    };
    // Parts as `AnyView`, so the page's view type stays shallow enough to compile.
    let header = view! {
        <header class="flex flex-col gap-3">
            <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">{SECTION.title}</h2>
            <p class="text-muted-foreground max-w-xl text-base text-pretty">
                {SECTION.description}
            </p>
        </header>
    }
    .into_any();
    let controls = view! {
        <div class="flex flex-col gap-3">
            <SearchField
                query=query
                list_id=list_id.clone()
                is_clear_pressed=is_clear_pressed
                on_type=type_query
                on_clear=clear
            />
            <TopicChips topic=topic counts=counts pressed=pressed on_pick=pick_topic />
        </div>
    }
    .into_any();
    let ask = view! {
        <Collapse is_shown=is_empty>
            <div class="p-[3px]">
                <AskPerson
                    query=query
                    topic_label=topic_label
                    is_in_other_topics=is_in_other_topics
                    is_clear_pressed=is_clear_search_pressed
                    on_clear=clear
                    on_all_topics=all_topics
                />
            </div>
        </Collapse>
    }
    .into_any();
    let footer = view! {
        <div class="flex min-h-8 items-center justify-between gap-3">
            <p class="text-muted-foreground flex items-baseline gap-1 text-xs tabular-nums">
                <MotionNumber value=shown_value />
                <WordRoll text=question_word labels=question_words() />
            </p>
            <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
        </div>
    }
    .into_any();
    view! {
        <div node_ref=root class="@container min-h-[58rem]">
            <section class="px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8">
                <div class="mx-auto flex max-w-3xl flex-col gap-8">
                    {header}
                    {controls}
                    <div id=list_id class="flex flex-col gap-4">
                        <Accordion value=open_ids on_value_change=change_open>
                            {rows}
                        </Accordion>
                        {ask}
                        {footer}
                    </div>
                </div>
            </section>
            <LiveRegion message=message />
        </div>
    }
}
