use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowUpIcon;
use ndekoui_leptos::use_id;

use crate::components::ui::page_moves::scroll_to_start;

use super::parts::reading::{Reading, follow, section_id_of};

const CHAPTERS: [(&str, &str); 5] = [
    (
        "The road to the mill",
        "The van leaves at four, when the only lights on the coast road are the ones over the harbor. Ines drives with the window down. She says the smell of the sea wakes the dough as well as the baker, and nobody has found a way to prove her wrong.",
    ),
    (
        "A door without a sign",
        "The mill has no name outside. You find it by the noise, a slow knock like a boat against a pier. Inside, the flour hangs in the light and settles on every shoulder. The miller talks about rain the way other people talk about money.",
    ),
    (
        "Forty sacks",
        "Forty sacks fit in the van if the last row stands up. Milo counts them twice, once going in and once in his head on the way back. Last winter the count was wrong by one, and the shop sold out by nine in the morning for a week.",
    ),
    (
        "The first oven",
        "By six the first oven is at its heat. The loaves go in on long wooden boards, and for a few minutes nobody speaks. Then the crust begins to crackle, a sound like light steps on dry leaves, and the radio comes back on.",
    ),
    (
        "Opening",
        "At seven someone is already waiting under the awning. It is usually the same person, with the same dog, asking the same question about the end piece of the rye. The answer has been yes for eleven years.",
    ),
];

const WORDS_PER_MINUTE: usize = 200;

const LONG_MINUTES: usize = 6;

const FRAME: &str = "bg-card hairline-ring ring-border relative flex h-[28rem] w-full min-w-0 max-w-xl flex-col overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BAR: &str = "bg-primary absolute inset-x-0 bottom-0 h-0.5 origin-left";

const RETURN: &str = "surface-raised focus-visible:ring-ring/40 absolute right-4 bottom-4 flex h-9 cursor-pointer items-center gap-2 rounded-full pr-3.5 pl-1.5 text-xs font-medium tabular-nums outline-none transition-[opacity,translate] duration-200 ease-(--ease-out-strong) focus-visible:ring-[3px] starting:translate-y-3 starting:opacity-0 motion-reduce:transition-opacity";

const RING_LENGTH: f64 = 62.83;

fn bar_style_of(share: f64) -> String {
    format!("transform:scaleX({share:.4})")
}

fn ring_style_of(share: f64) -> String {
    let hidden = RING_LENGTH * (1.0 - share);
    format!("stroke-dasharray:{RING_LENGTH};stroke-dashoffset:{hidden:.2}")
}

fn left_text_of(share: f64) -> String {
    let left = LONG_MINUTES as f64 * (1.0 - share);
    let minutes = left.ceil() as usize;
    if minutes == 0 {
        return "Finished".to_string();
    }
    format!("{minutes} min left")
}

fn percent_text_of(share: f64) -> String {
    let percent = (share * 100.0).round();
    format!("{percent}%")
}

fn chapter_words(index: usize) -> usize {
    CHAPTERS[index].1.split_whitespace().count()
}

fn chapter_time_of(index: usize) -> String {
    let words = chapter_words(index);
    let seconds = words * 60 / WORDS_PER_MINUTE;
    format!("{seconds} seconds")
}

#[component]
pub fn Scrollspy02() -> impl IntoView {
    let reading = RwSignal::new(Reading::default());
    let id = use_id();
    let base = RwSignal::new(id);
    let back_to_top = move |_: ev::MouseEvent| {
        let base = base.read_untracked();
        scroll_to_start(&base, &section_id_of(&base, 0), 200.0);
    };
    view! {
        <div class=FRAME>
            <header
                class="hairline-b border-border relative flex h-12 shrink-0 items-center gap-3 px-5"
            >
                <p class="min-w-0 flex-1 truncate text-[13px] font-medium">
                    {move || CHAPTERS[reading.read().index].0}
                </p>
                <p class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {move || left_text_of(reading.read().share)}
                </p>
                <span
                    role="progressbar"
                    aria-label="Read so far"
                    aria-valuemin="0"
                    aria-valuemax="100"
                    aria-valuenow=move || (reading.read().share * 100.0).round().to_string()
                    class="absolute inset-x-0 bottom-0 h-0.5"
                >
                    <span class=BAR style=move || bar_style_of(reading.read().share)></span>
                </span>
            </header>
            <div
                id=base.read_untracked().clone()
                tabindex="0"
                role="region"
                aria-label="Story"
                class="focus-visible:inset-ring-ring/40 min-h-0 flex-1 overflow-y-auto overscroll-contain px-6 py-8 outline-none focus-visible:inset-ring-2 sm:px-10"
                on:scroll=move |_| follow(&base.read_untracked(), reading)
            >
                <article class="flex flex-col gap-8 pb-12">
                    <h2 class="text-2xl font-semibold text-balance">
                        "Bread before the town wakes"
                    </h2>
                    <For each=move || 0..CHAPTERS.len() key=|index| *index let:index>
                        <section
                            id=section_id_of(&base.read_untracked(), index)
                            class="flex flex-col gap-2"
                        >
                            <h3 data-section="" class="text-base font-semibold">
                                {CHAPTERS[index].0}
                            </h3>
                            <p class="text-muted-foreground text-xs">{chapter_time_of(index)}</p>
                            <p class="text-[15px] leading-7 text-pretty">{CHAPTERS[index].1}</p>
                        </section>
                    </For>
                </article>
            </div>
            <Show when={ move || reading.read().share > 0.12 }>
                <button
                    type="button"
                    aria-label="Back to the top"
                    class=RETURN
                    on:click=back_to_top
                >
                    <span class="relative flex size-6 items-center justify-center">
                        <svg
                            aria-hidden="true"
                            viewBox="0 0 24 24"
                            class="absolute inset-0 size-full -rotate-90"
                        >
                            <circle
                                cx="12"
                                cy="12"
                                r="10"
                                fill="none"
                                stroke-width="2"
                                class="stroke-foreground/10"
                            />
                            <circle
                                cx="12"
                                cy="12"
                                r="10"
                                fill="none"
                                stroke-width="2"
                                stroke-linecap="round"
                                class="stroke-primary"
                                style=move || ring_style_of(reading.read().share)
                            />
                        </svg>
                        <ArrowUpIcon class="size-3" />
                    </span>
                    {move || percent_text_of(reading.read().share)}
                </button>
            </Show>
        </div>
    }
}
