use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, MessageSquareIcon, RotateCcwIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::textarea::Textarea;

use super::parts::surface::{CARD, ENTER};

const PASSAGE: &str = "focus-visible:ring-ring/30 cursor-pointer rounded-[3px] outline-none transition-colors duration-150 hover:bg-foreground/[0.05] focus-visible:ring-[3px] data-noted:bg-warning/15 data-noted:hover:bg-warning/25 data-active:bg-warning/35 data-active:hover:bg-warning/35";

const THREAD: &str = "bg-card hairline-ring ring-border flex flex-col gap-2.5 rounded-lg p-3 transition-shadow duration-150 data-active:shadow-md data-active:shadow-black/5 data-active:ring-foreground/20";

const PASSAGES: [&str; 7] = [
    "The reading room opens in March, after the floor has dried.",
    "Forty seats, two long tables, and one quiet corner without power outlets.",
    "Visitors register once and keep the same card for the year.",
    "Phones stay in the lockers.",
    "Groups of more than eight ask for a slot a week before.",
    "We close at nine on weekdays and at five on Sundays.",
    "Late returns cost nothing, but we write to you every week until the book is back.",
];

const PARAGRAPHS: [std::ops::Range<usize>; 3] = [0..2, 2..5, 5..7];

const ME: &str = "Mira Solberg";

#[derive(Clone, Debug, PartialEq)]
struct Message {
    author: &'static str,
    text: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Thread {
    passage: usize,
    messages: Vec<Message>,
    is_resolved: bool,
}

fn message_of(author: &'static str, text: &str) -> Message {
    Message {
        author,
        text: text.trim().to_string(),
    }
}

fn first_threads() -> Vec<Thread> {
    vec![
        Thread {
            passage: 1,
            messages: vec![
                message_of("Ilan Brandt", "Is it forty with the chairs along the wall?"),
                message_of(
                    "Noor Haddad",
                    "Thirty six without them. I would write thirty six.",
                ),
            ],
            is_resolved: false,
        },
        Thread {
            passage: 3,
            messages: vec![message_of(
                "Noor Haddad",
                "Can we say where the lockers are?",
            )],
            is_resolved: false,
        },
    ]
}

fn add_message(threads: &mut Vec<Thread>, passage: usize, text: &str) {
    let message = message_of(ME, text);
    let found = threads.iter_mut().find(|thread| thread.passage == passage);
    if let Some(thread) = found {
        thread.messages.push(message);
        thread.is_resolved = false;
        return;
    }
    threads.push(Thread {
        passage,
        messages: vec![message],
        is_resolved: false,
    });
    threads.sort_by_key(|thread| thread.passage);
}

fn resolve(threads: &mut [Thread], passage: usize, is_resolved: bool) {
    let found = threads.iter_mut().find(|thread| thread.passage == passage);
    if let Some(thread) = found {
        thread.is_resolved = is_resolved;
    }
}

fn passages_with(threads: &[Thread], is_resolved: bool) -> Vec<usize> {
    let kept = threads
        .iter()
        .filter(|thread| thread.is_resolved == is_resolved);
    kept.map(|thread| thread.passage).collect()
}

fn thread_segments(open: usize, resolved: usize) -> Vec<Segment> {
    vec![
        Segment::new("open", format!("Open {open}")),
        Segment::new("resolved", format!("Resolved {resolved}")),
    ]
}

fn empty_text_of(is_resolved: bool) -> &'static str {
    match is_resolved {
        true => "No resolved comment yet.",
        false => "Every comment is resolved. Press a sentence to start a new one.",
    }
}

fn is_enter(key: &str, has_shift: bool) -> bool {
    key == "Enter" && !has_shift
}

#[component]
fn ReplyForm(
    label: &'static str,
    action: &'static str,
    #[prop(into)] on_send: Callback<String>,
) -> impl IntoView {
    let draft = RwSignal::new(String::new());
    let is_filled = move || draft.with(|draft| !draft.trim().is_empty());
    let send = move || {
        let text = draft.get_untracked();
        draft.set(String::new());
        if text.trim().is_empty() {
            return;
        }
        on_send.run(text);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        send();
    };
    let press_key = move |event: ev::KeyboardEvent| {
        if is_enter(&event.key(), event.shift_key()) {
            event.prevent_default();
            send();
        }
    };
    view! {
        <form class="flex flex-col gap-2" on:submit=submit>
            <Textarea
                class="min-h-9 py-1.5 text-[13px]"
                attr:rows="1"
                attr:aria-label=label
                attr:placeholder=label
                value=draft
                on_value_change=move |next: String| draft.set(next)
                on:keydown=press_key
            />
            <Show when=is_filled>
                <Button r#type="submit" size=ButtonSize::Sm class=cn(&["self-end", ENTER])>
                    {action}
                </Button>
            </Show>
        </form>
    }
}

fn message_view(message: Message) -> impl IntoView {
    view! {
        <div class="flex gap-2">
            <Avatar seed=message.author class="size-5" />
            <div class="flex min-w-0 flex-col">
                <span class="text-xs font-medium">{message.author}</span>
                <span class="text-[13px] break-words">{message.text}</span>
            </div>
        </div>
    }
}

