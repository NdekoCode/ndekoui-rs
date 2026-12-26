use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BookmarkIcon, CalendarCheckIcon, CheckIcon, MapPinIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::bubble::Bubble;
use super::parts::panel::{ENTER, HINT, PanelCard, WELL};
use super::parts::picture::Picture;

const FACT: &str = "bg-foreground/[0.04] flex flex-col rounded-md px-2 py-1.5";

struct Home {
    name: &'static str,
    place: &'static str,
    price: u32,
    rooms: u32,
    size: u32,
    walk: u32,
    seed: u32,
    reason: &'static str,
}

static HOMES: [Home; 3] = [
    Home {
        name: "Harbour loft",
        place: "Quay Street",
        price: 1_480,
        rooms: 2,
        size: 64,
        walk: 6,
        seed: 11,
        reason: "Closest to the station",
    },
    Home {
        name: "Garden flat",
        place: "Elm Row",
        price: 1_320,
        rooms: 3,
        size: 71,
        walk: 14,
        seed: 24,
        reason: "Has the garden you asked for",
    },
    Home {
        name: "Top floor studio",
        place: "Mill Lane",
        price: 990,
        rooms: 1,
        size: 38,
        walk: 9,
        seed: 37,
        reason: "Well below your limit",
    },
];

const REFINES: [(&str, &str); 3] = [
    ("cheap", "Under 1,400"),
    ("rooms", "Two rooms or more"),
    ("near", "Ten minutes to the station"),
];

fn fits(home: &Home, refine: &str) -> bool {
    match refine {
        "cheap" => home.price < 1_400,
        "rooms" => home.rooms >= 2,
        "near" => home.walk <= 10,
        _ => true,
    }
}

fn homes_for(refine: Option<&'static str>) -> Vec<usize> {
    let wanted = refine.unwrap_or_default();
    let indexes = 0..HOMES.len();
    indexes
        .filter(|index| fits(&HOMES[*index], wanted))
        .collect()
}

fn reply_of(refine: Option<&'static str>) -> String {
    let count = homes_for(refine).len();
    let homes = count_of(count, "home", None);
    if refine.is_none() {
        return format!("I found {homes} near the harbour that are free in August.");
    }
    format!("That leaves {homes}.")
}

fn label_of(refine: &str) -> &'static str {
    let found = REFINES.iter().find(|(value, _)| *value == refine);
    found.map_or("", |(_, label)| label)
}

fn price_of(amount: u32) -> String {
    let thousands = amount / 1_000;
    let rest = amount % 1_000;
    if thousands == 0 {
        return format!("${rest}");
    }
    format!("${thousands},{rest:03}")
}

fn visits_line_of(count: usize) -> String {
    if count == 0 {
        return "No visit asked yet".to_string();
    }
    let visits = count_of(count, "visit", None);
    format!("{visits} asked, the agency confirms by email")
}

fn save_label_of(name: &str, is_saved: bool) -> String {
    if is_saved {
        return format!("Remove {name} from saved");
    }
    format!("Save {name}")
}

fn save_class_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "bg-primary text-primary-foreground hover:bg-primary/90 absolute top-2 right-2";
    }
    "bg-card/90 hover:bg-card absolute top-2 right-2"
}

fn visit_label_of(is_asked: bool) -> &'static str {
    if is_asked {
        return "Visit asked";
    }
    "Ask for a visit"
}

