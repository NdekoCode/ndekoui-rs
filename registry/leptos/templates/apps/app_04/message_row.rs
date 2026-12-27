use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{IconProps, MessageSquareIcon, SmileIcon, TrashIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use super::composer::{ROOM_FIELD, THREAD_FIELD};
use super::data::{ME, PEOPLE};
use super::dom::focus_later;
use super::model::{Body, Message, REACTIONS, Reaction, names_of, reaction_name_of, words_of};
use super::parts::{Face, reaction_icon_of};
use super::store::{Store, act};
use super::voice_bubble::VoiceBubble;

const ROW: &str = "group/message relative flex gap-3 rounded-lg px-3 transition-colors duration-200 hover:bg-foreground/[0.025]";

const TOOLS: &str = "bg-popover hairline-ring ring-border absolute -top-3 right-3 z-10 flex rounded-full p-0.5 opacity-0 shadow-[0_2px_8px_-2px_rgb(0_0_0/0.16)] transition-opacity duration-150 group-focus-within/message:opacity-100 group-hover/message:opacity-100 has-aria-expanded:opacity-100 pointer-coarse:opacity-100";

const REACTION: &str = "inline-flex h-6 cursor-pointer items-center gap-1 rounded-full px-2 text-xs tabular-nums outline-none transition-[background-color,scale,opacity] duration-150 active:scale-[0.97] focus-visible:ring-[3px] focus-visible:ring-ring/25 starting:opacity-0 [&>svg]:size-3.5";

fn reaction_tone_of(is_mine: bool) -> &'static str {
    if is_mine {
        return "bg-primary/10 text-primary-ink";
    }
    "bg-foreground/[0.05] text-muted-foreground hover:bg-foreground/[0.08]"
}

fn open_thread(store: Store, id: u32) {
    act(store, |chat| chat.open_thread(id));
    focus_later("[data-sheet-close=\"thread\"]");
}

fn delete_message(store: Store, id: u32, is_in_room: bool) {
    act(store, |chat| chat.delete(id));
    if is_in_room {
        focus_later(ROOM_FIELD);
        return;
    }
    focus_later(THREAD_FIELD);
}

fn row_tone_of(is_found: bool, is_grouped: bool) -> &'static str {
    match (is_found, is_grouped) {
        (true, _) => "bg-primary/10 hover:bg-primary/10 py-2",
        (false, true) => "py-0.5 pointer-coarse:mt-2 pointer-coarse:pt-6",
        (false, false) => "mt-2 py-1.5",
    }
}

fn reaction_item(store: Store, id: u32, reaction: Reaction) -> impl IntoView + use<> {
    let icon = reaction_icon_of(reaction);
    view! {
        <DropdownMenuItem on_click=move |_: ev::MouseEvent| {
            act(store, |chat| chat.react(id, reaction));
        }>
            {icon(IconProps::builder().build())}
            {reaction_name_of(reaction)}
        </DropdownMenuItem>
    }
}

#[component]
fn Tools(store: Store, id: u32, is_mine: bool, has_thread: bool) -> impl IntoView {
    let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger, "size-7 rounded-full"]);
    let choices = move || {
        let choices = REACTIONS.into_iter();
        let choices = choices.map(move |reaction| reaction_item(store, id, reaction));
        choices.collect_view()
    };
    let reply_button = has_thread.then(|| {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="size-7 rounded-full"
                attr:aria-label="Reply in a thread"
                on_click=move |_: ev::MouseEvent| open_thread(store, id)
            >
                <MessageSquareIcon />
            </Button>
        }
    });
    let delete_button = is_mine.then(|| {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="size-7 rounded-full"
                attr:aria-label="Delete my message"
                on_click=move |_: ev::MouseEvent| delete_message(store, id, has_thread)
            >
                <TrashIcon />
            </Button>
        }
    });
    view! {
        <div role="group" aria-label="Message actions" class=TOOLS>
            <DropdownMenu>
                <DropdownMenuTrigger class=trigger_class attr:aria-label="Add a reaction">
                    <SmileIcon />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-36">{choices}</DropdownMenuContent>
            </DropdownMenu>
            {reply_button}
            {delete_button}
        </div>
    }
}

fn people_of(message: Option<&Message>, reaction: Reaction) -> Vec<usize> {
    let mut reactions = message
        .into_iter()
        .flat_map(|message| message.reactions.iter());
    let given = reactions.find(|(kind, _)| *kind == reaction);
    given.map(|(_, people)| people.clone()).unwrap_or_default()
}

