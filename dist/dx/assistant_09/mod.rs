use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon, FileTextIcon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::bubble::{Bubble, Thinking};
use self::parts::panel::{ENTER, HINT, PICK, PanelCard, WELL, use_delay};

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
pub fn Assistant09() -> Element {
    let mut asked = use_signal(|| None::<usize>);
    let mut is_reading = use_signal(|| false);
    let mut page = use_signal(|| 0_usize);
    let mut cited = use_signal(|| None::<Place>);
    let current = page();

    let mut show = move |place: Place| {
        page.set(place.page);
        cited.set(Some(place));
    };
    use_delay(is_reading, READ_MS, move || {
        is_reading.set(false);
        let question = *asked.peek();
        let place = question.and_then(first_place_of);
        if let Some(place) = place {
            show(place);
        }
    });

    rsx! {
        PanelCard {
            class: "max-w-3xl",
            title: "Ask the lease",
            hint: "Each answer names its page. Press the page to read the line itself.",
            note: "Fictional document, prepared answers.",
            div { class: "grid gap-5 md:grid-cols-2",
                div { class: "flex min-w-0 flex-col gap-4",
                    div { class: "flex flex-wrap gap-1.5",
                        for (index, question) in QUESTIONS.iter().enumerate() {
                            button {
                                key: "{question.ask}",
                                r#type: "button",
                                aria_pressed: "{asked() == Some(index)}",
                                class: question_class_of(asked() == Some(index)),
                                onclick: move |_| {
                                    asked.set(Some(index));
                                    cited.set(None);
                                    is_reading.set(true);
                                },
                                "{question.ask}"
                            }
                        }
                    }
                    div { "aria-live": "polite", class: "flex min-h-32 flex-col gap-3",
                        if asked().is_none() {
                            p { class: HINT, "Choose a question to start." }
                        }
                        if is_reading() {
                            Thinking { label: "Reading 4 pages" }
                        }
                        if let Some(index) = asked().filter(|_| !is_reading()) {
                            Bubble { key: "{index}",
                                for claim in QUESTIONS[index].claims {
                                    p { key: "{claim.text}", class: "mb-1.5",
                                        "{claim.text}"
                                        button {
                                            r#type: "button",
                                            class: CITE,
                                            aria_label: "Show the line on page {claim.place.page + 1}",
                                            onclick: move |_| show(claim.place),
                                            "Page {claim.place.page + 1}"
                                        }
                                    }
                                }
                                if QUESTIONS[index].claims.is_empty() {
                                    p { {NOT_FOUND} }
                                }
                            }
                        }
                    }
                }
                section { "aria-label": "Lease", class: cn(&[WELL, "flex flex-col gap-2 p-2"]),
                    div { class: "flex items-center gap-1 ps-1.5",
                        FileTextIcon { class: "text-muted-foreground size-4" }
                        span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "lease-mill-street.pdf" }
                        Button {
                            size: ButtonSize::IconSm,
                            variant: ButtonVariant::Ghost,
                            aria_label: "Previous page",
                            disabled: current == 0,
                            focusable_when_disabled: true,
                            onclick: move |_| page.set(current.saturating_sub(1)),
                            ChevronLeftIcon {}
                        }
                        Button {
                            size: ButtonSize::IconSm,
                            variant: ButtonVariant::Ghost,
                            aria_label: "Next page",
                            disabled: current == LAST_PAGE,
                            focusable_when_disabled: true,
                            onclick: move |_| page.set((current + 1).min(LAST_PAGE)),
                            ChevronRightIcon {}
                        }
                    }
                    article { key: "{current}", class: cn(&[ENTER, "bg-card flex min-h-56 flex-col gap-3 rounded-md p-5 text-[13px] leading-relaxed"]),
                        h4 { class: "font-medium", "{PAGES[current].title}" }
                        for (line, text) in PAGES[current].lines.iter().enumerate() {
                            p { key: "{line}", class: line_class_of(cited() == Some(Place { page: current, line })), "{text}" }
                        }
                    }
                    p { "aria-live": "polite", class: cn(&[HINT, "text-center tabular-nums"]), {page_line_of(current)} }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
