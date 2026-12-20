use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowUpIcon, MessageCircleIcon};

use crate::components::lib::agent_run::CallStatus;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::words::words_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::streamed_text::{StreamedWords, shown_count_of, use_revealed_count};

use super::chat_session::{Phase, WORD_MS, is_answering};
use super::data::{ASSISTANT_NAME, ExchangeId, PERSON_NAME, SUGGESTIONS, ToolLine, exchange_of};

const FIELD_SHELL: &str = "bg-card hairline-ring ring-foreground/12 rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.05)] dark:bg-foreground/[0.04] dark:ring-foreground/15";

const FIELD_LAYOUT: &str = "has-[textarea:focus-visible]:ring-ring/25 flex items-end gap-2 p-2 transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const TOOL_ROW: &str =
    "bg-foreground/[0.04] flex h-9 items-center gap-2 rounded-lg ps-1 pe-2.5 text-xs";

const TOOL_ARRIVAL: &str = "transition-[opacity] duration-300 ease-(--ease-out-strong) starting:opacity-0 motion-safe:starting:translate-y-1";

const TEXTAREA: &str = "placeholder:text-muted-foreground/75 min-h-12 flex-1 resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]";

fn status_word_of(phase: Phase) -> Option<&'static str> {
    if phase == Phase::Thinking {
        return Some("Thinking");
    }
    if phase == Phase::Reading {
        return Some("Reading your apps");
    }
    None
}

fn tool_status_of(index: usize, tools_shown: usize) -> CallStatus {
    if index < tools_shown {
        return CallStatus::Done;
    }
    CallStatus::Running
}

/// While the apps are read, the tools shown so far and the one at work.
fn shown_tool_count_of(phase: Phase, tools_shown: usize, tool_count: usize) -> usize {
    if phase != Phase::Reading {
        return tool_count;
    }
    let with_running = tools_shown + 1;
    with_running.min(tool_count)
}

#[component]
pub fn EmptyThread() -> impl IntoView {
    view! {
        <div class="text-muted-foreground m-auto flex flex-col items-center gap-3 p-6 text-center text-[13px]">
            <span class="keycap-3d flex size-9 items-center justify-center rounded-lg">
                <MessageCircleIcon />
            </span>
            <p class="max-w-56 text-pretty">"Ask about your calendar, your mail or your notes"</p>
        </div>
    }
}

#[component]
pub fn PersonMessage(text: String) -> impl IntoView {
    view! {
        <div class="flex items-end justify-end gap-2">
            <p class="bg-foreground/[0.06] max-w-[85%] rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed text-pretty">
                {text}
            </p>
            <Avatar
                class="size-7 shrink-0"
                seed=PERSON_NAME
                attr:role="img"
                attr:aria-label=PERSON_NAME
            />
        </div>
    }
}

#[component]
fn StatusLine(word: Signal<String>) -> impl IntoView {
    view! {
        <p class="text-muted-foreground flex h-6 items-center gap-2 text-[13px]">
            <span aria-hidden="true" class="bg-primary size-1.5 animate-pulse rounded-full"></span>
            <Swap swap_key=word>{move || word.get()}</Swap>
        </p>
    }
}

#[component]
fn ToolRow(tool: &'static ToolLine, status: Signal<CallStatus>) -> impl IntoView {
    let classes = cn(&[TOOL_ROW, TOOL_ARRIVAL]);

    view! {
        <li class=classes>
            <BrandTile brand=tool.brand size=BrandTileSize::Lg />
            <span class="min-w-0 flex-1 truncate">{tool.label}</span>
            <CallStatusMark status=status />
        </li>
    }
}

#[component]
fn ToolList(
    tools: &'static [ToolLine],
    tools_shown: Signal<usize>,
    phase: Signal<Phase>,
) -> impl IntoView {
    let shown_indexes = move || {
        let count = shown_tool_count_of(phase.get(), tools_shown.get(), tools.len());
        (0..count).collect::<Vec<_>>()
    };

    view! {
        <ul aria-label="Apps read" class="flex flex-col gap-1.5">
            <For each=shown_indexes key=|index| *index let:index>
                <ToolRow
                    tool=&tools[index]
                    status=Signal::derive(move || tool_status_of(index, tools_shown.get()))
                />
            </For>
        </ul>
    }
}

