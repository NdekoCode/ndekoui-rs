use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    HeartIcon, PinIcon, PinOffIcon, QuoteIcon, ThumbsUpIcon, Trash2Icon, XIcon,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuItemVariant, ContextMenuSeparator,
    ContextMenuTrigger,
};
use crate::components::ui::input::Input;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-md flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BUBBLE: &str = "focus-visible:ring-ring/25 data-popup-open:bg-foreground/[0.08] w-fit max-w-full rounded-xl px-3 py-2 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const MINE: &str = "bg-primary/[0.1]";

const THEIRS: &str = "bg-foreground/[0.05]";

const REACTION: &str = "bg-foreground/[0.06] inline-flex h-5 items-center gap-1 rounded-sm px-1.5 text-xs tabular-nums transition-[scale,opacity] duration-150 ease-(--ease-out-strong) starting:scale-75 starting:opacity-0 motion-reduce:transition-none";

const ME: &str = "You";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reaction {
    Like,
    Love,
}

#[derive(Clone, Debug, PartialEq)]
struct Message {
    id: u32,
    author: &'static str,
    text: String,
    quote: Option<String>,
    reaction: Option<Reaction>,
    is_pinned: bool,
}

fn message_of(id: u32, author: &'static str, text: &str) -> Message {
    Message {
        id,
        author,
        text: text.to_string(),
        quote: None,
        reaction: None,
        is_pinned: false,
    }
}

fn first_messages() -> Vec<Message> {
    vec![
        message_of(
            1,
            "Imani Sorel",
            "The venue confirmed the terrace for Thursday.",
        ),
        message_of(2, ME, "Great, I will send the guest count tonight."),
        message_of(
            3,
            "Oskar Lindt",
            "They need it before 6 pm, with the two vegan menus.",
        ),
    ]
}

fn next_id_of(messages: &[Message]) -> u32 {
    let highest = messages.iter().map(|message| message.id).max();
    highest.unwrap_or_default() + 1
}

fn toggled_of(current: Option<Reaction>, picked: Reaction) -> Option<Reaction> {
    if current == Some(picked) {
        return None;
    }
    Some(picked)
}

fn side_of(author: &str) -> &'static str {
    if author == ME {
        return "flex-row-reverse";
    }
    "flex-row"
}

fn tone_of(author: &str) -> &'static str {
    if author == ME {
        return MINE;
    }
    THEIRS
}

fn pin_label_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Unpin";
    }
    "Pin to the top"
}

fn reaction_icon_of(reaction: Reaction) -> AnyView {
    match reaction {
        Reaction::Like => view! { <ThumbsUpIcon class="size-3" /> }.into_any(),
        Reaction::Love => view! { <HeartIcon class="size-3" /> }.into_any(),
    }
}

#[component]
fn MessageRow(
    #[prop(into)] message: Signal<Message>,
    #[prop(into)] on_react: Callback<Reaction>,
    #[prop(into)] on_quote: Callback<()>,
    #[prop(into)] on_pin: Callback<()>,
    #[prop(into)] on_delete: Callback<()>,
) -> impl IntoView {
    let author = message.with_untracked(|message| message.author);
    let is_mine = author == ME;
    let is_pinned = move || message.with(|message| message.is_pinned);
    let pin_label = move || pin_label_of(is_pinned());
    let quote = move || {
        let text = message.with(|message| message.quote.clone())?;
        let line = view! {
            <p class="border-foreground/20 text-muted-foreground my-1 truncate border-s-2 ps-2 text-xs">
                {text}
            </p>
        };
        Some(line)
    };
    let reaction = move || {
        let reaction = message.with(|message| message.reaction)?;
        let badge = view! {
            <span class=cn(&[REACTION, "w-fit"])>
                {reaction_icon_of(reaction)} "1"
                <span class="sr-only">"reaction from you"</span>
            </span>
        };
        Some(badge)
    };
    view! {
        <li class=cn(&["flex items-end gap-2", side_of(author)])>
            <Avatar seed=author class="size-6 shrink-0" />
            <ContextMenu>
                <ContextMenuTrigger class="flex max-w-[80%] min-w-0 flex-col gap-1">
                    <div tabindex="0" class=cn(&[BUBBLE, tone_of(author)])>
                        <p class="text-muted-foreground flex items-center gap-1 text-xs">
                            {author} <Show when=is_pinned>
                                <PinIcon class="size-3" />
                                <span class="sr-only">"Pinned"</span>
                            </Show>
                        </p>
                        {quote}
                        <p class="text-pretty">
                            {move || message.with(|message| message.text.clone())}
                        </p>
                    </div>
                    {reaction}
                </ContextMenuTrigger>
                <ContextMenuContent label="Message actions">
                    <ContextMenuItem on_click=move |_: ev::MouseEvent| {
                        on_react.run(Reaction::Like)
                    }>
                        <ThumbsUpIcon />
                        "Like"
                    </ContextMenuItem>
                    <ContextMenuItem on_click=move |_: ev::MouseEvent| {
                        on_react.run(Reaction::Love)
                    }>
                        <HeartIcon />
                        "Love"
                    </ContextMenuItem>
                    <ContextMenuSeparator />
                    <ContextMenuItem on_click=move |_: ev::MouseEvent| on_quote.run(())>
                        <QuoteIcon />
                        "Quote in reply"
                    </ContextMenuItem>
                    <ContextMenuItem on_click=move |_: ev::MouseEvent| on_pin.run(())>
                        <Show when=is_pinned fallback=|| view! { <PinIcon /> }>
                            <PinOffIcon />
                        </Show>
                        {pin_label}
                    </ContextMenuItem>
                    <Show when=move || is_mine>
                        <ContextMenuSeparator />
                        <ContextMenuItem
                            variant=ContextMenuItemVariant::Destructive
                            on_click=move |_: ev::MouseEvent| on_delete.run(())
                        >
                            <Trash2Icon />
                            "Delete for everyone"
                        </ContextMenuItem>
                    </Show>
                </ContextMenuContent>
            </ContextMenu>
        </li>
    }
}

