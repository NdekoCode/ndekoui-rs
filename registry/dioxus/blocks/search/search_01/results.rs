use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    BookOpenIcon, ChevronRightIcon, CodeIcon, HistoryIcon, Icon, IconProps, MessageCircleIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, TravelGroup, use_layout_slide,
    use_presence_list, use_row_presence, use_travel, use_travel_group,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::{EASE_OUT_STRONG, SPRING, spring_of};

use super::data::{IndexedPage, PageType};
use super::search::marked_parts_of;

const ROW_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const ROW_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const ROW_ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const ROW_ENTER_REDUCED: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const ROW_LEAVE: Transition = Transition::tween(0.1, EASE_OUT_STRONG);

const LIST: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] relative flex flex-col rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const OPTION: &str = "hover:bg-foreground/[0.03] relative isolate flex items-start gap-3 rounded-lg p-3 transition-colors duration-100 outline-none";

const GLYPH: &str = "text-muted-foreground size-4";

/// A shown result with its place on the page. A leaving row keeps the place it had, as motion
/// keeps the last render of a row it plays out.
#[derive(Clone, PartialEq)]
struct ShownResult {
    index: i32,
    page: &'static IndexedPage,
}

fn row_enter_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return ROW_ENTER_REDUCED;
    }
    ROW_ENTER
}

fn row_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    PresenceMotion {
        initial: ROW_HIDDEN,
        animate: ROW_SHOWN,
        exit: ROW_HIDDEN,
        transition: row_enter_of(should_reduce_motion),
        delay: 0.0,
        exit_transition: ROW_LEAVE,
        exit_delay: 0.0,
    }
}

fn glyph_of(kind: PageType) -> Icon {
    match kind {
        PageType::Guide => BookOpenIcon,
        PageType::Api => CodeIcon,
        PageType::Changelog => HistoryIcon,
        PageType::Community => MessageCircleIcon,
    }
}

fn glyph_view_of(kind: PageType) -> Element {
    let props = IconProps {
        class: Some(GLYPH.to_string()),
        ..IconProps::default()
    };
    let icon = glyph_of(kind);
    icon(props)
}

pub fn option_id_of(list_id: &str, index: i32) -> String {
    format!("{list_id}-{index}")
}

fn shown_of(results: &[&'static IndexedPage]) -> Vec<ShownResult> {
    let indexed = results.iter().copied().zip(0..);
    let shown = indexed.map(|(page, index)| ShownResult { index, page });
    shown.collect()
}

/// The ids of the shown results, which the slide follows.
fn layout_of(results: &[&'static IndexedPage]) -> String {
    let ids: Vec<&str> = results.iter().map(|page| page.id).collect();
    ids.join(" ")
}

#[component]
fn Marked(text: &'static str, words: Vec<String>) -> Element {
    let parts = marked_parts_of(text, &words);
    rsx! {
        for part in parts {
            if part.is_match {
                mark { class: "bg-primary/15 text-foreground rounded-[3px]", "{part.text}" }
            } else {
                span { "{part.text}" }
            }
        }
    }
}

#[component]
fn Trail(trail: &'static [&'static str]) -> Element {
    rsx! {
        span { class: "text-muted-foreground flex min-w-0 items-center gap-1 text-xs",
            for (index, step) in trail.iter().enumerate() {
                span { key: "{step}", class: "flex min-w-0 items-center gap-1",
                    if index > 0 {
                        ChevronRightIcon { class: "size-3 shrink-0" }
                    }
                    span { class: "truncate", "{step}" }
                }
            }
        }
    }
}

/// The highlight behind the active result, travelling to the next one as a `layoutId` does.
#[component]
fn Highlight(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            class: "bg-foreground/[0.06] absolute inset-0 -z-10 rounded-lg",
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

#[component]
fn ResultRow(
    shown: ShownResult,
    presence: PresenceRow,
    words: Vec<String>,
    active_index: i32,
    list_id: String,
    travel: TravelGroup,
    travel_transition: Transition,
    row_motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, row_motion);
    let page = shown.page;
    let is_active = shown.index == active_index;
    let option_id = option_id_of(&list_id, shown.index);
    rsx! {
        li {
            role: "none",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            a {
                id: option_id,
                role: "option",
                aria_selected: "{is_active}",
                href: page.href,
                tabindex: "-1",
                class: OPTION,
                if is_active {
                    Highlight { travel, transition: travel_transition }
                }
                span { class: "keycap-3d flex size-8 shrink-0 items-center justify-center rounded-lg",
                    {glyph_view_of(page.kind)}
                }
                span { class: "flex min-w-0 flex-1 flex-col gap-1",
                    Trail { trail: page.trail }
                    span { class: "text-[13px] font-medium text-pretty",
                        Marked { text: page.title, words: words.clone() }
                    }
                    span { class: "text-muted-foreground line-clamp-2 text-xs leading-5 text-pretty",
                        Marked { text: page.excerpt, words }
                    }
                }
            }
        }
    }
}

/// The input keeps the focus; the arrows walk a highlight through these rows.
#[component]
pub fn ResultList(
    list_id: String,
    results: Vec<&'static IndexedPage>,
    words: Vec<String>,
    active_index: i32,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let row_motion = row_motion_of(reduce);
    let travel = use_travel_group();
    let travel_transition = spring_of(reduce);
    let layout = layout_of(&results);
    let slide = use_layout_slide();
    // Measures the rows before the list below changes the page.
    slide.follow(&layout, &SPRING, reduce);
    let shown = shown_of(&results);
    let list = use_presence_list(
        &shown,
        |shown: &ShownResult| shown.page.id,
        PresenceMode::PopLayout,
    );
    let rows = list.rows();
    rsx! {
        ul {
            id: list_id.clone(),
            role: "listbox",
            aria_label: "Results",
            class: LIST,
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in rows {
                ResultRow {
                    key: "{row.key}",
                    shown: row.item,
                    presence: row.presence,
                    words: words.clone(),
                    active_index,
                    list_id: list_id.clone(),
                    travel,
                    travel_transition,
                    row_motion,
                }
            }
        }
    }
}
