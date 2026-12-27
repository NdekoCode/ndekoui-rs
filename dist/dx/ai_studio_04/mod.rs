use dioxus::prelude::*;

use ndekoui_dioxus::icons::UndoIcon;
use ndekoui_dioxus::{cn, use_id};

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::kbd::Kbd;
use crate::components::page_moves::reveal_in;
use crate::components::segments::{Segment, Segments};

use self::parts::panel::{HINT, Meter, PICK, PanelCard};

const ROW: &str = "flex w-full items-center gap-3 px-3 py-2.5";

const LIST: &str = "focus-visible:ring-ring/25 flex max-h-80 flex-col gap-0.5 overflow-y-auto rounded-lg p-0.5 outline-none focus-visible:ring-[3px]";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tag {
    Question,
    Problem,
    Praise,
}

const TAGS: [Tag; 3] = [Tag::Question, Tag::Problem, Tag::Praise];

struct Example {
    text: &'static str,
    source: &'static str,
    tag: Option<Tag>,
}

static EXAMPLES: [Example; 8] = [
    Example {
        text: "Can I change the address after the order is paid?",
        source: "Email",
        tag: Some(Tag::Question),
    },
    Example {
        text: "The lamp arrived with a broken switch.",
        source: "Chat",
        tag: Some(Tag::Problem),
    },
    Example {
        text: "The new checkout took me ten seconds, lovely.",
        source: "Survey",
        tag: None,
    },
    Example {
        text: "Do you deliver to Faroe on Saturdays?",
        source: "Chat",
        tag: None,
    },
    Example {
        text: "I was charged twice for order 4418.",
        source: "Email",
        tag: None,
    },
    Example {
        text: "The person on the phone was patient and kind.",
        source: "Survey",
        tag: None,
    },
    Example {
        text: "My voucher disappears when I go back one step.",
        source: "Chat",
        tag: None,
    },
    Example {
        text: "Is the oak table available in a darker finish?",
        source: "Email",
        tag: None,
    },
];

type Tags = [Option<Tag>; EXAMPLES.len()];

fn starting_tags() -> Tags {
    let mut tags = [None; EXAMPLES.len()];
    for (index, example) in EXAMPLES.iter().enumerate() {
        tags[index] = example.tag;
    }
    tags
}

fn label_of(tag: Tag) -> &'static str {
    match tag {
        Tag::Question => "Question",
        Tag::Problem => "Problem",
        Tag::Praise => "Praise",
    }
}

fn variant_of(tag: Tag) -> BadgeVariant {
    match tag {
        Tag::Question => BadgeVariant::Info,
        Tag::Problem => BadgeVariant::Destructive,
        Tag::Praise => BadgeVariant::Success,
    }
}

fn tag_of_key(key: &str) -> Option<Tag> {
    match key {
        "1" => Some(Tag::Question),
        "2" => Some(Tag::Problem),
        "3" => Some(Tag::Praise),
        _ => None,
    }
}

fn is_listed(tag: Option<Tag>, view: &str) -> bool {
    match view {
        "open" => tag.is_none(),
        "done" => tag.is_some(),
        _ => true,
    }
}

fn listed_rows(tags: &Tags, view: &str) -> Vec<usize> {
    let mut rows = Vec::new();
    for (index, tag) in tags.iter().enumerate() {
        if is_listed(*tag, view) {
            rows.push(index);
        }
    }
    rows
}

fn done_count(tags: &Tags) -> usize {
    tags.iter().flatten().count()
}

fn next_open(tags: &Tags, from: usize) -> usize {
    let count = tags.len();
    for step in 1..=count {
        let index = (from + step) % count;
        if tags[index].is_none() {
            return index;
        }
    }
    from
}

fn moved(rows: &[usize], active: usize, key: &str) -> Option<usize> {
    let position = rows.iter().position(|row| *row == active);
    let position = position.unwrap_or_default();
    let next = match key {
        "ArrowDown" => position + 1,
        "ArrowUp" => position.saturating_sub(1),
        _ => return None,
    };
    let last = rows.len().checked_sub(1)?;
    Some(rows[next.min(last)])
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All"),
        Segment::new("open", "To label"),
        Segment::new("done", "Labelled"),
    ]
}

