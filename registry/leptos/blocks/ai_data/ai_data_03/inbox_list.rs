use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, NodeList};
use ndekoui_leptos::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};

use super::data::{CONVERSATIONS, Conversation, TOPICS, Topic, TopicId};
use super::session::{LiveById, SendStatus};

const ROW: &str = "focus-visible:ring-ring/25 flex w-full cursor-pointer items-start gap-2.5 rounded-lg px-2.5 py-2 text-start transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px]";

const ITEM: &str = "transition-opacity duration-300";

const TOPIC_DOT: &str = "size-1.5 shrink-0 rounded-full";

const ROW_SELECTOR: &str = "[data-row]";

fn row_tone_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.04]"
}

fn current_of(is_selected: bool) -> Option<&'static str> {
    if is_selected {
        return Some("true");
    }
    None
}

/// A handled row steps back where it stands. It never leaves its place in
/// the list.
fn dim_of(is_handled: bool) -> &'static str {
    if is_handled {
        return "opacity-55";
    }
    "opacity-100"
}

/// Only what is urgent wears a colour: the other topics are told apart by
/// their name.
fn topic_dot_of(topic: TopicId) -> &'static str {
    if topic == TopicId::Urgent {
        return "bg-destructive";
    }
    "bg-foreground/25"
}

fn conversations_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "conversation";
    }
    "conversations"
}

fn conversations_of(topic: TopicId) -> Vec<&'static Conversation> {
    let kept = CONVERSATIONS
        .iter()
        .filter(|conversation| conversation.topic == topic);
    kept.collect()
}

fn is_handled_in(live: &LiveById, id: &str) -> bool {
    let found = live.get(id);
    found.is_some_and(|conversation| conversation.status == SendStatus::Handled)
}

fn is_row_pressed(pressed: Option<&'static str>, id: &str) -> bool {
    let press_key = format!("row-{id}");
    pressed == Some(press_key.as_str())
}

/// Each row reads only what it shows, so a key typed in the draft of one
/// conversation draws nothing in the list.
#[component]
fn ConversationRow(
    conversation: &'static Conversation,
    #[prop(into)] is_handled: Signal<bool>,
    #[prop(into)] is_selected: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    let id = conversation.id;
    let item_class = move || cn(&[ITEM, dim_of(is_handled.get())]);
    let row_class = move || {
        let tone = row_tone_of(is_selected.get());
        let press = pressed_quiet_of(is_pressed.get());
        cn(&[ROW, tone, press])
    };
    let current = move || current_of(is_selected.get());
    let open = move |_: ev::MouseEvent| on_open.run(id);
    view! {
        <li class=item_class>
            <button type="button" data-row=id aria-current=current on:click=open class=row_class>
                <Avatar seed=conversation.customer class="mt-0.5 size-7" />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="flex items-center gap-2">
                        <span class="min-w-0 flex-1 truncate text-[13px] leading-5 font-medium">
                            {conversation.customer}
                        </span>
                        <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                            {conversation.received_ago}
                        </span>
                    </span>
                    <span class="truncate text-[13px] leading-5">{conversation.subject}</span>
                    <span class="text-muted-foreground truncate text-xs">{conversation.reason}</span>
                </span>
                <span class="flex size-[18px] shrink-0 items-center justify-center self-center">
                    <Show when=move || is_handled.get()>
                        <DrawnCheck
                            tone=DrawnCheckTone::Success
                            entrance=DrawnCheckEntrance::DrawInView
                            pace=DrawnCheckPace::Calm
                        />
                    </Show>
                </span>
                <Show when=move || is_handled.get()>
                    <span class="sr-only">"Handled"</span>
                </Show>
            </button>
        </li>
    }
}

/// One topic: its name and count, then its conversations.
fn topic_section(
    topic: &'static Topic,
    live: Signal<LiveById>,
    selected_id: Signal<&'static str>,
    pressed: Signal<Option<&'static str>>,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    let conversations = conversations_of(topic.id);
    let count = conversations.len();
    let dot_class = cn(&[TOPIC_DOT, topic_dot_of(topic.id)]);
    let counted = format!(" {}", conversations_word_of(count));
    let row = move |conversation: &'static Conversation| {
        let id = conversation.id;
        let is_handled = Memo::new(move |_| live.with(|all| is_handled_in(all, id)));
        let is_selected = Memo::new(move |_| selected_id.get() == id);
        let is_pressed = Memo::new(move |_| is_row_pressed(pressed.get(), id));
        view! {
            <ConversationRow
                conversation=conversation
                is_handled=is_handled
                is_selected=is_selected
                is_pressed=is_pressed
                on_open=on_open
            />
        }
    };
    view! {
        <section class="flex flex-col gap-0.5">
            <h2 class="text-muted-foreground flex h-6 items-center gap-2 px-2.5 text-xs font-medium">
                <span aria-hidden="true" class=dot_class></span>
                {topic.label}
                <span class="tabular-nums">
                    {count}
                    <span class="sr-only">{counted}</span>
                </span>
            </h2>
            <ul class="flex flex-col gap-px">{conversations.into_iter().map(row).collect_view()}</ul>
        </section>
    }
}

fn arrow_step_of(key: &str) -> Option<i32> {
    if key == "ArrowDown" {
        return Some(1);
    }
    if key == "ArrowUp" {
        return Some(-1);
    }
    None
}

/// The place of the focused row among `rows`, when a row has the focus.
fn index_of_active(rows: &NodeList, active: Option<Element>) -> Option<u32> {
    let active = active?;
    for index in 0..rows.length() {
        let Some(row) = rows.item(index) else {
            continue;
        };
        if row.is_same_node(Some(&active)) {
            return Some(index);
        }
    }
    None
}

/// Up and Down walk the rows across the topics, as one list. Past the
/// first or the last row the key is left to the page.
fn move_between_rows(event: ev::KeyboardEvent) {
    let key = event.key();
    let Some(step) = arrow_step_of(&key) else {
        return;
    };
    let Some(target) = event.current_target() else {
        return;
    };
    let Ok(list) = target.dyn_into::<Element>() else {
        return;
    };
    let Ok(rows) = list.query_selector_all(ROW_SELECTOR) else {
        return;
    };
    let active = document().active_element();
    let Some(index) = index_of_active(&rows, active) else {
        return;
    };
    let Some(next) = index.checked_add_signed(step) else {
        return;
    };
    let Some(row) = rows.item(next) else {
        return;
    };
    let Ok(row) = row.dyn_into::<HtmlElement>() else {
        return;
    };
    event.prevent_default();
    let _ = row.focus();
}

/// The conversations under their topic, each row with why it was sorted
/// there and a check once it is handled.
#[component]
pub fn InboxList(
    #[prop(into)] live: Signal<LiveById>,
    #[prop(into)] selected_id: Signal<&'static str>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_open: Callback<&'static str>,
) -> impl IntoView {
    let section =
        move |topic: &'static Topic| topic_section(topic, live, selected_id, pressed, on_open);
    view! {
        <nav
            aria-label="Conversations"
            on:keydown=move_between_rows
            class="flex w-full flex-col gap-4"
        >
            {TOPICS.iter().map(section).collect_view()}
        </nav>
    }
}
