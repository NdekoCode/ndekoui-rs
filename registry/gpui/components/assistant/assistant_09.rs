use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon, FileTextIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::bubble::{Bubble, Thinking};
use super::parts::panel::{PanelCard, enter_look, hint_look, pick_look, use_delay, well_look};

const READ_MS: u64 = 1_100;

fn cite_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary)
        .ml_1()
        .flex()
        .h_5()
        .cursor_pointer()
        .items_center()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().primary.opacity(0.2)))
        .focus_visible(|look| look.ring(px(2.0), theme().ring.opacity(0.4)))
}

#[derive(Clone)]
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

#[derive(Clone)]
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

fn line_look_of(is_cited: bool) -> Look {
    if is_cited {
        return Look::new()
            .bg(theme().primary.opacity(0.15))
            .mx_neg_1p5()
            .rounded(theme().radius_sm)
            .px_1p5()
            .transition(Moves::COLORS, 300, Curve::Default);
    }
    Look::new()
        .mx_neg_1p5()
        .rounded(theme().radius_sm)
        .px_1p5()
        .transition(Moves::COLORS, 300, Curve::Default)
}

fn question_look_of(is_picked: bool) -> Look {
    let base = Look::new()
        .cursor_pointer()
        .px_2p5()
        .py_1p5()
        .text_size(px(13.0));
    if is_picked {
        return cn([
            pick_look(),
            base,
            Look::new().bg(theme().primary.opacity(0.1)),
        ]);
    }
    cn([
        pick_look(),
        base,
        Look::new()
            .bg(theme().foreground.opacity(0.05))
            .hover(|look| look.bg(theme().foreground.opacity(0.1))),
    ])
}

fn page_line_of(page: usize) -> String {
    let number = page + 1;
    format!("Page {number} of {}", PAGES.len())
}

fn first_place_of(question: usize) -> Option<Place> {
    let first = QUESTIONS[question].claims.first();
    first.map(|claim| claim.place)
}

pub struct Assistant09 {
    key: Key,
}

component!(Assistant09);
ndekoui_gpui::default_new!(Assistant09);

#[allow(dead_code)]
impl Assistant09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Assistant09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let asked = use_signal(window, cx, || None::<usize>);
        let is_reading = use_signal(window, cx, || false);
        let page = use_signal(window, cx, || 0_usize);
        let cited = use_signal(window, cx, || None::<Place>);
        let current = page();

        let show = {
            let cited = cited.clone();
            let page = page.clone();
            move |place: Place| {
                page.set(place.page);
                cited.set(Some(place));
            }
        };
        use_delay(window, cx, is_reading, READ_MS, {
            let asked = asked.clone();
            let is_reading = is_reading.clone();
            let show = show.clone();
            move || {
                is_reading.set(false);
                let question = *asked.peek();
                let place = question.and_then(first_place_of);
                if let Some(place) = place {
                    show(place);
                }
            }
        });

        PanelCard::new()
            .look(Look::new().max_w(rems(48.0)))
            .title("Ask the lease")
            .hint("Each answer names its page. Press the page to read the line itself.")
            .note("Fictional document, prepared answers.")
            .child(
                div()
                    .look(Look::new().grid().gap_5().md(|look| look.grid_cols(2)))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_4())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().gap_1p5())
                                    .children(
                                        QUESTIONS
                                            .iter()
                                            .enumerate()
                                            .map(|(index, question)| {
                                                html::button()
                                                    .key(question.ask)
                                                    .look(question_look_of(asked() == Some(index)))
                                                    .aria_pressed(asked() == Some(index))
                                                    .on_click({
                                                        let asked = asked.clone();
                                                        let cited = cited.clone();
                                                        let is_reading = is_reading.clone();
                                                        move |_| {
                                                            asked.set(Some(index));
                                                            cited.set(None);
                                                            is_reading.set(true);
                                                        }
                                                    })
                                                    .child(question.ask)
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_h_32().flex_col().gap_3())
                                    .when(
                                        asked().is_none(),
                                        |parent| {
                                            parent
                                                .child(
                                                    div().look(hint_look()).child("Choose a question to start."),
                                                )
                                        },
                                    )
                                    .when(
                                        is_reading(),
                                        |parent| {
                                            parent.child(Thinking::new().label("Reading 4 pages"))
                                        },
                                    )
                                    .when_some(
                                        asked().filter(|_| !is_reading()),
                                        |parent, index| {
                                            parent
                                                .child(
                                                    Bubble::new()
                                                        .key(index)
                                                        .children(
                                                            QUESTIONS[index]
                                                                .claims
                                                                .iter()
                                                                .map(|claim| {
                                                                    html::inline()
                                                                        .id(claim.text)
                                                                        .look(Look::new().mb_1p5())
                                                                        .child(claim.text)
                                                                        .child(
                                                                            html::button()
                                                                                .look(cite_look())
                                                                                .aria_label(
                                                                                    format!("Show the line on page {}", claim.place.page + 1),
                                                                                )
                                                                                .on_click({
                                                                                    let claim = claim.clone();
                                                                                    let show = show.clone();
                                                                                    move |_| show(claim.place)
                                                                                })
                                                                                .child(format!("Page {}", claim.place.page + 1)),
                                                                        )
                                                                }),
                                                        )
                                                        .when(
                                                            QUESTIONS[index].claims.is_empty(),
                                                            |parent| parent.child(div().child(NOT_FOUND)),
                                                        ),
                                                )
                                        },
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                cn([
                                    well_look(),
                                    Look::new().flex().flex_col().gap_2().p_2(),
                                ]),
                            )
                            .role(Role::Region)
                            .aria_label("Lease")
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1().pl_1p5())
                                    .child(
                                        FileTextIcon::new()
                                            .look(
                                                Look::new().text_color(theme().muted_foreground).size_4(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("lease-mill-street.pdf"),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::IconSm)
                                            .variant(ButtonVariant::Ghost)
                                            .aria_label("Previous page")
                                            .disabled(current == 0)
                                            .focusable_when_disabled(true)
                                            .on_click({
                                                let current = current.clone();
                                                let page = page.clone();
                                                move |_| page.set(current.saturating_sub(1))
                                            })
                                            .child(ChevronLeftIcon::new()),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::IconSm)
                                            .variant(ButtonVariant::Ghost)
                                            .aria_label("Next page")
                                            .disabled(current == LAST_PAGE)
                                            .focusable_when_disabled(true)
                                            .on_click({
                                                let current = current.clone();
                                                move |_| page.set((current + 1).min(LAST_PAGE))
                                            })
                                            .child(ChevronRightIcon::new()),
                                    ),
                            )
                            .child(
                                div()
                                    .id(current)
                                    .look(
                                        cn([
                                            enter_look(),
                                            Look::new()
                                                .bg(theme().card)
                                                .flex()
                                                .min_h_56()
                                                .flex_col()
                                                .gap_3()
                                                .rounded(theme().radius_md)
                                                .p_5()
                                                .text_size(px(13.0))
                                                .line_height(relative(1.625)),
                                        ]),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .child(PAGES[current].title),
                                    )
                                    .children(
                                        PAGES[current]
                                            .lines
                                            .iter()
                                            .enumerate()
                                            .map(|(line, text)| {
                                                div()
                                                    .id(line)
                                                    .look(
                                                        line_look_of(cited() == Some(Place { page: current, line })),
                                                    )
                                                    .child(*text)
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        cn([hint_look(), Look::new().text_center().tabular()]),
                                    )
                                    .child(page_line_of(current)),
                            ),
                    ),
            )
    }
}
