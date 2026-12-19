//! What the palette lists under its tabs, as
//! `app/_site/site-search/search-results.tsx` draws it.
//!
//! The command menu moves through its rows in the order they were drawn, so
//! each list that can change its order is keyed by the query: a new query
//! draws its rows again.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArrowRightIcon, BlocksIcon, BookOpenIcon, BoxIcon, ComponentIcon, HistoryIcon, Icon, IconProps,
    LayoutGridIcon, MotionIcon, PanelsTopLeftIcon, XIcon,
};

use super::search_copy::{
    QUIET_ROW_CLASS, ROW_CLASS, STARTING_POINTS, StartingPoint, TILE_CLASS, empty_message_of,
    kind_count_of, more_note_of,
};
use super::search_kinds::{SearchKind, SearchTab};
use super::search_score::SearchRecord;
use super::search_sections::{ResultSection, browse_pages_of, browse_sections_of};
use crate::components::ui::command::{CommandGroup, CommandItem};

fn kind_icon_of(kind: SearchKind) -> Icon {
    match kind {
        SearchKind::Primitive => BoxIcon,
        SearchKind::Component => ComponentIcon,
        SearchKind::Block => BlocksIcon,
        SearchKind::Template => PanelsTopLeftIcon,
        SearchKind::Motion => MotionIcon,
    }
}

fn tab_icon_of(tab: SearchTab) -> Icon {
    match tab {
        SearchTab::All => LayoutGridIcon,
        SearchTab::Kind(kind) => kind_icon_of(kind),
    }
}

/// The icon of a tab, at the size its tab gives it.
pub fn tab_icon(tab: SearchTab) -> Element {
    let draw_icon = tab_icon_of(tab);
    draw_icon(IconProps::default())
}

/// A row of the palette: an icon on its tile, a title, and what goes with
/// it.
fn palette_row(
    // What tells the row apart in the menu.
    value: String,
    glyph: Icon,
    text: RowText,
    on_select: EventHandler<String>,
) -> Element {
    let has_meta = !text.meta.is_empty();
    let has_description = !text.description.is_empty();
    rsx! {
        CommandItem { value, on_select, class: ROW_CLASS,
            span { "aria-hidden": "true", class: TILE_CLASS, {glyph(IconProps::default())} }
            span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                span { class: "flex min-w-0 items-baseline gap-3",
                    span { class: "text-foreground truncate font-medium", {text.title} }
                    if has_meta {
                        span { class: "text-muted-foreground ms-auto max-w-[45%] shrink-0 truncate text-xs",
                            {text.meta}
                        }
                    }
                }
                if has_description {
                    span { class: "text-muted-foreground truncate text-xs", {text.description} }
                }
            }
        }
    }
}

/// The texts of a row.
#[derive(Default)]
struct RowText {
    title: String,
    /// The text at the end of the title's line.
    meta: String,
    /// The line under the title.
    description: &'static str,
}

#[component]
fn ResultRow(record: &'static SearchRecord, on_open: EventHandler<String>) -> Element {
    let entry = &record.entry;
    let text = RowText {
        title: entry.title.to_string(),
        meta: entry.group.clone(),
        description: entry.description,
    };
    let open = EventHandler::new(move |_: String| on_open.call(entry.href.clone()));
    palette_row(record.id.clone(), kind_icon_of(entry.kind), text, open)
}

/// The row that leads from All to the rest of a kind.
#[component]
fn SeeAllRow(kind: SearchKind, total: usize, on_show_tab: EventHandler<SearchTab>) -> Element {
    let count = kind_count_of(kind, total);
    let value = format!("see-all:{}", kind.as_str());
    let show_kind = move |_| on_show_tab.call(SearchTab::Kind(kind));
    rsx! {
        CommandItem { value, on_select: show_kind, class: QUIET_ROW_CLASS,
            span { "aria-hidden": "true", class: "size-7 shrink-0" }
            span { class: "flex-1 truncate", "See all {count}" }
            ArrowRightIcon {}
        }
    }
}

#[component]
fn ResultSectionGroup(
    section: ResultSection,
    is_all_tab: bool,
    on_open: EventHandler<String>,
    on_show_tab: EventHandler<SearchTab>,
) -> Element {
    let kind = section.kind;
    let total = section.total;
    let has_more = total > section.items.len();
    let offers_see_all = is_all_tab && has_more;
    let shows_more_note = !is_all_tab && has_more;
    let heading = is_all_tab.then(|| kind.label().to_string());
    let more_note = more_note_of(&section);
    rsx! {
        CommandGroup { heading,
            for item in section.items {
                ResultRow { key: "{item.record.id}", record: item.record, on_open }
            }
            if offers_see_all {
                SeeAllRow { kind, total, on_show_tab }
            }
            if shows_more_note {
                p { class: "text-muted-foreground px-2 py-2 text-xs", {more_note} }
            }
        }
    }
}

