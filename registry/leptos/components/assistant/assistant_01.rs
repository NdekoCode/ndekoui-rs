use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::icons::{MessageCircleIcon, MinusIcon, SendIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::page_moves::focus_on;

use super::parts::bubble::{Bubble, Thinking};

use super::parts::panel::{use_delay, use_focus_on_mount};

const REPLY_MS: u64 = 1_500;

const STAGE: &str = "bg-background hairline-ring ring-border relative h-[30rem] w-full min-w-0 max-w-3xl overflow-hidden rounded-xl";

const PANEL: &str = "surface-raised absolute right-3 bottom-3 left-3 flex h-96 origin-bottom-right flex-col overflow-hidden rounded-xl transition-[opacity,scale,translate] duration-200 ease-(--ease-out-strong) motion-reduce:transition-opacity sm:left-auto sm:w-80";

const LAUNCHER: &str = "absolute right-4 bottom-4 transition-[opacity,scale] duration-200 ease-(--ease-out-strong) motion-reduce:transition-opacity";

const REPLIES: [&str; 3] = [
    "The invoice for June went out on the third. It is still open.",
    "I can write a reminder. You read it before it leaves.",
    "Two other invoices are due this week. Both are under the usual amount.",
];

#[derive(Clone, PartialEq)]
struct Message {
    is_mine: bool,
    text: String,
}

fn first_messages() -> Vec<Message> {
    vec![Message {
        is_mine: false,
        text: "Ask me about anything on this page. You can fold me away while I work.".to_string(),
    }]
}

fn next_reply(messages: &[Message]) -> &'static str {
    let asked = messages.iter().filter(|message| message.is_mine).count();
    let position = asked.saturating_sub(1);
    REPLIES[position % REPLIES.len()]
}

fn panel_class_of(is_open: bool) -> String {
    if is_open {
        return PANEL.to_string();
    }
    cn(&[
        PANEL,
        "pointer-events-none translate-y-2 scale-95 opacity-0 motion-reduce:translate-y-0 motion-reduce:scale-100",
    ])
}

fn launcher_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[LAUNCHER, "pointer-events-none scale-90 opacity-0"]);
    }
    LAUNCHER.to_string()
}

fn launcher_label_of(unread: usize, is_thinking: bool) -> String {
    if unread > 0 {
        return count_of(unread, "new reply", Some("new replies"));
    }
    if is_thinking {
        return "Writing a reply".to_string();
    }
    "Ask about this page".to_string()
}

const ROWS: [(&str, &str, &str); 5] = [
    ("Halden Prints", "Due 3 July", "$420"),
    ("Oak and Pine", "Due 5 July", "$96"),
    ("Studio Fjord", "Paid", "$310"),
    ("Nordlys Paper", "Due 9 July", "$184"),
    ("Mill Street Cafe", "Paid", "$75"),
];

fn message_view((_, message): (usize, Message)) -> impl IntoView {
    view! { <Bubble is_mine=message.is_mine>{message.text}</Bubble> }
}

#[component]
pub fn Assistant01() -> impl IntoView {
    let is_open = RwSignal::new(true);
    let messages = RwSignal::new(first_messages());
    let draft = RwSignal::new(String::new());
    let is_thinking = RwSignal::new(false);
    let unread = RwSignal::new(0_usize);
    let field = use_focus_on_mount();
    let launcher = RwSignal::new(use_id());

    use_delay(is_thinking, REPLY_MS, move || {
        let text = messages.with_untracked(|current| next_reply(current).to_string());
        messages.update(|current| {
            current.push(Message {
                is_mine: false,
                text,
            });
        });
        is_thinking.set(false);
        if !is_open.get_untracked() {
            unread.update(|count| *count += 1);
        }
    });

    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let text = draft.with_untracked(|current| current.trim().to_string());
        let is_busy = is_thinking.get_untracked();
        if text.is_empty() || is_busy {
            return;
        }
        messages.update(|current| {
            current.push(Message {
                is_mine: true,
                text,
            });
        });
        draft.set(String::new());
        is_thinking.set(true);
    };
    let show = move |_: ev::MouseEvent| {
        unread.set(0);
        is_open.set(true);
    };
    let hide = move || {
        is_open.set(false);
        focus_on(&launcher.read_untracked());
    };
    let fold = move |_: ev::MouseEvent| hide();
    let leave = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            hide();
        }
    };
    let change_draft = move |next: String| draft.set(next);
    let cannot_send = Signal::derive(move || {
        let is_blank = draft.with(|text| text.trim().is_empty());
        is_blank || is_thinking.get()
    });
    let rows = ROWS.into_iter().map(|(name, state, amount)| {
        view! {
            <li class="bg-foreground/[0.03] flex items-center gap-3 rounded-lg px-3 py-2.5 text-[13px]">
                <span class="min-w-0 flex-1 truncate">{name}</span>
                <span class="text-muted-foreground text-xs">{state}</span>
                <span class="w-12 text-right tabular-nums">{amount}</span>
            </li>
        }
    });

    view! {
        <div class=STAGE>
            <div class="flex flex-col gap-4 p-5">
                <h3 class="text-sm font-medium">"Invoices"</h3>
                <ul class="flex flex-col gap-1">{rows.collect_view()}</ul>
            </div>
            <div class=move || launcher_class_of(is_open.get()) inert=move || is_open.get()>
                <Button
                    size=ButtonSize::Lg
                    on_click=show
                    attr:id=launcher.get_untracked()
                    attr:aria-expanded="false"
                >
                    <MessageCircleIcon />
                    <span aria-live="polite">
                        {move || launcher_label_of(unread.get(), is_thinking.get())}
                    </span>
                </Button>
            </div>
            <section
                aria-label="Assistant"
                inert=move || !is_open.get()
                class=move || panel_class_of(is_open.get())
                on:keydown=leave
            >
                <header class="flex items-center gap-2.5 px-3 pt-3 pb-2">
                    <MeshTile seed="page-assistant" size=MeshTileSize::Sm />
                    <div class="min-w-0 flex-1">
                        <p class="text-[13px] font-medium">"Assistant"</p>
                        <p class="text-muted-foreground text-xs">"Reading: Invoices"</p>
                    </div>
                    <Button
                        size=ButtonSize::IconSm
                        variant=ButtonVariant::Ghost
                        attr:aria-label="Fold the assistant away"
                        on_click=fold
                    >
                        <MinusIcon />
                    </Button>
                </header>
                <div class="flex min-h-0 flex-1 flex-col-reverse overflow-y-auto px-3 py-2">
                    <div aria-live="polite" class="flex flex-col gap-3">
                        <For
                            each=move || messages.get().into_iter().enumerate()
                            key=|(index, _)| *index
                            children=message_view
                        />
                        <Show when=move || is_thinking.get()>
                            <Thinking label="Writing" />
                        </Show>
                    </div>
                </div>
                <form class="flex gap-1.5 p-3" on:submit=send>
                    <Show when=move || is_open.get()>
                        <Input
                            node_ref=field
                            value=draft
                            attr:aria-label="Message"
                            attr:placeholder="Ask about these invoices"
                            on_value_change=change_draft
                        />
                    </Show>
                    <Button
                        r#type="submit"
                        size=ButtonSize::Icon
                        class="ms-auto"
                        attr:aria-label="Send message"
                        disabled=cannot_send
                        focusable_when_disabled=true
                    >
                        <SendIcon />
                    </Button>
                </form>
                <p class="text-muted-foreground px-3 pb-2.5 text-xs">"Simulated replies."</p>
            </section>
        </div>
    }
}
