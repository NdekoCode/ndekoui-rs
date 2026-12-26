use leptos::prelude::*;
use ndekoui_leptos::icons::SmileIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger, Side,
};

use super::parts::emojis::{name_of, without_tone};
use super::parts::picker::PickerMemory;
use super::parts::picker::{EmojiPicker, use_picker_memory};

const YOU: &str = "You";

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-lg flex-col gap-1 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const MESSAGE: &str = "group/message hover:bg-foreground/[0.025] relative flex gap-3 rounded-lg p-2 transition-colors duration-150";

const TOOLS: &str = "text-muted-foreground hover:text-foreground surface-raised focus-visible:ring-ring/40 absolute -top-2 right-2 flex size-7 cursor-pointer items-center justify-center rounded-full opacity-0 outline-none transition-opacity duration-150 group-focus-within/message:opacity-100 group-hover/message:opacity-100 focus-visible:ring-[3px] data-popup-open:opacity-100 pointer-coarse:opacity-100 [&_svg]:size-4";

const CHIP: &str = "bg-foreground/[0.05] hover:bg-foreground/[0.08] focus-visible:ring-ring/40 aria-pressed:bg-primary/12 aria-pressed:text-primary-ink flex h-7 cursor-pointer items-center gap-1.5 rounded-full px-2 text-xs tabular-nums outline-none transition-[background-color,color,opacity,scale] duration-200 ease-(--ease-out-strong) focus-visible:ring-[3px] active:scale-95 starting:scale-80 starting:opacity-0 motion-reduce:transition-colors";

const WHO: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/40 h-7 cursor-pointer rounded-md px-1.5 text-xs outline-none transition-colors duration-150 focus-visible:ring-[3px]";

