use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{ClockIcon, ListTreeIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::words::count_of;

use super::parts::surface::CARD;

const WORDS_PER_MINUTE: usize = 200;

const OFFSET: f64 = 48.0;

const PAGE: &str =
    "relative h-96 overflow-y-auto scroll-smooth px-6 py-5 motion-reduce:scroll-auto";

const ENTRY: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex w-full cursor-pointer items-baseline gap-2 rounded-md px-2 py-1.5 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] data-nested:pl-5 aria-current:bg-foreground/[0.06] aria-current:text-foreground";

struct Section {
    title: &'static str,
    is_nested: bool,
    body: &'static str,
}

static SECTIONS: [Section; 6] = [
    Section {
        title: "Why we keep a compost",
        is_nested: false,
        body: "A garden throws away more than it eats. Leaves, stems, coffee from the kitchen and the last of the beans all go to the same corner, and by the next spring they are soil again. We tried buying bags for two seasons. The bags were heavy, the soil was poor, and the bill came every month.",
    },
    Section {
        title: "What goes in",
        is_nested: false,
        body: "Anything that grew, cut small. Mix one bucket of green with two buckets of brown: grass and peelings on one side, dry leaves and cardboard on the other. The pile should feel like a sponge that somebody has already squeezed.",
    },
    Section {
        title: "Green, for heat",
        is_nested: true,
        body: "Peelings, coffee, fresh weeds without seeds. They wake the pile up in a day or two. Too much of them and it smells, which means it needs leaves and air.",
    },
    Section {
        title: "Brown, for air",
        is_nested: true,
        body: "Dry leaves, straw, torn cardboard without tape. Keep a full bag next to the pile through the winter, because nothing brown falls from the trees in May.",
    },
    Section {
        title: "Turning the pile",
        is_nested: false,
        body: "Once a week in summer, once a month when it is cold. Move the outside to the middle with the long fork. If steam comes out, it is working. Two people do it in ten minutes, one person does it in thirty and complains.",
    },
    Section {
        title: "When it is ready",
        is_nested: false,
        body: "It is dark, it crumbles, and it smells like a forest after rain. Sieve it on a dry day and spread two fingers of it around the plants. What stays in the sieve starts the next pile.",
    },
];

fn words_in(section: &Section) -> usize {
    section.body.split_whitespace().count()
}

fn total_words() -> usize {
    SECTIONS.iter().map(words_in).sum()
}

fn minutes_of(words: usize) -> usize {
    words.div_ceil(WORDS_PER_MINUTE).max(1)
}

fn seconds_text_of(section: &Section) -> String {
    let seconds = words_in(section) * 60 / WORDS_PER_MINUTE;
    let rounded = seconds.div_ceil(5) * 5;
    format!("{rounded} s")
}

fn left_text_of(share: f64) -> String {
    let words = total_words() as f64 * (1.0 - share);
    let minutes = minutes_of(words.round() as usize);
    if share >= 1.0 {
        return "Read to the end".to_string();
    }
    let counted = count_of(minutes, "minute", None);
    format!("About {counted} left")
}

fn share_of(top: f64, height: f64, visible: f64) -> f64 {
    let most = height - visible;
    if most <= 0.0 {
        return 1.0;
    }
    let share = (top + 1.0) / most;
    share.clamp(0.0, 1.0)
}

fn heading_class_of(section: &Section) -> &'static str {
    match section.is_nested {
        true => "text-sm font-semibold",
        false => "text-base font-semibold",
    }
}

fn section_id_of(prefix: &str, index: usize) -> String {
    format!("{prefix}-section-{index}")
}

fn section_top_of(prefix: &str, index: usize) -> f64 {
    let found = document().get_element_by_id(&section_id_of(prefix, index));
    let section = found.and_then(|element| element.dyn_into::<HtmlElement>().ok());
    section.map_or(0.0, |section| f64::from(section.offset_top()))
}