#[component]
fn Answer(text: &'static str, phase: Signal<Phase>, is_active: Signal<bool>) -> impl IntoView {
    let words = words_of(text);
    let total = words.len();
    let is_streaming = Signal::derive(move || phase.get() == Phase::Streaming);
    let is_running = Signal::derive(move || {
        let streaming = is_streaming.get();
        streaming && is_active.get()
    });
    let count = use_revealed_count(
        Signal::stored(total),
        is_running,
        Signal::stored(WORD_MS),
        1,
    );
    let shown = Signal::derive(move || shown_count_of(is_streaming.get(), count.get(), total));

    view! {
        <p class="text-sm leading-relaxed text-pretty">
            <StreamedWords words=words shown=shown is_streaming=is_streaming />
        </p>
    }
}

fn has_answer_in(phase: Phase) -> bool {
    let is_streaming = phase == Phase::Streaming;
    let is_done = phase == Phase::Done;
    is_streaming || is_done
}

#[component]
pub fn AssistantTurn(
    exchange_id: ExchangeId,
    phase: Signal<Phase>,
    tools_shown: Signal<usize>,
    is_active: Signal<bool>,
) -> impl IntoView {
    let exchange = exchange_of(exchange_id);
    let has_status_word = move || status_word_of(phase.get()).is_some();
    let status_word = Signal::derive(move || {
        let word = status_word_of(phase.get());
        word.unwrap_or_default().to_string()
    });
    let has_tools = !exchange.tools.is_empty();
    let tool_list = has_tools.then(|| {
        view! { <ToolList tools=exchange.tools tools_shown=tools_shown phase=phase /> }
    });
    let has_answer = move || has_answer_in(phase.get());

    view! {
        <div class="flex items-start gap-2.5">
            <MeshTile seed=ASSISTANT_NAME size=MeshTileSize::Lg class="mt-0.5" />
            <div class="flex min-w-0 flex-1 flex-col gap-2">
                <p class="text-xs font-medium">{ASSISTANT_NAME}</p>
                <Show when=has_status_word>
                    <StatusLine word=status_word />
                </Show>
                {tool_list}
                <Show when=has_answer>
                    <Answer text=exchange.answer phase=phase is_active=is_active />
                </Show>
            </div>
        </div>
    }
}

#[component]
pub fn Suggestions(phase: Signal<Phase>, on_ask: Callback<ExchangeId>) -> impl IntoView {
    let is_busy = Signal::derive(move || is_answering(phase.get()));
    let chips = move || {
        let chips = SUGGESTIONS.iter().map(move |suggestion| {
            let exchange_id = suggestion.exchange_id;
            view! {
                <li>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        disabled=is_busy
                        focusable_when_disabled=true
                        on_click=move |_| on_ask.run(exchange_id)
                        class="h-7 text-xs"
                    >
                        {suggestion.label}
                    </Button>
                </li>
            }
        });
        chips.collect_view()
    };

    view! {
        <ul aria-label="Questions to try" class="flex flex-wrap gap-1.5">
            {chips}
        </ul>
    }
}

fn is_send_key(event: &ev::KeyboardEvent) -> bool {
    let is_enter = event.key() == "Enter";
    let is_new_line = event.shift_key();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

#[component]
pub fn Composer(
    draft: Signal<String>,
    can_send: Signal<bool>,
    is_demonstrating: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
    on_draft_change: Callback<String>,
    on_send: Callback<()>,
) -> impl IntoView {
    let handle_keys = move |event: ev::KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        if can_send.get_untracked() {
            on_send.run(());
        }
    };
    let change = move |event: ev::Event| {
        let text = event_target_value(&event);
        on_draft_change.run(text);
    };
    let cannot_send = Signal::derive(move || !can_send.get());
    let send_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("send");
        pressed_solid_of(is_pressed).to_string()
    });
    let classes = cn(&[FIELD_SHELL, FIELD_LAYOUT]);

    view! {
        <div class=classes>
            <textarea
                prop:value=move || draft.get()
                rows="2"
                readonly=move || is_demonstrating.get()
                aria-label="Message to Murmura"
                placeholder="Ask about your day"
                on:input=change
                on:keydown=handle_keys
                class=TEXTAREA
            ></textarea>
            <Button
                r#type="button"
                size=ButtonSize::Icon
                attr:aria-label="Send the message"
                disabled=cannot_send
                on_click=move |_| on_send.run(())
                class=send_class
            >
                <ArrowUpIcon />
            </Button>
        </div>
    }
}