#[component]
pub fn ResultsView(
    query: String,
    sections: Vec<ResultSection>,
    tab: SearchTab,
    on_open: EventHandler<String>,
    on_show_tab: EventHandler<SearchTab>,
) -> Element {
    let is_all_tab = tab == SearchTab::All;
    let tab_name = tab.as_str();
    rsx! {
        for section in sections {
            ResultSectionGroup {
                key: "{tab_name}:{section.kind.as_str()}:{query}",
                section,
                is_all_tab,
                on_open,
                on_show_tab,
            }
        }
    }
}

#[component]
fn RecentRow(recent: String, on_pick_recent: EventHandler<String>) -> Element {
    let value = format!("recent:{recent}");
    let text = RowText {
        title: recent.clone(),
        ..RowText::default()
    };
    let pick = EventHandler::new(move |_: String| on_pick_recent.call(recent.clone()));
    palette_row(value, HistoryIcon, text, pick)
}

#[component]
fn StartingPointRow(point: &'static StartingPoint, on_open: EventHandler<String>) -> Element {
    let glyph = match point.kind {
        Some(kind) => kind_icon_of(kind),
        None => BookOpenIcon,
    };
    let text = RowText {
        title: point.title.to_string(),
        description: point.description,
        ..RowText::default()
    };
    let value = format!("start:{}", point.href);
    let open = EventHandler::new(move |_: String| on_open.call(point.href.to_string()));
    palette_row(value, glyph, text, open)
}

#[component]
pub fn StartView(
    recent_searches: Vec<String>,
    on_pick_recent: EventHandler<String>,
    on_open: EventHandler<String>,
) -> Element {
    let has_recent = !recent_searches.is_empty();
    rsx! {
        if has_recent {
            CommandGroup { heading: "Recent searches",
                for recent in recent_searches {
                    RecentRow { key: "{recent}", recent, on_pick_recent }
                }
            }
        }
        CommandGroup { heading: "Start here",
            for point in STARTING_POINTS {
                StartingPointRow { key: "{point.href}", point, on_open }
            }
        }
    }
}

#[component]
fn BrowsePageRow(
    kind: SearchKind,
    name: &'static str,
    href: &'static str,
    count: usize,
    on_open: EventHandler<String>,
) -> Element {
    let text = RowText {
        title: name.to_string(),
        meta: kind_count_of(kind, count),
        ..RowText::default()
    };
    let value = format!("page:{href}");
    let open = EventHandler::new(move |_: String| on_open.call(href.to_string()));
    palette_row(value, kind_icon_of(kind), text, open)
}

/// What a kind's tab shows before anything is typed: its pages, or its
/// items when its groups have no page.
#[component]
pub fn BrowseView(kind: SearchKind, on_open: EventHandler<String>) -> Element {
    let pages = browse_pages_of(kind);
    let has_pages = !pages.is_empty();
    if has_pages {
        return rsx! {
            CommandGroup {
                for page in pages {
                    BrowsePageRow {
                        key: "{page.href}",
                        kind,
                        name: page.name,
                        href: page.href,
                        count: page.count,
                        on_open,
                    }
                }
            }
        };
    }
    let sections = browse_sections_of(kind);
    rsx! {
        for section in sections {
            CommandGroup { key: "{section.name}", heading: section.name,
                for record in section.records {
                    ResultRow { key: "{record.id}", record, on_open }
                }
            }
        }
    }
}

#[component]
fn ActionRow(
    value: &'static str,
    label: String,
    is_clear: bool,
    on_select: EventHandler<String>,
) -> Element {
    let mut glyph: Icon = LayoutGridIcon;
    if is_clear {
        glyph = XIcon;
    }
    let text = RowText {
        title: label,
        ..RowText::default()
    };
    palette_row(value.to_string(), glyph, text, on_select)
}

#[component]
pub fn EmptyView(
    query: String,
    tab: SearchTab,
    /// How many entries match in every kind.
    total_matches: usize,
    on_show_tab: EventHandler<SearchTab>,
    on_clear: EventHandler<()>,
) -> Element {
    let message = empty_message_of(&query, tab, total_matches);
    rsx! {
        div { class: "flex flex-col gap-0.5 px-2 pt-3 pb-2",
            p { class: "text-foreground font-medium break-words", {message.title} }
            p { class: "text-muted-foreground text-xs", {message.hint} }
        }
        if let Some(label) = message.show_all_label {
            ActionRow {
                value: "action:show-all",
                label,
                is_clear: false,
                on_select: move |_| on_show_tab.call(SearchTab::All),
            }
        } else {
            ActionRow {
                value: "action:clear",
                label: "Clear the search",
                is_clear: true,
                on_select: move |_| on_clear.call(()),
            }
        }
    }
}
