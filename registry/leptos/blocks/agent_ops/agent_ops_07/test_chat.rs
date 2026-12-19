use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowUpIcon, BotIcon, CheckIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::input::Input;
use crate::components::ui::streamed_text::{StreamedWords, use_revealed_count};

use super::session::{ChatTurn, TurnRole};

const WORD_MS: u32 = 48;

const LIST: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex h-72 flex-col overflow-y-auto rounded-xl p-3";

const PERSON_BUBBLE: &str = "bg-foreground/[0.06] max-w-[85%] rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed";

const TOOL_LINE: &str = "text-muted-foreground flex items-center gap-1.5 text-xs transition-opacity duration-300 starting:opacity-0";

const AGENT_TILE: &str = "gem-plate inline-flex size-6 shrink-0 items-center justify-center rounded-md [--gem:var(--primary)]";

fn words_of(text: &str) -> Vec<String> {
    let words = text.split(' ').map(String::from);
    words.collect()
}

/// Only this text changes while the reply streams, word by word.
#[component]
fn StreamedReply(text: String, #[prop(into)] is_active: Signal<bool>) -> impl IntoView {
    let words = words_of(&text);
    let total = words.len();
    let count = use_revealed_count(Signal::stored(total), is_active, Signal::stored(WORD_MS), 1);

    view! {
        <p class="text-sm leading-relaxed">
            <span class="sr-only">{text}</span>
            <span aria-hidden="true">
                <StreamedWords words=words shown=count keeps_place=false />
            </span>
        </p>
    }
}

#[component]
fn AgentTile() -> impl IntoView {
    view! {
        <span aria-hidden="true" class=AGENT_TILE>
            <BotIcon class="size-3.5" />
        </span>
    }
}

#[component]
fn TurnRow(
    turn: ChatTurn,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] should_stream: Signal<bool>,
) -> impl IntoView {
    if turn.role == TurnRole::Person {
        return view! {
            <li class="flex justify-end">
                <p class=PERSON_BUBBLE>{turn.text}</p>
            </li>
        }
        .into_any();
    }
    let text = StoredValue::new(turn.text);
    let tool = turn.tool.map(|tool| {
        view! {
            <p class=TOOL_LINE>
                <CheckIcon class="text-success-foreground size-3.5 shrink-0" />
                {tool}
            </p>
        }
    });
    let is_streamed = move || should_stream.get();
    let plain_reply = move || {
        view! { <p class="text-sm leading-relaxed">{text.get_value()}</p> }
    };

    view! {
        <li class="flex items-start gap-2.5">
            <AgentTile />
            <div class="flex min-w-0 flex-1 flex-col gap-1.5">
                {tool}
                <Show when=is_streamed fallback=plain_reply>
                    <StreamedReply text=text.get_value() is_active=is_active />
                </Show>
            </div>
        </li>
    }
    .into_any()
}

/// The replies are canned: nothing is sent to a model.
#[component]
pub fn TestChat(
    #[prop(into)] agent_name: Signal<String>,
    #[prop(into)] turns: Signal<Vec<ChatTurn>>,
    #[prop(into)] draft: Signal<String>,
    #[prop(into)] is_answering: Signal<bool>,
    /// False while the block is off screen: the reply stops streaming until
    /// it is back.
    #[prop(into)]
    is_active: Signal<bool>,
    #[prop(into)] should_reduce_motion: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_draft_change: Callback<String>,
    on_send: Callback<()>,
) -> impl IntoView {
    let field_id = use_id();
    let label_for = field_id.clone();
    let list = NodeRef::<Div>::new();
    let turn_count = Memo::new(move |_| turns.with(Vec::len));
    let is_empty = move || turn_count.get() == 0;
    let is_thinking = move || is_answering.get();
    let can_send = Signal::derive(move || {
        let has_text = draft.with(|draft| !draft.trim().is_empty());
        has_text && !is_answering.get()
    });
    let cannot_send = Signal::derive(move || !can_send.get());
    let should_stream = Signal::derive(move || !should_reduce_motion.get());
    let send_class = Signal::derive(move || {
        let is_send_pressed = pressed.get() == Some("send");
        cn(&["shrink-0", pressed_solid_of(is_send_pressed)])
    });
    let thinking_line = move || format!("{} is thinking", agent_name.get());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        turn_count.track();
        is_answering.track();
        let Some(area) = list.get() else {
            return;
        };
        let height = area.scroll_height();
        area.set_scroll_top(height);
    });
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_send.run(());
    };

    view! {
        <div class="flex flex-col gap-3">
            <div node_ref=list class=LIST>
                <Show when=is_empty>
                    <p class="text-muted-foreground m-auto max-w-xs text-center text-[13px]">
                        "Ask what a customer would ask. The replies are canned for this demo: nothing is sent to a model."
                    </p>
                </Show>
                <ul aria-label="Test conversation" class="flex flex-col gap-3">
                    <For each=move || turns.get() key=|turn| turn.id let:turn>
                        <TurnRow turn=turn is_active=is_active should_stream=should_stream />
                    </For>
                </ul>
                <Show when=is_thinking>
                    <p class="text-muted-foreground flex items-center gap-2 pt-3 text-xs">
                        <span
                            aria-hidden="true"
                            class="bg-primary size-1.5 animate-pulse rounded-full"
                        ></span>
                        {thinking_line}
                    </p>
                </Show>
            </div>
            <form on:submit=submit class="flex items-center gap-2">
                <label for=label_for class="sr-only">
                    "Message to test the agent"
                </label>
                <Input
                    id=field_id
                    attr:autocomplete="off"
                    attr:placeholder="Ask as a customer"
                    value=draft
                    on_value_change=on_draft_change
                />
                <Button
                    r#type="submit"
                    size=ButtonSize::Icon
                    attr:aria-label="Send the message"
                    disabled=cannot_send
                    class=send_class
                >
                    <ArrowUpIcon />
                </Button>
            </form>
        </div>
    }
}