#[component]
pub fn ContextMenu03() -> impl IntoView {
    let messages = RwSignal::new(first_messages());
    let quote = RwSignal::new(None::<String>);
    let draft = RwSignal::new(String::new());
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let text = draft.with_untracked(|draft| draft.trim().to_string());
        if text.is_empty() {
            return;
        }
        let id = messages.with_untracked(|messages| next_id_of(messages));
        let mut message = message_of(id, ME, &text);
        message.quote = quote.get_untracked();
        messages.update(|messages| messages.push(message));
        draft.set(String::new());
        quote.set(None);
    };
    let is_blank = Signal::derive(move || draft.with(|draft| draft.trim().is_empty()));
    let row = move |first: Message| {
        let id = first.id;
        let message = Memo::new(move |_| {
            let listed = messages.get();
            let found = listed.into_iter().find(|message| message.id == id);
            found.unwrap_or_else(|| first.clone())
        });
        let react = move |reaction: Reaction| {
            messages.update(|messages| {
                let found = messages.iter_mut().find(|message| message.id == id);
                if let Some(message) = found {
                    message.reaction = toggled_of(message.reaction, reaction);
                }
            });
        };
        let pin = move |_: ()| {
            messages.update(|messages| {
                let found = messages.iter_mut().find(|message| message.id == id);
                if let Some(message) = found {
                    message.is_pinned = !message.is_pinned;
                }
            });
        };
        let quote_message =
            move |_: ()| quote.set(Some(message.with_untracked(|message| message.text.clone())));
        let delete =
            move |_: ()| messages.update(|messages| messages.retain(|listed| listed.id != id));
        view! {
            <MessageRow
                message=message
                on_react=react
                on_quote=quote_message
                on_pin=pin
                on_delete=delete
            />
        }
    };
    let quoted = move || {
        let text = quote.get()?;
        let line = view! {
            <div class="bg-foreground/[0.04] flex items-center gap-2 rounded-md py-1 ps-2.5 pe-1 transition-opacity duration-150 starting:opacity-0">
                <p class="text-muted-foreground min-w-0 flex-1 truncate text-xs">{text}</p>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Remove the quote"
                    on_click=move |_: ev::MouseEvent| quote.set(None)
                >
                    <XIcon />
                </Button>
            </div>
        };
        Some(line)
    };
    view! {
        <section aria-label="Conversation" class=CARD>
            <ul class="flex flex-col gap-3">
                <For each=move || messages.get() key=|message| message.id children=row />
            </ul>
            <form class="flex flex-col gap-2" on:submit=send>
                {quoted}
                <div class="flex gap-2">
                    <Input
                        class="flex-1"
                        value=draft
                        on_value_change=move |next: String| draft.set(next)
                        attr:aria-label="Reply"
                        attr:placeholder="Write a reply"
                    />
                    <Button r#type="submit" disabled=is_blank>
                        "Send reply"
                    </Button>
                </div>
            </form>
        </section>
    }
}
