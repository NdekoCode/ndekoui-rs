use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowLeftIcon, CalendarIcon, PackageIcon, UsersIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::bubble::{Bubble, Thinking};
use super::parts::panel::{ENTER, PanelCard, WELL, use_delay};

const REPLY_MS: u64 = 900;

const CHIP: &str = "bg-foreground/5 hover:bg-foreground/10 focus-visible:ring-ring/40 cursor-pointer rounded-md px-3 py-2 text-start text-[13px] transition-[background-color,scale] duration-150 outline-none focus-visible:ring-2 active:scale-[0.98] motion-reduce:active:scale-100";

struct Suggestion {
    ask: &'static str,
    reply: &'static str,
}

struct Page {
    value: &'static str,
    label: &'static str,
    line: &'static str,
    rows: [&'static str; 3],
    suggestions: [Suggestion; 4],
}

static PAGES: [Page; 3] = [
    Page {
        value: "orders",
        label: "Orders",
        line: "Three orders wait to be packed.",
        rows: [
            "Order 2041, two mugs",
            "Order 2042, one lamp",
            "Order 2043, six plates",
        ],
        suggestions: [
            Suggestion {
                ask: "Which order leaves first?",
                reply: "Order 2042. Its parcel is collected at 14:00, the two others at 17:00.",
            },
            Suggestion {
                ask: "Print the three labels",
                reply: "The three labels are ready as one file. Check the address of order 2043, it has no house number.",
            },
            Suggestion {
                ask: "Is anything out of stock?",
                reply: "Nothing in these orders. Plates drop to four after order 2043.",
            },
            Suggestion {
                ask: "Write a note for a late parcel",
                reply: "Your parcel left a day late. It arrives on Thursday, and the shipping is on us.",
            },
        ],
    },
    Page {
        value: "calendar",
        label: "Calendar",
        line: "Your Thursday has two free hours.",
        rows: [
            "09:30 Team review",
            "11:00 Call with Halden Prints",
            "15:00 Workshop visit",
        ],
        suggestions: [
            Suggestion {
                ask: "Find an hour for deep work",
                reply: "12:30 to 13:30 is free and nobody else has asked for it.",
            },
            Suggestion {
                ask: "Prepare the 11:00 call",
                reply: "Last time you agreed on a sample by Friday. It was sent on Wednesday and not yet confirmed.",
            },
            Suggestion {
                ask: "Move the visit to Friday",
                reply: "Friday at 15:00 is free for the three of you. I can send the change when you confirm.",
            },
            Suggestion {
                ask: "What did I miss yesterday?",
                reply: "One meeting: the budget review. It was moved to next week before it started.",
            },
        ],
    },
    Page {
        value: "contacts",
        label: "Contacts",
        line: "Two people wait for an answer.",
        rows: [
            "Mara Lind, Halden Prints",
            "Jonas Berg, Oak and Pine",
            "Ida Holm, Studio Fjord",
        ],
        suggestions: [
            Suggestion {
                ask: "Who waits the longest?",
                reply: "Jonas Berg wrote four days ago about the new price list.",
            },
            Suggestion {
                ask: "Sum up my talks with Mara",
                reply: "Three calls this month: the paper sample, the delivery date, and a small discount she asked for.",
            },
            Suggestion {
                ask: "Find contacts seen twice",
                reply: "Ida Holm appears twice, with an old and a new address. The newer one was used last week.",
            },
            Suggestion {
                ask: "Suggest someone to call today",
                reply: "Ida Holm. Her yearly order usually comes in the first week of the month.",
            },
        ],
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Idle,
    Thinking,
    Answered,
}

fn page_of(value: &str) -> &'static Page {
    let found = PAGES.iter().find(|page| page.value == value);
    found.unwrap_or(&PAGES[0])
}

fn page_segments() -> Vec<Segment> {
    let pages = PAGES.iter();
    pages
        .map(|page| Segment::new(page.value, page.label))
        .collect()
}

fn heading_of(phase: Phase) -> &'static str {
    if phase == Phase::Answered {
        return "Ask next";
    }
    "Ask about this page"
}