#[derive(Clone, Debug, PartialEq)]
struct Reaction {
    glyph: String,
    people: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
struct Message {
    author: &'static str,
    time: &'static str,
    text: &'static str,
    reactions: Vec<Reaction>,
}

fn reaction(glyph: &str, people: &[&'static str]) -> Reaction {
    Reaction {
        glyph: glyph.to_string(),
        people: people.to_vec(),
    }
}

fn first_messages() -> Vec<Message> {
    vec![
        Message {
            author: "Ines Varga",
            time: "09:12",
            text: "The new crates fit the van in one row. We can load twelve orders instead of eight.",
            reactions: vec![
                reaction("🎉", &["Milo Brandt", "Suri Okafor", "Tove Lindahl"]),
                reaction("👀", &["Suri Okafor"]),
            ],
        },
        Message {
            author: "Milo Brandt",
            time: "09:15",
            text: "I will take the first run to the coast on Thursday.",
            reactions: vec![reaction("👍", &["Ines Varga"])],
        },
        Message {
            author: "Suri Okafor",
            time: "09:21",
            text: "Can someone check the straps before then?",
            reactions: Vec::new(),
        },
    ]
}

fn toggle_person(message: &mut Message, glyph: &str) {
    let base = without_tone(glyph);
    let mut known = message.reactions.iter_mut();
    let found = known.find(|reaction| without_tone(&reaction.glyph) == base);
    let Some(found) = found else {
        message.reactions.push(reaction(glyph, &[YOU]));
        return;
    };
    if found.people.contains(&YOU) {
        found.people.retain(|person| *person != YOU);
    } else {
        found.people.push(YOU);
    }
    message
        .reactions
        .retain(|reaction| !reaction.people.is_empty());
}

fn is_yours(reaction: &Reaction) -> bool {
    reaction.people.contains(&YOU)
}

fn chip_label_of(reaction: &Reaction) -> String {
    let name = name_of(&reaction.glyph);
    let people = reaction.people.join(", ");
    format!("{name}: {people}")
}

fn people_in(message: &Message) -> Vec<(&'static str, String)> {
    let mut people: Vec<(&'static str, String)> = Vec::new();
    for reaction in &message.reactions {
        for person in &reaction.people {
            let known = people.iter_mut().find(|(name, _)| name == person);
            match known {
                Some((_, glyphs)) => glyphs.push_str(&reaction.glyph),
                None => people.push((*person, reaction.glyph.clone())),
            }
        }
    }
    people
}

#[component]
fn AddReaction(
    memory: PickerMemory,
    author: &'static str,
    #[prop(into)] on_pick: Callback<String>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let change_open = move |(open, _): (bool, OpenChangeReason)| is_open.set(open);
    let pick = move |glyph: String| {
        is_open.set(false);
        on_pick.run(glyph);
    };
    view! {
        <Popover open=is_open on_open_change=change_open>
            <PopoverTrigger class=TOOLS attr:aria-label=format!("React to {author}")>
                <SmileIcon />
            </PopoverTrigger>
            <PopoverContent
                side=Side::Top
                align=Align::End
                class="w-auto max-w-none overflow-hidden p-0"
            >
                <EmojiPicker memory=memory on_pick=pick />
            </PopoverContent>
        </Popover>
    }
}

fn who_view(index: usize, messages: RwSignal<Vec<Message>>) -> impl IntoView {
    let people = move || {
        let people = messages.with(|messages| people_in(&messages[index]));
        let rows = people.into_iter().map(|(name, glyphs)| {
            view! {
                <li class="flex h-8 items-center gap-2 px-1 text-[13px]">
                    <Avatar seed=name class="size-5" />
                    <span class="min-w-0 flex-1 truncate">{name}</span>
                    <span class="text-base leading-none">{glyphs}</span>
                </li>
            }
        });
        rows.collect_view()
    };
    view! {
        <Popover>
            <PopoverTrigger class=WHO>"Who reacted"</PopoverTrigger>
            <PopoverContent side=Side::Top align=Align::Start class="w-56 p-2">
                <ul aria-label="People who reacted" class="flex flex-col">
                    {people}
                </ul>
            </PopoverContent>
        </Popover>
    }
}

fn chip_view(index: usize, glyph: String, messages: RwSignal<Vec<Message>>) -> impl IntoView {
    let key = StoredValue::new(glyph.clone());
    let reaction = Memo::new(move |_| {
        messages.with(|messages| {
            let mut reactions = messages[index].reactions.iter();
            let found = key.with_value(|key| reactions.find(|reaction| reaction.glyph == *key));
            found.cloned()
        })
    });
    let is_pressed = move || reaction.with(|reaction| reaction.as_ref().is_some_and(is_yours));
    let label = move || reaction.with(|reaction| reaction.as_ref().map(chip_label_of));
    let count =
        move || reaction.with(|reaction| reaction.as_ref().map(|reaction| reaction.people.len()));
    let toggle = move |_| {
        let glyph = key.get_value();
        messages.update(|messages| toggle_person(&mut messages[index], &glyph));
    };
    view! {
        <button
            type="button"
            aria-pressed=move || is_pressed().to_string()
            aria-label=label
            title=label
            class=CHIP
            on:click=toggle
        >
            <span class="text-base leading-none">{glyph}</span>
            {count}
        </button>
    }
}

fn message_view(
    index: usize,
    message: Message,
    memory: PickerMemory,
    messages: RwSignal<Vec<Message>>,
) -> impl IntoView {
    let glyphs = Memo::new(move |_| {
        messages.with(|messages| {
            let reactions = messages[index].reactions.iter();
            let glyphs = reactions.map(|reaction| reaction.glyph.clone());
            glyphs.collect::<Vec<String>>()
        })
    });
    let pick = move |glyph: String| {
        messages.update(|messages| toggle_person(&mut messages[index], &glyph));
    };
    view! {
        <li class=MESSAGE>
            <Avatar seed=message.author class="mt-0.5 size-8 shrink-0" />
            <div class="flex min-w-0 flex-1 flex-col gap-1.5">
                <p class="flex items-baseline gap-2">
                    <span class="truncate text-[13px] font-medium">{message.author}</span>
                    <span class="text-muted-foreground text-xs tabular-nums">
                        {message.time}
                    </span>
                </p>
                <p class="text-[13px] text-pretty">{message.text}</p>
                <Show when=move || glyphs.with(|glyphs| !glyphs.is_empty())>
                    <div class="flex flex-wrap items-center gap-1">
                        <For each=move || glyphs.get() key=|glyph| glyph.clone() let:glyph>
                            {chip_view(index, glyph, messages)}
                        </For>
                        {who_view(index, messages)}
                    </div>
                </Show>
            </div>
            <AddReaction memory=memory author=message.author on_pick=pick />
        </li>
    }
}

#[component]
pub fn EmojiPicker03() -> impl IntoView {
    let memory = use_picker_memory();
    let messages = RwSignal::new(first_messages());
    let rows = first_messages().into_iter().enumerate();
    let rows = rows.map(|(index, message)| message_view(index, message, memory, messages));
    view! {
        <ul aria-label="Messages" class=CARD>
            {rows.collect_view()}
        </ul>
    }
}
