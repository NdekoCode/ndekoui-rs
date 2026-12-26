use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon, FileTextIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::bubble::{Bubble, Thinking};
use super::parts::panel::{ENTER, HINT, PICK, PanelCard, WELL, use_delay};

const READ_MS: u64 = 1_100;

const CITE: &str = "bg-primary/10 text-primary hover:bg-primary/20 focus-visible:ring-ring/40 ms-1 inline-flex h-5 cursor-pointer items-center rounded-md px-1.5 align-middle text-xs font-medium tabular-nums transition-colors duration-150 outline-none focus-visible:ring-2";

struct Page {
    title: &'static str,
    lines: [&'static str; 3],
}

static PAGES: [Page; 4] = [
    Page {
        title: "1. The rooms",
        lines: [
            "The lease covers the ground floor and the cellar.",
            "The yard is shared with the bakery next door.",
            "Bicycles are kept in the yard, never in the hall.",
        ],
    },
    Page {
        title: "2. Rent",
        lines: [
            "The rent is 1,450 a month, paid on the first.",
            "It rises once a year, by 2 percent at most.",
            "Heating is included from October to April.",
        ],
    },
    Page {
        title: "3. Repairs",
        lines: [
            "The owner repairs the roof, the walls and the pipes.",
            "The tenant replaces broken windows within ten days.",
            "Small holes in the walls are filled before leaving.",
        ],
    },
    Page {
        title: "4. Leaving",
        lines: [
            "Either side gives three months of notice in writing.",
            "The deposit is returned within thirty days.",
            "Shelves fixed by the tenant may stay if both agree.",
        ],
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
struct Place {
    page: usize,
    line: usize,
}

struct Claim {
    text: &'static str,
    place: Place,
}

struct Question {
    ask: &'static str,
    claims: &'static [Claim],
}

static QUESTIONS: [Question; 4] = [
    Question {
        ask: "How much notice do I give?",
        claims: &[
            Claim {
                text: "Three months, in writing.",
                place: Place { page: 3, line: 0 },
            },
            Claim {
                text: "Your deposit then comes back within thirty days.",
                place: Place { page: 3, line: 1 },
            },
        ],
    },
    Question {
        ask: "Can the rent go up?",
        claims: &[Claim {
            text: "Yes, once a year and by 2 percent at most.",
            place: Place { page: 1, line: 1 },
        }],
    },
    Question {
        ask: "Who pays for a broken window?",
        claims: &[
            Claim {
                text: "You do, within ten days.",
                place: Place { page: 2, line: 1 },
            },
            Claim {
                text: "The owner covers the roof, the walls and the pipes.",
                place: Place { page: 2, line: 0 },
            },
        ],
    },
    Question {
        ask: "May I keep a dog?",
        claims: &[],
    },
];

const LAST_PAGE: usize = PAGES.len() - 1;

const NOT_FOUND: &str = "The lease does not say. I read the four pages and found nothing about animals, so ask the owner.";

fn line_class_of(is_cited: bool) -> &'static str {
    if is_cited {
        return "bg-primary/15 -mx-1.5 rounded-sm px-1.5 transition-colors duration-300";
    }
    "-mx-1.5 rounded-sm px-1.5 transition-colors duration-300"
}

fn question_class_of(is_picked: bool) -> String {
    let base = "cursor-pointer px-2.5 py-1.5 text-[13px]";
    if is_picked {
        return cn(&[PICK, base, "bg-primary/10"]);
    }
    cn(&[PICK, base, "bg-foreground/5 hover:bg-foreground/10"])
}

fn page_line_of(page: usize) -> String {
    let number = page + 1;
    format!("Page {number} of {}", PAGES.len())
}

fn first_place_of(question: usize) -> Option<Place> {
    let first = QUESTIONS[question].claims.first();
    first.map(|claim| claim.place)
}

#[component]
pub fn Assistant09() -> impl IntoView {
    let asked = RwSignal::new(None::<usize>);
    let is_reading = RwSignal::new(false);
    let page = RwSignal::new(0_usize);
    let cited = RwSignal::new(None::<Place>);

    let show = move |place: Place| {
        page.set(place.page);
        cited.set(Some(place));
    };
    use_delay(is_reading, READ_MS, move || {
        is_reading.set(false);
        let place = asked.get_untracked().and_then(first_place_of);
        if let Some(place) = place {
            show(place);
        }
    });

    let is_first = Signal::derive(move || page.get() == 0);
    let is_last = Signal::derive(move || page.get() == LAST_PAGE);
    let previous = move |_: ev::MouseEvent| {
        page.update(|current| *current = current.saturating_sub(1));
    };
    let next = move |_: ev::MouseEvent| {
        page.update(|current| *current = (*current + 1).min(LAST_PAGE));
    };
    let questions = QUESTIONS.iter().enumerate().map(move |(index, question)| {
        let is_picked = move || asked.get() == Some(index);
        let choose = move |_: ev::MouseEvent| {
            asked.set(Some(index));
            cited.set(None);
            is_reading.set(true);
        };
        view! {
            <button
                type="button"
                aria-pressed=move || is_picked().to_string()
                class=move || question_class_of(is_picked())
                on:click=choose
            >
                {question.ask}
            </button>
        }
    });
    let claim_view = move |claim: &'static Claim| {
        let number = claim.place.page + 1;
        view! {
            <p class="mb-1.5">
                {claim.text}
                <button
                    type="button"
                    class=CITE
                    aria-label=format!("Show the line on page {number}")
                    on:click=move |_| show(claim.place)
                >
                    {format!("Page {number}")}
                </button>
            </p>
        }
    };
    let answer = move || {
        let index = asked.get()?;
        if is_reading.get() {
            return None;
        }
        let claims = QUESTIONS[index].claims;
        let lines = claims.iter().map(claim_view);
        let lines = lines.collect_view();
        let missing = claims.is_empty().then(|| view! { <p>{NOT_FOUND}</p> });
        Some(view! { <Bubble>{lines} {missing}</Bubble> })
    };
    let sheet = move || {
        let current = page.get();
        let lines = PAGES[current].lines.into_iter().enumerate();
        let lines = lines.map(move |(line, text)| {
            let place = Place {
                page: current,
                line,
            };
            view! { <p class=move || line_class_of(cited.get() == Some(place))>{text}</p> }
        });
        view! {
            <article class=cn(
                &[
                    ENTER,
                    "bg-card flex min-h-56 flex-col gap-3 rounded-md p-5 text-[13px] leading-relaxed",
                ],
            )>
                <h4 class="font-medium">{PAGES[current].title}</h4>
                {lines.collect_view()}
            </article>
        }
    };

    view! {
        <PanelCard
            class="max-w-3xl"
            title="Ask the lease"
            hint="Each answer names its page. Press the page to read the line itself."
            note="Fictional document, prepared answers."
        >
            <div class="grid gap-5 md:grid-cols-2">
                <div class="flex min-w-0 flex-col gap-4">
                    <div class="flex flex-wrap gap-1.5">{questions.collect_view()}</div>
                    <div aria-live="polite" class="flex min-h-32 flex-col gap-3">
                        <Show when=move || asked.get().is_none()>
                            <p class=HINT>"Choose a question to start."</p>
                        </Show>
                        <Show when=move || is_reading.get()>
                            <Thinking label="Reading 4 pages" />
                        </Show>
                        {answer}
                    </div>
                </div>
                <section aria-label="Lease" class=cn(&[WELL, "flex flex-col gap-2 p-2"])>
                    <div class="flex items-center gap-1 ps-1.5">
                        <FileTextIcon class="text-muted-foreground size-4" />
                        <span class="min-w-0 flex-1 truncate text-[13px] font-medium">
                            "lease-mill-street.pdf"
                        </span>
                        <Button
                            size=ButtonSize::IconSm
                            variant=ButtonVariant::Ghost
                            attr:aria-label="Previous page"
                            disabled=is_first
                            focusable_when_disabled=true
                            on_click=previous
                        >
                            <ChevronLeftIcon />
                        </Button>
                        <Button
                            size=ButtonSize::IconSm
                            variant=ButtonVariant::Ghost
                            attr:aria-label="Next page"
                            disabled=is_last
                            focusable_when_disabled=true
                            on_click=next
                        >
                            <ChevronRightIcon />
                        </Button>
                    </div>
                    {sheet}
                    <p aria-live="polite" class=cn(&[HINT, "text-center tabular-nums"])>
                        {move || page_line_of(page.get())}
                    </p>
                </section>
            </div>
        </PanelCard>
    }
}