fn page_icon(value: &str) -> AnyView {
    match value {
        "calendar" => view! { <CalendarIcon /> }.into_any(),
        "contacts" => view! { <UsersIcon /> }.into_any(),
        _ => view! { <PackageIcon /> }.into_any(),
    }
}

fn page_view(page: &'static Page) -> impl IntoView {
    let rows = page
        .rows
        .into_iter()
        .map(|row| view! { <li class="truncate">{row}</li> });
    view! {
        <div class=cn(&[WELL, ENTER, "flex flex-col gap-2 p-3"])>
            <p class="flex items-center gap-2 text-[13px] font-medium [&_svg]:size-4">
                {page_icon(page.value)} {page.line}
            </p>
            <ul class="text-muted-foreground flex flex-col gap-1 text-xs">{rows.collect_view()}</ul>
        </div>
    }
}

#[component]
pub fn Assistant02() -> impl IntoView {
    let place = RwSignal::new("orders".to_string());
    let asked = RwSignal::new(0_usize);
    let phase = RwSignal::new(Phase::Idle);
    let is_waiting = RwSignal::new(false);
    let page = move || place.with(|value| page_of(value));
    let suggestion = move || &page().suggestions[asked.get()];

    use_delay(is_waiting, REPLY_MS, move || {
        is_waiting.set(false);
        phase.set(Phase::Answered);
    });

    let reset = move || {
        is_waiting.set(false);
        phase.set(Phase::Idle);
    };
    let change_page = move |next: String| {
        place.set(next);
        asked.set(0);
        reset();
    };
    let start_over = move |_: ev::MouseEvent| reset();
    let is_step = move |step: Phase| phase.get() == step;
    let options = move || {
        let is_idle = is_step(Phase::Idle);
        let current = asked.get();
        let indexes = (0..4).filter(move |index| is_idle || *index != current);
        indexes.collect::<Vec<usize>>()
    };
    let chip = move |index: usize| {
        let label = page().suggestions[index].ask;
        let ask = move |_: ev::MouseEvent| {
            asked.set(index);
            phase.set(Phase::Thinking);
            is_waiting.set(true);
        };
        view! {
            <button type="button" class=cn(&[CHIP, ENTER]) on:click=ask>
                {label}
            </button>
        }
    };
    let chips = move || options().into_iter().map(chip).collect_view();

    view! {
        <PanelCard
            class="max-w-md"
            title="What can I ask?"
            hint="The suggestions follow the page you are on."
            note="Simulated answers about a fictional shop."
        >
            <Segments
                value=place
                segments=page_segments()
                label="Page"
                on_value_change=change_page
            />
            {move || page_view(page())}
            <div aria-live="polite" class="flex flex-col gap-3 empty:hidden">
                <Show when=move || !is_step(Phase::Idle)>
                    <Bubble is_mine=true>{move || suggestion().ask}</Bubble>
                </Show>
                <Show when=move || is_step(Phase::Thinking)>
                    <Thinking label="Reading the page" />
                </Show>
                <Show when=move || is_step(Phase::Answered)>
                    <Bubble>{move || suggestion().reply}</Bubble>
                </Show>
            </div>
            <Show when=move || !is_step(Phase::Thinking)>
                <div class="flex flex-col gap-2">
                    <div class="flex min-h-7 items-center justify-between gap-2">
                        <span class="text-muted-foreground text-xs">
                            {move || heading_of(phase.get())}
                        </span>
                        <Show when=move || is_step(Phase::Answered)>
                            <Button
                                size=ButtonSize::Sm
                                variant=ButtonVariant::Ghost
                                on_click=start_over
                            >
                                <ArrowLeftIcon />
                                "Start over"
                            </Button>
                        </Show>
                    </div>
                    <div class="flex flex-wrap gap-1.5">{chips}</div>
                </div>
            </Show>
        </PanelCard>
    }
}
