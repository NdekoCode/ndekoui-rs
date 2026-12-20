use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

use self::parts::glyphs::PersonAvatar;
use self::parts::motion_parts::Swap;
use self::parts::people::{actor_name_of, person_of};
use self::parts::time::relative_time_of;

/// A run of a quote's text; a mention is drawn on a tint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Segment {
    text: &'static str,
    is_mention: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct QuotedEvent {
    id: &'static str,
    actor_id: &'static str,
    at: &'static str,
    action: &'static str,
    task_key: &'static str,
    quote: &'static [Segment],
}

const EVENTS: [QuotedEvent; 3] = [
    QuotedEvent {
        id: "q1",
        actor_id: "sana",
        at: "2026-11-05T10:46:00",
        action: "mentioned you in a comment on",
        task_key: "MOS-217",
        quote: &[
            Segment {
                text: "@Amara",
                is_mention: true,
            },
            Segment {
                text: " the quarterly report filters now keep their values when you switch between teams. The saved views still forget the date range though, so I left that part for a follow-up task. Could you check whether finance needs the range saved before Friday, or whether the follow-up can wait for the next cycle?",
                is_mention: false,
            },
        ],
    },
    QuotedEvent {
        id: "q2",
        actor_id: "leo",
        at: "2026-11-05T09:58:00",
        action: "replied to your comment on",
        task_key: "MOS-214",
        quote: &[Segment {
            text: "Agreed, the totals row goes last. I will ship the column picker today and keep the totals for tomorrow morning.",
            is_mention: false,
        }],
    },
    QuotedEvent {
        id: "q3",
        actor_id: "tomas",
        at: "2026-11-04T16:12:00",
        action: "mentioned you in a comment on",
        task_key: "MOS-209",
        quote: &[
            Segment {
                text: "The refund copy reads well. ",
                is_mention: false,
            },
            Segment {
                text: "@Amara",
                is_mention: true,
            },
            Segment {
                text: ", can the second paragraph lose the legal wording? Support says people stop reading there, and the same terms already sit behind the link at the foot of the page, so nothing is lost if we cut it.",
                is_mention: false,
            },
        ],
    },
];

const QUOTE: &str = "text-[13px] leading-5 [overflow-wrap:anywhere]";

const MENTION: &str =
    "bg-primary/10 text-primary-ink dark:bg-primary/20 rounded-[4px] px-0.5 font-medium";

const TOGGLE: &str = "text-primary-ink focus-visible:ring-ring/25 mt-1 cursor-pointer rounded-sm text-xs font-medium outline-none hover:underline focus-visible:ring-[3px]";

fn quote_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[QUOTE]);
    }
    cn(&[QUOTE, "line-clamp-2"])
}

fn toggle_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Show less";
    }
    "Show more"
}

fn segment_class_of(segment: &Segment) -> Option<&'static str> {
    if segment.is_mention {
        return Some(MENTION);
    }
    None
}

/// A segment with its key: its place, then its text.
struct KeyedSegment {
    key: String,
    segment: Segment,
}

fn keyed_segments_of(segments: &[Segment]) -> Vec<KeyedSegment> {
    let numbered = segments.iter().enumerate();
    let keyed = numbered.map(|(index, segment)| {
        let text = segment.text;
        let key = format!("{index}-{text}");
        KeyedSegment {
            key,
            segment: *segment,
        }
    });
    keyed.collect()
}

/// The quote, cut to two lines while it is closed. While closed, each
/// resize reports whether the cut hides any text.
#[component]
fn QuoteText(
    segments: &'static [Segment],
    is_open: bool,
    text_id: String,
    on_clamp_change: EventHandler<bool>,
) -> Element {
    let mut text_node = use_signal(|| None::<Rc<MountedData>>);
    let measure = move |event: ResizeEvent| {
        if is_open {
            return;
        }
        let Some(node) = text_node() else {
            return;
        };
        let Ok(border_box) = event.get_border_box_size() else {
            return;
        };
        let client_height = border_box.height;
        spawn(async move {
            let Ok(scroll) = node.get_scroll_size().await else {
                return;
            };
            let overflows = scroll.height > client_height + 1.0;
            on_clamp_change.call(overflows);
        });
    };
    let runs = keyed_segments_of(segments);
    rsx! {
        p {
            id: "{text_id}",
            class: quote_class_of(is_open),
            onmounted: move |mounted| text_node.set(Some(mounted.data())),
            onresize: measure,
            for run in runs {
                span { key: "{run.key}", class: segment_class_of(&run.segment), "{run.segment.text}" }
            }
        }
    }
}

#[component]
fn QuotedEntry(event: QuotedEvent) -> Element {
    let mut is_open = use_signal(|| false);
    let mut is_clamped = use_signal(|| false);
    let open = is_open();
    let text_id = use_id();
    let shows_toggle = is_clamped() || open;
    let label = toggle_label_of(open);
    rsx! {
        li { class: "flex gap-3 py-2.5",
            PersonAvatar {
                person: person_of(event.actor_id),
                class: "size-7 text-[10px]",
            }
            div { class: "min-w-0 flex-1",
                div { class: "flex items-start justify-between gap-3",
                    p { class: "text-muted-foreground min-w-0 text-[13px] leading-5",
                        span { class: "text-foreground font-medium", {actor_name_of(event.actor_id)} }
                        " {event.action} "
                        span { class: "text-foreground tabular-nums", "{event.task_key}" }
                    }
                    time {
                        datetime: event.at,
                        class: "text-muted-foreground shrink-0 pt-0.5 text-xs tabular-nums",
                        {relative_time_of(event.at)}
                    }
                }
                blockquote { class: "bg-foreground/[0.03] mt-1.5 rounded-lg px-3 py-2",
                    AnimatedSize {
                        QuoteText {
                            segments: event.quote,
                            is_open: open,
                            text_id: text_id.clone(),
                            on_clamp_change: move |overflows: bool| is_clamped.set(overflows),
                        }
                    }
                    if shows_toggle {
                        button {
                            r#type: "button",
                            aria_expanded: open.to_string(),
                            aria_controls: "{text_id}",
                            onclick: move |_| is_open.set(!open),
                            class: TOGGLE,
                            AnimatedSize {
                                r#as: AnimatedSizeAs::Span,
                                axis: SizeAxis::Width,
                                Swap { swap_key: label, "{label}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Mentions and replies with the quoted comment cut to two lines; Show
/// more opens the rest and appears only when the cut hides something.
#[component]
pub fn Activity07() -> Element {
    rsx! {
        section { aria_label: "Mentions and replies", class: "w-full max-w-md",
            h3 { class: "text-sm font-medium", "Mentions and replies" }
            ul { class: "mt-1",
                for event in EVENTS {
                    QuotedEntry { key: "{event.id}", event }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
