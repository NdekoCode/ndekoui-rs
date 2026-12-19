use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::chip::Chip;

use super::data::{Note, kind_style_of};

const LINK: &str = "hover:bg-foreground/[0.04] flex items-start gap-3 rounded-md px-2.5 py-2.5 transition-colors duration-100";

const DOT: &str = "bg-primary size-2 rounded-full transition-[scale,opacity] duration-200 ease-(--ease-out-strong)";

const TITLE: &str = "min-w-0 flex-1 truncate text-[13px] transition-colors duration-200";

fn dot_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "scale-100 opacity-100";
    }
    "scale-0 opacity-0"
}

fn title_tone_of(is_unread: bool) -> &'static str {
    if is_unread {
        return "font-medium text-foreground";
    }
    "text-muted-foreground"
}

/// One note of the list: an unread dot, its title, date and summary, and its kind. Opening it
/// marks it read.
#[component]
pub fn NewsRow(
    note: Note,
    is_unread: bool,
    is_pressed: bool,
    on_read: EventHandler<&'static str>,
) -> Element {
    let kind = kind_style_of(note.kind);
    let pressed_look = pressed_quiet_of(is_pressed);
    let link_class = cn(&[LINK, pressed_look, FOCUS_RING]);
    let dot_look = dot_of(is_unread);
    let dot_class = cn(&[DOT, dot_look]);
    let tone = title_tone_of(is_unread);
    let title_class = cn(&[TITLE, tone]);
    rsx! {
        li {
            a {
                href: note.href,
                onclick: move |_| on_read.call(note.id),
                class: link_class,
                span {
                    aria_hidden: "true",
                    class: "mt-[7px] flex size-2 shrink-0 items-center justify-center",
                    span { class: dot_class }
                }
                span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    span { class: "flex items-baseline gap-2",
                        span { class: title_class,
                            "{note.title}"
                            if is_unread {
                                span { class: "sr-only", ", unread" }
                            }
                        }
                        span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                            "{note.date}"
                        }
                    }
                    span { class: "text-muted-foreground line-clamp-1 text-xs", "{note.summary}" }
                }
                Chip { color: kind.color, class: "mt-0.5 hidden @sm:inline-flex", "{kind.label}" }
            }
        }
    }
}
