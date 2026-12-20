use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArrowRightIcon, CheckIcon, ChevronDownIcon, CircleAlertIcon, EclipseIcon, EyeIcon, MailIcon,
};
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::collapse::row_collapse_of;
use self::parts::people::{PEOPLE, Person};
use self::parts::sender_avatar::{NotificationKind, SenderAvatar};
use self::parts::swap::Swap;
use self::parts::unread_dot::UnreadDot;

const GLYPH_STROKE: f64 = 2.25;

const CHIP: &str = "chip-3d inline-flex h-5 items-center gap-1 rounded-md px-1.5 text-xs font-medium whitespace-nowrap";

const TASK_LINK: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 -mx-1.5 flex min-w-0 items-center gap-2 rounded-md px-1.5 py-1 outline-none focus-visible:ring-[3px]";

const TASK_TYPE: &str = "gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[5px] [--gem:var(--destructive)]";

const QUOTE: &str =
    "bg-foreground/[0.025] hairline-ring ring-border rounded-lg px-3 py-2 text-[13px] leading-5";

const CARD: &str = "bg-card hairline-ring ring-border relative flex w-full max-w-[26rem] flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CHEVRON: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

/// How a status shows: its name, its colour and its glyph.
#[derive(Clone, Copy)]
struct StatusMeta {
    label: &'static str,
    color: &'static str,
    glyph: fn() -> Element,
}

fn in_progress_glyph() -> Element {
    rsx! {
        EclipseIcon { stroke_width: GLYPH_STROKE, class: "size-3" }
    }
}

fn in_review_glyph() -> Element {
    rsx! {
        EyeIcon { stroke_width: GLYPH_STROKE, class: "size-3" }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    InProgress,
    InReview,
}

fn status_meta_of(status: Status) -> StatusMeta {
    match status {
        Status::InProgress => StatusMeta {
            label: "In progress",
            color: "var(--warning)",
            glyph: in_progress_glyph,
        },
        Status::InReview => StatusMeta {
            label: "In review",
            color: "var(--primary)",
            glyph: in_review_glyph,
        },
    }
}

#[derive(Clone, Copy, PartialEq)]
struct EarlierUpdate {
    id: &'static str,
    kind: NotificationKind,
    person: Person,
    text: &'static str,
    quote: Option<&'static str>,
    age: &'static str,
}

const EARLIER_UPDATES: [EarlierUpdate; 2] = [
    EarlierUpdate {
        id: "comment",
        kind: NotificationKind::Comment,
        person: PEOPLE.mei,
        text: "commented",
        quote: Some("The empty week only shows on Safari when the month starts on a Sunday"),
        age: "Yesterday",
    },
    EarlierUpdate {
        id: "assigned",
        kind: NotificationKind::Assigned,
        person: PEOPLE.sana,
        text: "assigned it to you",
        quote: None,
        age: "Mon",
    },
];

fn earlier_label_of(count: usize, is_open: bool) -> String {
    if is_open {
        return "Hide earlier updates".to_string();
    }
    if count == 1 {
        return "Show 1 earlier update".to_string();
    }
    format!("Show {count} earlier updates")
}

fn read_label_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "Mark as read";
    }
    "Mark as unread"
}

fn name_tone_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "text-foreground";
    }
    ""
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    ""
}

#[component]
fn StatusChip(status: Status) -> Element {
    let status = status_meta_of(status);
    let chip_style = format!("--chip:{}", status.color);
    rsx! {
        span { style: chip_style, class: CHIP,
            {(status.glyph)()}
            "{status.label}"
        }
    }
}

#[component]
fn TaskChip() -> Element {
    rsx! {
        a { href: "#", class: TASK_LINK,
            span { role: "img", aria_label: "Bug", class: TASK_TYPE,
                CircleAlertIcon { stroke_width: 2.5, class: "size-2.5" }
            }
            span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "FRN-148" }
            span { class: "truncate text-[13px] font-medium", "Booking calendar skips a week" }
        }
    }
}

#[component]
fn EarlierRow(update: EarlierUpdate) -> Element {
    rsx! {
        li { class: "flex items-start gap-3",
            SenderAvatar { person: update.person, kind: update.kind }
            div { class: "flex min-w-0 flex-1 flex-col gap-1.5",
                p { class: "text-muted-foreground text-[13px] leading-5",
                    span { class: "text-foreground font-medium", "{update.person.name}" }
                    " "
                    "{update.text}"
                    span { class: "text-xs tabular-nums", " · {update.age}" }
                }
                if let Some(quote) = update.quote {
                    blockquote { class: QUOTE, "{quote}" }
                }
            }
        }
    }
}

/// A status change on a task, with its earlier updates folded under it and
/// a read state that the dot and the button follow.
#[component]
pub fn Notification27() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let earlier_id = use_id();
    let mut is_unread = use_signal(|| true);
    let mut is_earlier_open = use_signal(|| false);
    let read_label = read_label_of(is_unread());
    let collapse = row_collapse_of(should_reduce_motion());
    let earlier = use_presence(is_earlier_open(), collapse);
    let name_tone = name_tone_of(is_unread());
    let name_class = cn(&["font-medium transition-colors duration-200", name_tone]);
    let chevron_turn = chevron_turn_of(is_earlier_open());
    let chevron_class = cn(&[CHEVRON, chevron_turn]);
    let earlier_label = earlier_label_of(EARLIER_UPDATES.len(), is_earlier_open());
    let swap_key = is_unread().to_string();
    rsx! {
        article { aria_label: "Updates on FRN-148", class: CARD,
            div { class: "flex items-center gap-2",
                TaskChip {}
                span { class: "ms-auto flex shrink-0 items-center gap-2",
                    span { class: "text-muted-foreground text-xs tabular-nums", "4m" }
                    UnreadDot { is_unread: is_unread() }
                }
            }
            div { class: "flex items-start gap-3",
                SenderAvatar { person: PEOPLE.leo, kind: NotificationKind::Status }
                div { class: "flex min-w-0 flex-col gap-1.5",
                    p { class: "text-muted-foreground text-[13px] leading-5",
                        span { class: name_class, "Léo Martin" }
                        " changed the status"
                    }
                    p { class: "flex flex-wrap items-center gap-1.5",
                        StatusChip { status: Status::InProgress }
                        ArrowRightIcon { class: "text-muted-foreground size-3.5" }
                        span { class: "sr-only", "to" }
                        StatusChip { status: Status::InReview }
                    }
                }
            }
            if earlier.is_mounted() {
                div {
                    id: earlier_id.clone(),
                    class: "-mx-1 -mb-3 overflow-hidden px-1",
                    style: earlier.style(),
                    "data-ndekoui-presence": earlier.mark(),
                    onmounted: move |event| earlier.on_mounted(event),
                    ul {
                        aria_label: "Earlier updates",
                        class: "flex flex-col gap-3 pb-3",
                        for update in EARLIER_UPDATES {
                            EarlierRow { key: "{update.id}", update }
                        }
                    }
                }
            }
            div { class: "-mx-1.5 flex items-center justify-between gap-2",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    aria_expanded: "{is_earlier_open()}",
                    aria_controls: earlier_id,
                    onclick: move |_| is_earlier_open.toggle(),
                    class: "text-muted-foreground",
                    ChevronDownIcon { class: chevron_class }
                    "{earlier_label}"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| is_unread.toggle(),
                    class: "text-muted-foreground",
                    Swap { swap_key,
                        if is_unread() {
                            CheckIcon { class: "size-4" }
                        }
                        if !is_unread() {
                            MailIcon { class: "size-4" }
                        }
                    }
                    "{read_label}"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
