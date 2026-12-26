use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{SendIcon, UserRoundIcon, XIcon};

use crate::components::ui::avatar::{Avatar, AvatarFallback};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::parts::bubble::{Bubble, Thinking};
use super::parts::panel::{ENTER, HINT, PanelCard, WELL, use_delay, use_steps};

const QUEUE_MS: u64 = 1_300;

const REPLY_MS: u64 = 1_600;

const AHEAD: usize = 3;

const SUMMARY: [(&str, &str); 3] = [
    ("Order", "2042, one lamp"),
    ("Problem", "The base arrived cracked"),
    ("Already tried", "Photo sent, refund refused by the form"),
];

const REPLIES: [&str; 2] = [
    "I have your photo here, no need to send it again. A new base leaves today.",
    "Keep the cracked one, you do not have to send it back.",
];

const BOT_REPLY: &str = "I am back. Your order 2042 now shows a new base on its way.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Bot,
    Waiting,
    Person,
    Returned,
}

#[derive(Clone, PartialEq)]
struct Message {
    is_mine: bool,
    text: String,
}

fn message(is_mine: bool, text: &str) -> Message {
    Message {
        is_mine,
        text: text.to_string(),
    }
}

fn first_messages() -> Vec<Message> {
    vec![
        message(
            true,
            "The lamp came with a cracked base and the form refuses a refund.",
        ),
        message(
            false,
            "The form only takes parcels that were not opened, so I cannot approve this one. A person can.",
        ),
    ]
}

fn queue_line_of(ahead: usize) -> String {
    match ahead {
        0 => "You are next".to_string(),
        1 => "One person before you".to_string(),
        _ => format!("{ahead} people before you"),
    }
}

fn header_of(phase: Phase) -> (&'static str, &'static str) {
    match phase {
        Phase::Person => ("Ida Holm", "Support, a person"),
        Phase::Waiting => ("Assistant", "Looking for a person"),
        _ => ("Assistant", "Automatic replies"),
    }
}

fn reply_for(phase: Phase, answered: usize) -> &'static str {
    if phase == Phase::Person {
        return REPLIES[answered % REPLIES.len()];
    }
    "I can look up orders and answer simple questions. For the refund, ask for a person."
}

#[component]
pub fn Assistant12() -> impl IntoView {
    let phase = RwSignal::new(Phase::Bot);
    let ahead = RwSignal::new(AHEAD);
    let messages = RwSignal::new(first_messages());
    let answered = RwSignal::new(0_usize);
    let draft = RwSignal::new(String::new());
    let is_queued = RwSignal::new(false);
    let is_typing = RwSignal::new(false);
    let name = move || header_of(phase.get()).0;
    let role_line = move || header_of(phase.get()).1;
    let is_person = move || phase.get() == Phase::Person;
    let is_waiting = move || phase.get() == Phase::Waiting;
    let is_automatic = move || !is_person() && !is_waiting();
    let push = move |entry: Message| messages.update(|current| current.push(entry));

    use_steps(is_queued, QUEUE_MS, move || {
        let left = ahead.get_untracked();
        if left > 0 {
            ahead.set(left - 1);
            return;
        }
        is_queued.set(false);
        phase.set(Phase::Person);
        push(message(
            false,
            "Hello, Ida here. I read the summary, so you can skip the story.",
        ));
    });
    use_delay(is_typing, REPLY_MS, move || {
        is_typing.set(false);
        let step = phase.get_untracked();
        let text = reply_for(step, answered.get_untracked());
        if step == Phase::Person {
            answered.update(|count| *count += 1);
        }
        push(message(false, text));
    });
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let text = draft.with_untracked(|current| current.trim().to_string());
        let is_busy = is_typing.get_untracked();
        if text.is_empty() || is_busy {
            return;
        }
        push(message(true, &text));
        draft.set(String::new());
        is_typing.set(true);
    };
    let ask_person = move |_: ev::MouseEvent| {
        ahead.set(AHEAD);
        phase.set(Phase::Waiting);
        is_queued.set(true);
    };
    let leave_queue = move |_: ev::MouseEvent| {
        is_queued.set(false);
        phase.set(Phase::Bot);
    };
    let end = move |_: ev::MouseEvent| {
        is_typing.set(false);
        answered.set(0);
        phase.set(Phase::Returned);
        push(message(false, BOT_REPLY));
    };
    let change_draft = move |next: String| draft.set(next);
    let cannot_send = Signal::derive(move || {
        let is_blank = draft.with(|text| text.trim().is_empty());
        is_blank || is_typing.get()
    });
    let typing_label = Signal::derive(move || format!("{} is writing", name()));
    let message_view = move |(_, entry): (usize, Message)| {
        view! { <Bubble is_mine=entry.is_mine>{entry.text}</Bubble> }
    };
    let summary = move || {
        let rows = SUMMARY.into_iter().map(|(label, value)| {
            view! {
                <dt class="text-muted-foreground">{label}</dt>
                <dd>{value}</dd>
            }
        });
        rows.collect_view()
    };

    view! {
        <PanelCard
            class="max-w-md"
            title="Help with an order"
            note="Simulated queue and replies."
        >
            <div class="flex items-center gap-2.5">
                <Show
                    when=is_person
                    fallback=|| {
                        view! { <MeshTile seed="order-assistant" size=MeshTileSize::Sm /> }
                    }
                >
                    <Avatar seed="ida-holm" class="size-8">
                        <AvatarFallback>"IH"</AvatarFallback>
                    </Avatar>
                </Show>
                <div aria-live="polite" class="min-w-0 flex-1">
                    <p class="text-[13px] font-medium">{name}</p>
                    <p class=HINT>{role_line}</p>
                </div>
                <Show when=is_person>
                    <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=end>
                        "End this chat"
                    </Button>
                </Show>
                <Show when=is_automatic>
                    <Button
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        on_click=ask_person
                    >
                        <UserRoundIcon />
                        "Talk to a person"
                    </Button>
                </Show>
            </div>
            <div class="flex max-h-80 min-h-48 flex-col-reverse overflow-y-auto">
                <div aria-live="polite" class="flex flex-col gap-3">
                    <For
                        each=move || messages.get().into_iter().enumerate()
                        key=|(index, _)| *index
                        children=message_view
                    />
                    <Show when=move || is_typing.get()>
                        <Thinking label=typing_label />
                    </Show>
                </div>
            </div>
            <Show when=is_waiting>
                <div class=cn(&[WELL, ENTER, "flex flex-col gap-3 p-3"])>
                    <div class="flex items-center justify-between gap-2">
                        <span role="status" class="text-[13px] font-medium tabular-nums">
                            {move || queue_line_of(ahead.get())}
                        </span>
                        <Button
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Ghost
                            on_click=leave_queue
                        >
                            <XIcon />
                            "Leave the queue"
                        </Button>
                    </div>
                    <p class=HINT>"The person will read this first:"</p>
                    <dl class="grid grid-cols-[5.5rem_minmax(0,1fr)] gap-y-1 text-xs">
                        {summary}
                    </dl>
                </div>
            </Show>
            <form class="flex gap-1.5" on:submit=send>
                <Input
                    value=draft
                    attr:aria-label=move || format!("Message to {}", name())
                    attr:placeholder="Write a message"
                    on_value_change=change_draft
                />
                <Button
                    r#type="submit"
                    size=ButtonSize::Icon
                    attr:aria-label="Send message"
                    disabled=cannot_send
                    focusable_when_disabled=true
                >
                    <SendIcon />
                </Button>
            </form>
        </PanelCard>
    }
}