fn active_at(prefix: &str, top: f64, share: f64) -> usize {
    let last = SECTIONS.len() - 1;
    if share >= 1.0 {
        return last;
    }
    let mut indexes = (0..SECTIONS.len()).rev();
    let reached = indexes.find(|index| section_top_of(prefix, *index) <= top + OFFSET);
    reached.unwrap_or(0)
}

fn section_view(prefix: &str, index: usize, section: &'static Section) -> impl IntoView + use<> {
    let id = section_id_of(prefix, index);
    view! {
        <section id=id class="flex flex-col gap-2 pb-7">
            <h3 class=heading_class_of(section)>{section.title}</h3>
            <p class="text-muted-foreground text-sm leading-6">{section.body}</p>
        </section>
    }
}

#[component]
pub fn Editor08() -> impl IntoView {
    let page_id = StoredValue::new(use_id());
    let page = NodeRef::<leptos::html::Div>::new();
    let active = RwSignal::new(0_usize);
    let share = RwSignal::new(0.0_f64);
    let minutes = minutes_of(total_words());
    let follow = move |_| {
        let Some(page) = page.get_untracked() else {
            return;
        };
        let top = f64::from(page.scroll_top());
        let height = f64::from(page.scroll_height());
        let visible = f64::from(page.client_height());
        let next_share = share_of(top, height, visible);
        share.set(next_share);
        active.set(active_at(&page_id.get_value(), top, next_share));
    };
    let open_section = move |index: usize| {
        let Some(page) = page.get_untracked() else {
            return;
        };
        let top = section_top_of(&page_id.get_value(), index) - 20.0;
        page.set_scroll_top(top.max(0.0) as i32);
    };
    let prefix = page_id.get_value();
    let sections = SECTIONS.iter().enumerate();
    let sections = sections
        .map(|(index, section)| section_view(&prefix, index, section))
        .collect_view();
    let entry = move |(index, section): (usize, &'static Section)| {
        view! {
            <button
                type="button"
                class=ENTRY
                data-nested=section.is_nested.then_some("true")
                aria-current=move || (active.get() == index).then_some("true")
                on:click=move |_| open_section(index)
            >
                <span class="min-w-0 flex-1 truncate">{section.title}</span>
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {seconds_text_of(section)}
                </span>
            </button>
        }
    };
    let entries = SECTIONS.iter().enumerate().map(entry).collect_view();
    view! {
        <section
            aria-label="Document with an outline"
            class=cn(
                &[CARD, "grid w-full max-w-3xl overflow-hidden md:grid-cols-[1fr_14rem]"],
            )
        >
            <div class="min-w-0">
                <div class="bg-foreground/[0.06] h-0.5">
                    <div
                        class="bg-primary h-full origin-left"
                        style=move || format!("transform:scaleX({:.3})", share.get())
                    ></div>
                </div>
                <div
                    id=page_id.get_value()
                    node_ref=page
                    tabindex="0"
                    role="region"
                    aria-label="Compost handbook"
                    class=PAGE
                    on:scroll=follow
                >
                    {sections}
                </div>
            </div>
            <aside class="bg-foreground/[0.03] order-first flex flex-col gap-3 p-3 md:order-last">
                <div class="text-muted-foreground flex items-center gap-1.5 px-2 pt-1 text-xs tabular-nums">
                    <ClockIcon class="size-3.5" />
                    {count_of(minutes, "minute", None)}
                    ", "
                    {count_of(total_words(), "word", None)}
                </div>
                <nav aria-label="Outline" class="flex flex-col">
                    <h4 class="text-muted-foreground flex items-center gap-1.5 px-2 pb-1 text-xs">
                        <ListTreeIcon class="size-3.5" />
                        "Outline"
                    </h4>
                    {entries}
                </nav>
                <p class="text-muted-foreground mt-auto px-2 pb-1 text-xs tabular-nums">
                    {move || left_text_of(share.get())}
                </p>
            </aside>
        </section>
    }
}
