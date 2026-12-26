use leptos::prelude::*;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;

use super::parts::emojis::name_of;
use super::parts::picker::{EmojiPicker, use_picker_memory};

struct Quick {
    glyph: &'static str,
    word: &'static str,
    count: usize,
}

const QUICK: [Quick; 5] = [
    Quick {
        glyph: "👍",
        word: "Like",
        count: 8,
    },
    Quick {
        glyph: "👏",
        word: "Bravo",
        count: 5,
    },
    Quick {
        glyph: "💡",
        word: "Clever",
        count: 3,
    },
    Quick {
        glyph: "😂",
        word: "Funny",
        count: 1,
    },
    Quick {
        glyph: "😢",
        word: "Sad",
        count: 0,
    },
];

const CARD: &str = "bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BAR: &str = "surface-raised w-fit max-w-full rounded-[22px]";

const CHOICE: &str = "group/choice focus-visible:ring-ring/40 aria-pressed:bg-primary/12 relative flex size-9 cursor-pointer items-center justify-center rounded-full text-[22px] leading-none outline-none focus-visible:ring-[3px]";

const GLYPH: &str = "transition-transform duration-200 ease-(--ease-out-strong) group-hover/choice:-translate-y-1 group-hover/choice:scale-125 group-focus-visible/choice:-translate-y-1 group-focus-visible/choice:scale-125 group-active/choice:scale-100 motion-reduce:transform-none motion-reduce:transition-none";

const WORD: &str = "bg-foreground text-background pointer-events-none absolute -top-7 rounded-md px-1.5 py-0.5 text-[11px] leading-4 font-medium opacity-0 transition-opacity duration-150 group-hover/choice:opacity-100 group-focus-visible/choice:opacity-100";

const MORE: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/40 flex size-9 cursor-pointer items-center justify-center rounded-full outline-none transition-[background-color,color,rotate] duration-200 focus-visible:ring-[3px] aria-expanded:rotate-45 motion-reduce:transition-colors [&_svg]:size-4";

fn total_of(chosen: Option<&str>) -> usize {
    let others: usize = QUICK.iter().map(|quick| quick.count).sum();
    others + usize::from(chosen.is_some())
}

fn summary_of(chosen: Option<&str>) -> String {
    let total = count_of(total_of(chosen), "reaction", None);
    let Some(glyph) = chosen else {
        return total;
    };
    format!("{total}, yours is {}", name_of(glyph))
}

fn shown_glyphs(chosen: Option<&str>) -> Vec<String> {
    let mut quick: Vec<&Quick> = QUICK.iter().filter(|quick| quick.count > 0).collect();
    quick.sort_by_key(|quick| std::cmp::Reverse(quick.count));
    let mut glyphs: Vec<String> = quick.iter().map(|quick| quick.glyph.to_string()).collect();
    glyphs.truncate(3);
    let Some(chosen) = chosen else {
        return glyphs;
    };
    glyphs.retain(|glyph| glyph != chosen);
    glyphs.truncate(2);
    glyphs.insert(0, chosen.to_string());
    glyphs
}

fn next_choice_of(chosen: Option<&str>, glyph: &str) -> Option<String> {
    let is_same = chosen == Some(glyph);
    (!is_same).then(|| glyph.to_string())
}

#[component]
pub fn EmojiPicker02() -> impl IntoView {
    let memory = use_picker_memory();
    let chosen = RwSignal::new(None::<String>);
    let is_open = RwSignal::new(false);
    let choose = move |glyph: &str| {
        chosen.update(|chosen| *chosen = next_choice_of(chosen.as_deref(), glyph));
        is_open.set(false);
    };
    let glyphs = move || chosen.with(|chosen| shown_glyphs(chosen.as_deref()));
    let choices = QUICK.iter().map(move |quick| {
        let is_chosen = move || chosen.with(|chosen| chosen.as_deref() == Some(quick.glyph));
        view! {
            <button
                type="button"
                aria-label=quick.word
                aria-pressed=move || is_chosen().to_string()
                class=CHOICE
                on:click=move |_| choose(quick.glyph)
            >
                <span class=GLYPH>{quick.glyph}</span>
                <span aria-hidden="true" class=WORD>
                    {quick.word}
                </span>
            </button>
        }
    });
    view! {
        <section aria-label="Post with reactions" class="flex w-full max-w-md flex-col gap-2">
            <div class=CARD>
                <h3 class="text-sm font-medium">"The night shift now ends at five"</h3>
                <p class="text-muted-foreground text-[13px] text-pretty">
                    "Proofing moved to the cold room, so the first loaves go in an hour later. Thank you to everyone who tried it last week."
                </p>
                <div class="flex items-center gap-2">
                    <span
                        aria-hidden="true"
                        class="flex items-center gap-0.5 text-base leading-none"
                    >
                        <For each=glyphs key=|glyph| glyph.clone() let:glyph>
                            <span class="transition-[opacity,scale] duration-200 starting:scale-60 starting:opacity-0">
                                {glyph}
                            </span>
                        </For>
                    </span>
                    <p role="status" class="text-muted-foreground text-xs tabular-nums">
                        {move || chosen.with(|chosen| summary_of(chosen.as_deref()))}
                    </p>
                </div>
            </div>
            <div class=BAR>
                <AnimatedSize>
                    <div
                        role="group"
                        aria-label="React"
                        class="flex w-fit items-center gap-0.5 p-1"
                    >
                        {choices.collect_view()}
                        <button
                            type="button"
                            aria-label="Every emoji"
                            aria-expanded=move || is_open.get().to_string()
                            class=MORE
                            on:click=move |_| is_open.update(|is_open| *is_open = !*is_open)
                        >
                            <PlusIcon />
                        </button>
                    </div>
                    <Show when=move || is_open.get()>
                        <div class="hairline-t border-border transition-opacity duration-200 starting:opacity-0">
                            <EmojiPicker
                                memory=memory
                                on_pick=move |glyph: String| choose(&glyph)
                            />
                        </div>
                    </Show>
                </AnimatedSize>
            </div>
        </section>
    }
}