fn reaction_chip(
    store: Store,
    message: Memo<Option<Message>>,
    id: u32,
    reaction: Reaction,
) -> impl IntoView {
    let icon = reaction_icon_of(reaction);
    let people = Memo::new(move |_| message.with(|message| people_of(message.as_ref(), reaction)));
    let names = Memo::new(move |_| people.with(|people| names_of(people)));
    let is_mine = Memo::new(move |_| people.with(|people| people.contains(&ME)));
    view! {
        <button
            type="button"
            aria-pressed=move || is_mine.get().to_string()
            aria-label=move || format!("{}, {}", reaction_name_of(reaction), names.get())
            title=move || names.get()
            class=move || cn(&[REACTION, reaction_tone_of(is_mine.get())])
            on:click=move |_| act(store, |chat| chat.react(id, reaction))
        >
            {icon(IconProps::builder().build())}
            {move || people.with(Vec::len)}
        </button>
    }
}

#[component]
fn Reactions(store: Store, message: Memo<Option<Message>>, id: u32) -> impl IntoView {
    let kinds = Memo::new(move |_| {
        message.with(|message| {
            let reactions = message.iter().flat_map(|message| message.reactions.iter());
            reactions.map(|(kind, _)| *kind).collect::<Vec<Reaction>>()
        })
    });
    view! {
        <Show when=move || kinds.with(|kinds| !kinds.is_empty())>
            <div class="flex flex-wrap gap-1 pt-1.5">
                <For
                    each=move || kinds.get()
                    key=|kind| reaction_name_of(*kind)
                    children=move |kind| reaction_chip(store, message, id, kind)
                />
            </div>
        </Show>
    }
}

fn words(text: &str) -> AnyView {
    let parts = words_of(text).into_iter();
    let parts = parts.map(|(is_mention, part)| {
        let mut tone = "";
        if is_mention {
            tone = "bg-primary/10 text-primary-ink rounded-sm px-0.5 font-medium";
        }
        view! { <span class=tone>{part}</span> }
    });
    let parts = parts.collect_view();
    view! {
        <p class="text-[15px] leading-6 break-words whitespace-pre-wrap text-pretty">{parts}</p>
    }
    .into_any()
}

fn body_of(store: Store, message: &Message) -> AnyView {
    match &message.body {
        Body::Text(text) => words(text),
        Body::Voice(_) => view! { <VoiceBubble store=store id=message.id /> }.into_any(),
    }
}

fn message_head(message: &Message) -> AnyView {
    view! {
        <p class="flex items-baseline gap-2">
            <span class="truncate text-[13px] font-semibold">{PEOPLE[message.author].name}</span>
            <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                {message.time.clone()}
            </span>
        </p>
    }
    .into_any()
}

#[component]
pub fn MessageRow(
    store: Store,
    id: u32,
    #[prop(into)] is_grouped: Signal<bool>,
    #[prop(optional)] has_thread: bool,
) -> impl IntoView {
    let found = store.with_untracked(|chat| chat.message_of(id).cloned());
    let Some(first) = found else {
        return ().into_any();
    };
    let author = first.author;
    let is_mine = author == ME;
    let message = Memo::new(move |_| store.with(|chat| chat.message_of(id).cloned()));
    let is_found = Memo::new(move |_| store.with(|chat| chat.found == Some(id)));
    let replies = Memo::new(move |_| store.with(|chat| chat.replies_to(id).len()));
    let shows_replies = move || has_thread && replies.get() > 0;
    let body = body_of(store, &first);
    let head = move || (!is_grouped.get()).then(|| message_head(&first));
    let face = move || view! { <Face store=store person=author class="size-8" /> };
    view! {
        <li
            data-message=id.to_string()
            class=move || cn(&[ROW, row_tone_of(is_found.get(), is_grouped.get())])
        >
            <Show when=move || is_grouped.get() fallback=face>
                <span class="w-8 shrink-0"></span>
            </Show>
            <div class="min-w-0 flex-1">
                {head}
                {body}
                <Reactions store=store message=message id=id />
                <Show when=shows_replies>
                    <button
                        type="button"
                        class="text-primary-ink focus-visible:ring-ring/25 mt-1 inline-flex h-6 cursor-pointer items-center gap-1.5 rounded-md text-xs font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]"
                        on:click=move |_| open_thread(store, id)
                    >
                        <MessageSquareIcon class="size-3.5" />
                        {move || count_of(replies.get(), "reply", Some("replies"))}
                    </button>
                </Show>
            </div>
            <Tools store=store id=id is_mine=is_mine has_thread=has_thread />
        </li>
    }
    .into_any()
}