#[component]
fn ThreadCard(
    passage: usize,
    threads: RwSignal<Vec<Thread>>,
    active: RwSignal<Option<usize>>,
) -> impl IntoView {
    let thread = Memo::new(move |_| {
        threads.with(|threads| {
            let found = threads.iter().find(|thread| thread.passage == passage);
            found.cloned()
        })
    });
    let messages = move || {
        let thread = thread.get();
        let messages = thread.map(|thread| thread.messages).unwrap_or_default();
        messages.into_iter().map(message_view).collect_view()
    };
    let is_resolved =
        move || thread.with(|thread| thread.as_ref().is_some_and(|thread| thread.is_resolved));
    let is_active = move || active.get() == Some(passage);
    let reply = move |text: String| threads.update(|threads| add_message(threads, passage, &text));
    let set_resolved = move |next: bool| threads.update(|threads| resolve(threads, passage, next));
    view! {
        <li
            class=cn(&[THREAD, ENTER])
            data-active=move || is_active().then_some("true")
            on:click=move |_| active.set(Some(passage))
            on:focusin=move |_| active.set(Some(passage))
        >
            <p class="text-muted-foreground border-warning line-clamp-1 border-l-2 pl-2 text-xs">
                {PASSAGES[passage]}
            </p>
            {messages}
            <Show
                when=is_resolved
                fallback=move || {
                    view! {
                        <ReplyForm label="Reply" action="Send reply" on_send=reply />
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            class="text-muted-foreground self-start"
                            on_click=move |_: ev::MouseEvent| set_resolved(true)
                        >
                            <CheckIcon />
                            "Resolve"
                        </Button>
                    }
                }
            >
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    class="self-start"
                    on_click=move |_: ev::MouseEvent| set_resolved(false)
                >
                    <RotateCcwIcon />
                    "Open again"
                </Button>
            </Show>
        </li>
    }
}

#[component]
pub fn Editor05() -> impl IntoView {
    let threads = RwSignal::new(first_threads());
    let active = RwSignal::new(Some(1_usize));
    let tab = RwSignal::new("open".to_string());
    let open = Memo::new(move |_| threads.with(|threads| passages_with(threads, false)));
    let resolved = Memo::new(move |_| threads.with(|threads| passages_with(threads, true)));
    let shows_resolved = Memo::new(move |_| tab.get() == "resolved");
    let shown = Memo::new(move |_| match shows_resolved.get() {
        true => resolved.get(),
        false => open.get(),
    });
    let new_passage = Memo::new(move |_| {
        let passage = active.get()?;
        let is_open = open.with(|open| open.contains(&passage));
        let is_resolved = resolved.with(|resolved| resolved.contains(&passage));
        let is_new = !is_open && !is_resolved;
        is_new.then_some(passage)
    });
    let is_empty = move || shown.with(Vec::is_empty) && new_passage.get().is_none();
    let segments = Signal::derive(move || {
        let open_count = open.with(Vec::len);
        let resolved_count = resolved.with(Vec::len);
        thread_segments(open_count, resolved_count)
    });
    let pick = move |passage: usize| {
        let is_resolved = resolved.with_untracked(|resolved| resolved.contains(&passage));
        let next_tab = match is_resolved {
            true => "resolved",
            false => "open",
        };
        active.set(Some(passage));
        tab.set(next_tab.to_string());
    };
    let passage_view = move |passage: usize| {
        let is_noted = move || open.with(|open| open.contains(&passage));
        let is_active = move || active.get() == Some(passage);
        let press_key = move |event: ev::KeyboardEvent| {
            if event.key() == "Enter" {
                pick(passage);
            }
        };
        view! {
            <span
                role="button"
                tabindex="0"
                class=PASSAGE
                data-noted=move || is_noted().then_some("true")
                data-active=move || is_active().then_some("true")
                aria-pressed=move || is_active().to_string()
                on:click=move |_| pick(passage)
                on:keydown=press_key
            >
                {PASSAGES[passage]}
            </span>
            " "
        }
    };
    let paragraph_view = move |range: std::ops::Range<usize>| {
        let passages = range.map(passage_view).collect_view();
        view! { <p class="text-sm leading-7">{passages}</p> }
    };
    let paragraphs = PARAGRAPHS.into_iter().map(paragraph_view).collect_view();
    let composer = move || {
        let passage = new_passage.get()?;
        let send = move |text: String| {
            threads.update(|threads| add_message(threads, passage, &text));
            tab.set("open".to_string());
        };
        let composer = view! {
            <div class=cn(&[THREAD, ENTER]) data-active="true">
                <p class="text-muted-foreground border-warning line-clamp-1 border-l-2 pl-2 text-xs">
                    {PASSAGES[passage]}
                </p>
                <ReplyForm label="Comment on this sentence" action="Add comment" on_send=send />
            </div>
        };
        Some(composer)
    };
    view! {
        <section
            aria-label="Commented text"
            class=cn(&[CARD, "grid w-full max-w-4xl md:grid-cols-[1fr_19rem]"])
        >
            <div class="flex flex-col gap-4 p-6">
                <h3 class="text-lg font-semibold">"House rules, second draft"</h3>
                {paragraphs}
            </div>
            <aside
                aria-label="Comments"
                class="bg-foreground/[0.03] flex flex-col gap-3 rounded-b-xl p-3 md:rounded-l-none md:rounded-r-xl"
            >
                <Segments
                    label="Comments shown"
                    value=tab
                    segments=segments
                    on_value_change=move |next: String| tab.set(next)
                />
                {composer}
                <Show when=is_empty>
                    <div class="text-muted-foreground flex flex-col items-center gap-2 px-4 py-10 text-center text-[13px] text-pretty">
                        <MessageSquareIcon class="size-4" />
                        {move || empty_text_of(shows_resolved.get())}
                    </div>
                </Show>
                <ul class="flex flex-col gap-2">
                    <For each=move || shown.get() key=|passage| *passage let:passage>
                        <ThreadCard passage=passage threads=threads active=active />
                    </For>
                </ul>
                <p
                    class="text-muted-foreground mt-auto text-xs tabular-nums"
                    role="status"
                >
                    {move || count_of(open.with(Vec::len), "open comment", None)}
                </p>
            </aside>
        </section>
    }
}
