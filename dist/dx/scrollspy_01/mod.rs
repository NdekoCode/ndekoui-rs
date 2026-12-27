use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::page_moves::scroll_to_start;

use self::parts::reading::{Reading, TOP_GAP, follow, section_id_of};

struct Part {
    title: &'static str,
    is_inner: bool,
    text: &'static str,
}

const PARTS: [Part; 7] = [
    Part {
        title: "Before you start",
        is_inner: false,
        text: "A starter is flour and water that has learned to rise. Keep it in a glass jar, on a shelf where the warmth of the oven never reaches it.",
    },
    Part {
        title: "Choose the flour",
        is_inner: true,
        text: "Rye wakes up faster than wheat and forgives a missed day. Buy small bags, because old flour makes a tired starter that smells of paste.",
    },
    Part {
        title: "Weigh, never guess",
        is_inner: true,
        text: "Equal weights of flour and water give a paste that pours slowly from a spoon. A cup of flour can be a third heavier than the next one, so use a scale.",
    },
    Part {
        title: "The first week",
        is_inner: false,
        text: "Feed it once a day at the same hour. On the third day it may go flat and smell sharp. That is the moment most people throw it away, and it is one feeding from working.",
    },
    Part {
        title: "Signs of life",
        is_inner: true,
        text: "Look for a dome, then for small holes on the side of the glass. When it doubles in four hours, two days in a row, it can lift a loaf.",
    },
    Part {
        title: "Keeping it going",
        is_inner: false,
        text: "In the cold room it needs one feeding a week. Take it out the evening before you bake, feed it, and leave it covered with a cloth.",
    },
    Part {
        title: "When you travel",
        is_inner: true,
        text: "Spread a spoonful on baking paper, let it dry for a day, and break it into flakes. They keep for a year and wake up in warm water.",
    },
];

const FRAME: &str = "bg-card hairline-ring ring-border grid h-[26rem] w-full min-w-0 max-w-3xl overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:grid-cols-[1fr_13rem]";

const LINK: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/40 aria-[current=location]:text-foreground flex h-8 w-full cursor-pointer items-center truncate rounded-md pr-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const MARK: &str = "bg-primary absolute top-1.5 left-0 h-5 w-0.5 rounded-full transition-transform duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const LINK_PX: usize = 32;

fn indent_of(is_inner: bool) -> &'static str {
    if is_inner {
        return "pl-7";
    }
    "pl-3.5"
}

fn heading_class_of(is_inner: bool) -> &'static str {
    if is_inner {
        return "text-sm font-medium";
    }
    "text-lg font-semibold"
}

fn mark_style_of(index: usize) -> String {
    let top = index * LINK_PX;
    format!("transform:translateY({top}px)")
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("location")
}

#[component]
pub fn Scrollspy01() -> Element {
    let reading = use_signal(Reading::default);
    let id = use_id();
    let base = use_signal(|| id);
    let go_to = move |index: usize| {
        let base = base.peek();
        scroll_to_start(&base, &section_id_of(&base, index), TOP_GAP);
    };
    rsx! {
        div { class: FRAME,
            div {
                id: base.peek().clone(),
                tabindex: "0",
                role: "region",
                aria_label: "How to keep a starter",
                class: "focus-visible:inset-ring-ring/40 min-h-0 overflow-y-auto overscroll-contain px-6 py-5 outline-none focus-visible:inset-ring-2",
                onscroll: move |_| follow(&base.peek(), reading),
                article { class: "flex flex-col gap-6 pb-10",
                    for index in 0..PARTS.len() {
                        section {
                            key: "{index}",
                            id: section_id_of(&base.peek(), index),
                            class: "flex flex-col gap-1.5",
                            h3 { "data-section": "", class: heading_class_of(PARTS[index].is_inner),
                                {PARTS[index].title}
                            }
                            p { class: "text-muted-foreground text-sm leading-relaxed text-pretty",
                                {PARTS[index].text}
                            }
                        }
                    }
                }
            }
            nav {
                aria_label: "On this page",
                class: "hairline-l border-border hidden flex-col gap-2 p-4 sm:flex",
                p { class: "px-3.5 text-xs font-medium", "On this page" }
                div { class: "relative",
                    span {
                        aria_hidden: "true",
                        class: MARK,
                        style: mark_style_of(reading.read().index),
                    }
                    for index in 0..PARTS.len() {
                        button {
                            key: "{index}",
                            r#type: "button",
                            aria_current: current_of(reading.read().index == index),
                            class: cn(&[LINK, indent_of(PARTS[index].is_inner)]),
                            onclick: move |_| go_to(index),
                            {PARTS[index].title}
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
