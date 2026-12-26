use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ShuffleIcon;

use crate::components::ui::avatar_art::{ArtOptions, ArtStyle, AvatarArt};
use crate::components::ui::button::Button;
use crate::components::ui::input::Input;

use super::parts::art_option::{ArtOption, CARD, ENTER};

const FIRST_WORDS: [&str; 9] = [
    "quiet", "amber", "north", "early", "velvet", "salt", "paper", "tidal", "clever",
];

const LAST_WORDS: [&str; 8] = [
    "otter", "lantern", "maple", "harbour", "comet", "thistle", "sparrow", "pebble",
];

const MOST_RECENT: usize = 6;

const FALLBACK_SEED: &str = "nobody";

fn seed_of(number: usize) -> String {
    let first = FIRST_WORDS[number % FIRST_WORDS.len()];
    let last = LAST_WORDS[number * 3 % LAST_WORDS.len()];
    format!("{first} {last}")
}

fn art_of(seed: &str, style: ArtStyle) -> ArtOptions {
    let typed = seed.trim();
    let shown = match typed.is_empty() {
        true => FALLBACK_SEED,
        false => typed,
    };
    ArtOptions::new(shown, style)
}

fn remember(recent: &mut Vec<String>, seed: String) {
    let is_blank = seed.trim().is_empty();
    if is_blank {
        return;
    }
    recent.retain(|kept| *kept != seed);
    recent.insert(0, seed);
    recent.truncate(MOST_RECENT);
}

#[component]
pub fn AvatarGenerator01() -> impl IntoView {
    let number = RwSignal::new(0_usize);
    let seed = RwSignal::new(seed_of(0));
    let style = RwSignal::new(ArtStyle::Critter);
    let recent = RwSignal::new(Vec::<String>::new());
    let shuffle = move |_: ev::MouseEvent| {
        let next = number.get_untracked() + 1;
        let past = seed.get_untracked();
        recent.update(|recent| remember(recent, past));
        number.set(next);
        seed.set(seed_of(next));
    };
    let preview = move || {
        let shown = seed.get();
        let options = art_of(&shown, style.get());
        view! {
            <div class=ENTER>
                <AvatarArt
                    options=Signal::stored(options)
                    label=format!("Avatar of {shown}")
                    class="size-28"
                />
            </div>
        }
    };
    let choice_view = move |choice: ArtStyle| {
        let options = Signal::derive(move || seed.with(|seed| art_of(seed, choice)));
        let is_selected = Signal::derive(move || style.get() == choice);
        view! {
            <ArtOption
                options=options
                label=choice.label()
                is_selected=is_selected
                on_pick=move |_: ()| style.set(choice)
            />
        }
    };
    let choices = ArtStyle::ALL.into_iter().map(choice_view).collect_view();
    let past_view = move |past: String| {
        let art_seed = past.clone();
        let options = Signal::derive(move || art_of(&art_seed, style.get()));
        let label = format!("Go back to {past}");
        view! {
            <button
                type="button"
                class="focus-visible:ring-ring/40 cursor-pointer rounded-full outline-none transition-[scale] duration-150 active:scale-95 focus-visible:ring-[3px]"
                aria-label=label
                on:click=move |_| seed.set(past.clone())
            >
                <AvatarArt options=options class="size-8" />
            </button>
        }
    };
    let hint = move || match recent.with(Vec::is_empty) {
        true => "The same words always draw the same avatar.",
        false => "Before",
    };
    view! {
        <section
            aria-label="Avatar generator"
            class=cn(&[CARD, "flex w-full max-w-sm flex-col gap-5 p-5"])
        >
            <div class="bg-foreground/[0.03] flex items-center justify-center rounded-lg py-8">
                {preview}
            </div>
            <div class="flex gap-2">
                <Input
                    class="min-w-0 flex-1"
                    attr:aria-label="Seed"
                    attr:placeholder="Type a name or any words"
                    value=seed
                    on_value_change=move |next: String| seed.set(next)
                />
                <Button on_click=shuffle>
                    <ShuffleIcon />
                    "Shuffle"
                </Button>
            </div>
            <div role="group" aria-label="Style" class="grid grid-cols-3 gap-1">
                {choices}
            </div>
            <div class="flex min-h-10 items-center gap-2">
                <span class="text-muted-foreground text-xs">{hint}</span>
                <For each=move || recent.get() key=|past| past.clone() children=past_view />
            </div>
        </section>
    }
}
