use leptos::prelude::*;
use ndekoui_leptos::cn;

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
    note: &'static Note,
    #[prop(into)] is_unread: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    on_read: Callback<&'static str>,
) -> impl IntoView {
    let kind = kind_style_of(note.kind);
    let link_class = move || {
        let pressed_look = pressed_quiet_of(is_pressed.get());
        cn(&[LINK, pressed_look, FOCUS_RING])
    };
    let dot_class = move || {
        let look = dot_of(is_unread.get());
        cn(&[DOT, look])
    };
    let title_class = move || {
        let tone = title_tone_of(is_unread.get());
        cn(&[TITLE, tone])
    };
    view! {
        <li>
            <a href=note.href on:click=move |_| on_read.run(note.id) class=link_class>
                <span
                    aria-hidden="true"
                    class="mt-[7px] flex size-2 shrink-0 items-center justify-center"
                >
                    <span class=dot_class></span>
                </span>
                <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span class="flex items-baseline gap-2">
                        <span class=title_class>
                            {note.title}
                            <Show when=move || is_unread.get()>
                                <span class="sr-only">", unread"</span>
                            </Show>
                        </span>
                        <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                            {note.date}
                        </span>
                    </span>
                    <span class="text-muted-foreground line-clamp-1 text-xs">{note.summary}</span>
                </span>
                <Chip color=kind.color class="mt-0.5 hidden @sm:inline-flex">
                    {kind.label}
                </Chip>
            </a>
        </li>
    }
}