fn row_id_of(base: &str, index: usize) -> String {
    format!("{base}-{index}")
}

fn row_class_of(is_active: bool) -> String {
    if is_active {
        return cn(&[PICK, ROW, "bg-primary/[0.08]"]);
    }
    cn(&[PICK, ROW, "hover:bg-foreground/[0.03]"])
}

fn percent_of(done: usize) -> f64 {
    let share = done as f64 / EXAMPLES.len() as f64;
    share * 100.0
}

fn empty_line_of(view: &str) -> &'static str {
    if view == "open" {
        return "Every row has a label. The set is ready to use.";
    }
    "No labelled row yet."
}

#[component]
pub fn AiStudio04() -> Element {
    let mut tags = use_signal(starting_tags);
    let mut past = use_signal(Vec::<Tags>::new);
    let mut view = use_signal(|| "all".to_string());
    let mut active = use_signal(|| 2_usize);
    let id = use_id();
    let base = use_signal(|| id);
    let current = tags();
    let rows = listed_rows(&current, &view.read());
    let done = done_count(&current);
    let total = EXAMPLES.len();

    let mut go_to = move |index: usize| {
        active.set(index);
        reveal_in(&base.peek(), &row_id_of(&base.peek(), index), 2.0);
    };
    let mut put = move |tag: Tag| {
        let before = *tags.peek();
        let index = *active.peek();
        let is_visible = is_listed(before[index], &view.peek());
        if !is_visible {
            return;
        }
        past.write().push(before);
        tags.write()[index] = Some(tag);
        let after = *tags.peek();
        go_to(next_open(&after, index));
    };
    let press = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if let Some(tag) = tag_of_key(&key) {
            put(tag);
            return;
        }
        let rows = listed_rows(&tags.peek(), &view.peek());
        let Some(next) = moved(&rows, *active.peek(), &key) else {
            return;
        };
        event.prevent_default();
        go_to(next);
    };
    let undo = move |_| {
        let last = past.write().pop();
        if let Some(last) = last {
            tags.set(last);
        }
    };

    rsx! {
        PanelCard {
            class: "max-w-2xl",
            title: "Label the examples",
            hint: "Fictional customer messages. Pick a row, then press 1, 2 or 3.",
            action: rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    disabled: past.read().is_empty(),
                    onclick: undo,
                    UndoIcon {}
                    "Undo"
                }
            },
            div { class: "flex flex-col gap-2",
                span { "aria-live": "polite", class: "text-[13px] tabular-nums", "{done} of {total} labelled" }
                Meter { value: percent_of(done), label: "Labelled rows" }
            }
            Segments {
                value: view(),
                segments: segments(),
                label: "Rows shown",
                on_value_change: move |next: String| view.set(next),
            }
            div {
                id: base.peek().clone(),
                tabindex: "0",
                role: "group",
                "aria-label": "Examples",
                class: LIST,
                onkeydown: press,
                for index in rows.iter().copied() {
                    button {
                        key: "{index}",
                        id: row_id_of(&base.peek(), index),
                        r#type: "button",
                        tabindex: "-1",
                        "aria-pressed": "{index == active()}",
                        class: row_class_of(index == active()),
                        onclick: move |_| active.set(index),
                        span { class: "min-w-0 flex-1 text-[13px]",
                            "{EXAMPLES[index].text}"
                            span { class: "text-muted-foreground block text-xs", "{EXAMPLES[index].source}" }
                        }
                        if let Some(tag) = current[index] {
                            Badge {
                                variant: variant_of(tag),
                                class: "transition-[opacity,scale] duration-150 starting:scale-90 starting:opacity-0",
                                {label_of(tag)}
                            }
                        } else {
                            Badge { variant: BadgeVariant::Outline, "No label" }
                        }
                    }
                }
                if rows.is_empty() {
                    p { class: "text-muted-foreground px-3 py-10 text-center text-[13px]",
                        {empty_line_of(&view.read())}
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2",
                for (index, tag) in TAGS.into_iter().enumerate() {
                    Button {
                        key: "{index}",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_| put(tag),
                        {label_of(tag)}
                        Kbd { "{index + 1}" }
                    }
                }
                span { class: HINT, "The next open row is picked for you." }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
