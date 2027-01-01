use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowLeftIcon, CalendarIcon, PackageIcon, UsersIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::bubble::{Bubble, Thinking};
use super::parts::panel::{PanelCard, enter_look, use_delay, well_look};

const REPLY_MS: u64 = 900;

fn chip_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .cursor_pointer()
        .rounded(theme().radius_md)
        .px_3()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.1)))
        .focus_visible(|look| look.ring(px(2.0), theme().ring.opacity(0.4)))
        .active(|look| look.scale(0.98))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

#[derive(Clone)]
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

struct PageIcon {
    key: Key,
    value: String,
}

component!(PageIcon);

impl PageIcon {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
}

impl RenderOnce for PageIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { value, .. } = self;

        match value.as_str() {
            "calendar" => CalendarIcon::new().into_any_element(),
            "contacts" => UsersIcon::new().into_any_element(),
            _ => PackageIcon::new().into_any_element(),
        }
    }
}

pub struct Assistant02 {
    key: Key,
}

component!(Assistant02);
ndekoui_gpui::default_new!(Assistant02);

#[allow(dead_code)]
impl Assistant02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Assistant02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let place = use_signal(window, cx, || "orders".to_string());
        let asked = use_signal(window, cx, || 0_usize);
        let phase = use_signal(window, cx, || Phase::Idle);
        let is_waiting = use_signal(window, cx, || false);
        let value = place();
        let page = page_of(&value);
        let step = phase();
        let suggestion = &page.suggestions[asked()];

        use_delay(window, cx, is_waiting, REPLY_MS, {
            let is_waiting = is_waiting.clone();
            let phase = phase.clone();
            move || {
                is_waiting.set(false);
                phase.set(Phase::Answered);
            }
        });

        let reset = {
            let is_waiting = is_waiting.clone();
            let phase = phase.clone();
            move || {
                is_waiting.set(false);
                phase.set(Phase::Idle);
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(28.0)))
            .title("What can I ask?")
            .hint("The suggestions follow the page you are on.")
            .note("Simulated answers about a fictional shop.")
            .child(
                Segments::new()
                    .value(value.clone())
                    .segments(page_segments())
                    .label("Page")
                    .on_value_change({
                        let asked = asked.clone();
                        let reset = reset.clone();
                        move |next: String| {
                            place.set(next);
                            asked.set(0);
                            reset();
                        }
                    }),
            )
            .children([value.clone()].into_iter().map(|shown_page| {
                div()
                    .id(shown_page)
                    .look(cn([
                        well_look(),
                        enter_look(),
                        Look::new().flex().flex_col().gap_2().p_3(),
                    ]))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .svg_look(|look| look.size_4()),
                            )
                            .child(PageIcon::new().value(value.clone()))
                            .child(page.line),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .role(Role::List)
                            .children(
                                page.rows.into_iter().map(|row| {
                                    div().id(row).look(Look::new().truncate()).child(row)
                                }),
                            ),
                    )
            }))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .empty(|look| look.hidden()),
                    )
                    .when(step != Phase::Idle, |parent| {
                        parent.child(
                            Bubble::new()
                                .key(format!("ask-{}", suggestion.ask))
                                .is_mine(true)
                                .child(suggestion.ask),
                        )
                    })
                    .when(step == Phase::Thinking, |parent| {
                        parent.child(Thinking::new().label("Reading the page"))
                    })
                    .when(step == Phase::Answered, |parent| {
                        parent.child(
                            Bubble::new()
                                .key(format!("reply-{}", suggestion.ask))
                                .child(suggestion.reply),
                        )
                    }),
            )
            .when(step != Phase::Thinking, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .min_h_7()
                                        .items_center()
                                        .justify_between()
                                        .gap_2(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(heading_of(step)),
                                )
                                .when(step == Phase::Answered, |parent| {
                                    parent.child(
                                        Button::new()
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Ghost)
                                            .on_click(move |_| reset())
                                            .child(ArrowLeftIcon::new())
                                            .child("Start over"),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_wrap().gap_1p5())
                                .children(page.suggestions.iter().enumerate().filter_map(
                                    |(index, option)| {
                                        (step == Phase::Idle || index != asked()).then(|| {
                                            html::button()
                                                .key(option.ask)
                                                .look(cn([chip_look(), enter_look()]))
                                                .on_click({
                                                    let asked = asked.clone();
                                                    let is_waiting = is_waiting.clone();
                                                    let phase = phase.clone();
                                                    move |_| {
                                                        asked.set(index);
                                                        phase.set(Phase::Thinking);
                                                        is_waiting.set(true);
                                                    }
                                                })
                                                .child(option.ask)
                                        })
                                    },
                                )),
                        ),
                )
            })
    }
}