fn visit_variant_of(is_asked: bool) -> ButtonVariant {
    if is_asked {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Outline
}

fn toggled(marks: [bool; 3], index: usize) -> [bool; 3] {
    let mut next = marks;
    next[index] = !next[index];
    next
}

fn marked(marks: [bool; 3]) -> usize {
    marks.into_iter().filter(|is_marked| *is_marked).count()
}

#[component]
fn HomeCard(index: usize, saved: RwSignal<[bool; 3]>, asked: RwSignal<[bool; 3]>) -> impl IntoView {
    let home = &HOMES[index];
    let is_saved = move || saved.get()[index];
    let is_asked = move || asked.get()[index];
    let save_class = Signal::derive(move || save_class_of(is_saved()).to_string());
    let visit_variant = Signal::derive(move || visit_variant_of(is_asked()));
    let save = move |_: ev::MouseEvent| {
        let next = toggled(saved.get_untracked(), index);
        saved.set(next);
    };
    let visit = move |_: ev::MouseEvent| {
        let next = toggled(asked.get_untracked(), index);
        asked.set(next);
    };
    view! {
        <article class=cn(
            &[WELL, ENTER, "flex w-60 shrink-0 snap-start flex-col overflow-hidden"],
        )>
            <div class="relative">
                <Picture seed=home.seed label=home.name class="aspect-[16/10] w-full" />
                <Button
                    size=ButtonSize::IconSm
                    variant=ButtonVariant::Ghost
                    class=save_class
                    attr:aria-pressed=move || is_saved().to_string()
                    attr:aria-label=move || save_label_of(home.name, is_saved())
                    on_click=save
                >
                    <BookmarkIcon />
                </Button>
            </div>
            <div class="flex flex-1 flex-col gap-2.5 p-3">
                <div>
                    <div class="flex items-baseline justify-between gap-2">
                        <h4 class="truncate text-[13px] font-medium">{home.name}</h4>
                        <span class="text-[13px] tabular-nums">{price_of(home.price)}</span>
                    </div>
                    <p class=cn(&[HINT, "flex items-center gap-1"])>
                        <MapPinIcon class="size-3" />
                        {home.place}
                    </p>
                </div>
                <dl class="grid grid-cols-3 gap-1 text-xs">
                    <div class=FACT>
                        <dt class="text-muted-foreground">"Rooms"</dt>
                        <dd class="font-medium tabular-nums">{home.rooms}</dd>
                    </div>
                    <div class=FACT>
                        <dt class="text-muted-foreground">"Size"</dt>
                        <dd class="font-medium tabular-nums">{format!("{} m²", home.size)}</dd>
                    </div>
                    <div class=FACT>
                        <dt class="text-muted-foreground">"Station"</dt>
                        <dd class="font-medium tabular-nums">{format!("{} min", home.walk)}</dd>
                    </div>
                </dl>
                <p class="text-xs text-pretty">{home.reason}</p>
                <Button
                    class="mt-auto w-full"
                    variant=visit_variant
                    attr:aria-pressed=move || is_asked().to_string()
                    on_click=visit
                >
                    <Show when=is_asked fallback=|| view! { <CalendarCheckIcon /> }>
                        <CheckIcon />
                    </Show>
                    {move || visit_label_of(is_asked())}
                </Button>
            </div>
        </article>
    }
}

#[component]
pub fn Assistant10() -> impl IntoView {
    let refine = RwSignal::new(None::<&'static str>);
    let saved = RwSignal::new([false; 3]);
    let asked = RwSignal::new([false; 3]);
    let question = move || {
        let value = refine.get()?;
        Some(view! { <Bubble is_mine=true>{label_of(value)}</Bubble> })
    };
    let reply = move || {
        let text = reply_of(refine.get());
        view! { <Bubble>{text}</Bubble> }
    };
    let show_all = move |_: ev::MouseEvent| refine.set(None);
    let options = move || {
        let current = refine.get();
        let left = REFINES
            .into_iter()
            .filter(move |(value, _)| current != Some(*value));
        let options = left.map(move |(value, label)| {
            let choose = move |_: ev::MouseEvent| refine.set(Some(value));
            view! {
                <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=choose>
                    {label}
                </Button>
            }
        });
        options.collect_view()
    };
    let summary = move || {
        let saved_count = marked(saved.get());
        let visits = visits_line_of(marked(asked.get()));
        format!("{saved_count} saved. {visits}.")
    };

    view! {
        <PanelCard
            class="max-w-2xl"
            title="Find a home"
            note="Fictional homes and drawn pictures."
        >
            <div aria-live="polite" class="flex flex-col gap-3">
                <Bubble is_mine=true>
                    "Something near the harbour, free in August, up to 1,500 a month."
                </Bubble>
                {question}
                {reply}
            </div>
            <div
                class="-mx-4 flex snap-x gap-3 overflow-x-auto px-4 pb-1 [scroll-padding-inline:1rem] sm:-mx-5 sm:px-5 sm:[scroll-padding-inline:1.25rem]"
                tabindex="0"
                role="group"
                aria-label="Homes found"
            >
                <For each=move || homes_for(refine.get()) key=|index| *index let:index>
                    <HomeCard index=index saved=saved asked=asked />
                </For>
            </div>
            <div class="flex flex-wrap items-center gap-1.5">
                <Show when=move || refine.get().is_some()>
                    <Button size=ButtonSize::Sm variant=ButtonVariant::Ghost on_click=show_all>
                        "Show all three"
                    </Button>
                </Show>
                {options}
            </div>
            <p aria-live="polite" class=HINT>
                {summary}
            </p>
        </PanelCard>
    }
}
