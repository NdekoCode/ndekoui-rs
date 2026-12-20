//! What the palette lists under its tabs, as
//! `app/_site/site-search/search-results.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ArrowRightIcon, BlocksIcon, BookOpenIcon, BoxIcon, ComponentIcon, HistoryIcon, Icon, IconProps,
    LayoutGridIcon, MotionIcon, PanelsTopLeftIcon, XIcon,
};

use super::search_copy::{
    QUIET_ROW_CLASS, ROW_CLASS, STARTING_POINTS, StartingPoint, TILE_CLASS, empty_message_of,
    kind_count_of, more_note_of,
};
use super::search_kinds::{SearchKind, SearchTab};
use super::search_score::{RankedRecord, SearchRecord};
use super::search_sections::{
    BrowsePage, BrowseSection, ResultSection, browse_pages_of, browse_sections_of,
};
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

pub fn tab_icon_of(tab: SearchTab) -> Icon {
    match tab {
        SearchTab::All => LayoutGridIcon,
        SearchTab::Kind(kind) => kind_icon_of(kind),
    }
}

/// A row of the palette: an icon on its tile, a title, and what goes with
/// it.
#[component]
fn PaletteRow(
    /// What tells the row apart in the menu.
    value: String,
    glyph: Icon,
    #[prop(into)] title: String,
    /// The text at the end of the title's line.
    #[prop(into, optional)]
    meta: String,
    /// The line under the title.
    #[prop(optional)]
    description: &'static str,
    #[prop(into)] on_select: Callback<String>,
) -> impl IntoView {
    let has_meta = !meta.is_empty();
    let has_description = !description.is_empty();
    let meta = has_meta.then(|| {
        view! {
            <span class="text-muted-foreground ms-auto max-w-[45%] shrink-0 truncate text-xs">
                {meta}
            </span>
        }
    });
    let description = has_description.then(|| {
        view! { <span class="text-muted-foreground truncate text-xs">{description}</span> }
    });
    let icon = glyph(IconProps::builder().build());
    view! {
        <CommandItem value on_select class=ROW_CLASS>
            <span aria-hidden="true" class=TILE_CLASS>
                {icon}
            </span>
            <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                <span class="flex min-w-0 items-baseline gap-3">
                    <span class="text-foreground truncate font-medium">{title}</span>
                    {meta}
                </span>
                {description}
            </span>
        </CommandItem>
    }
}

#[component]
fn ResultRow(record: &'static SearchRecord, on_open: Callback<String>) -> impl IntoView {
    let entry = &record.entry;
    let open = move |_| on_open.run(entry.href.clone());
    view! {
        <PaletteRow
            value=record.id.clone()
            glyph=kind_icon_of(entry.kind)
            title=entry.title
            meta=entry.group.clone()
            description=entry.description
            on_select=open
        />
    }
}

/// The row that leads from All to the rest of a kind.
#[component]
fn SeeAllRow(kind: SearchKind, total: usize, on_show_tab: Callback<SearchTab>) -> impl IntoView {
    let count = kind_count_of(kind, total);
    let value = format!("see-all:{}", kind.as_str());
    let show_kind = move |_| on_show_tab.run(SearchTab::Kind(kind));
    view! {
        <CommandItem value on_select=show_kind class=QUIET_ROW_CLASS>
            <span aria-hidden="true" class="size-7 shrink-0"></span>
            <span class="flex-1 truncate">"See all " {count}</span>
            <ArrowRightIcon />
        </CommandItem>
    }
}

#[component]
fn ResultSectionGroup(
    section: ResultSection,
    is_all_tab: bool,
    on_open: Callback<String>,
    on_show_tab: Callback<SearchTab>,
) -> impl IntoView {
    let kind = section.kind;
    let total = section.total;
    let has_more = total > section.items.len();
    let offers_see_all = is_all_tab && has_more;
    let shows_more_note = !is_all_tab && has_more;
    let heading = is_all_tab.then(|| kind.label().to_string());
    let more_note = more_note_of(&section);
    let row_of = move |item: RankedRecord| {
        view! { <ResultRow record=item.record on_open /> }
    };
    view! {
        <CommandGroup nostrip:heading=heading>
            {section.items.into_iter().map(row_of).collect_view()}
            {offers_see_all.then(|| view! { <SeeAllRow kind total on_show_tab /> })}
            {shows_more_note
                .then(|| {
                    view! { <p class="text-muted-foreground px-2 py-2 text-xs">{more_note}</p> }
                })}
        </CommandGroup>
    }
}

#[component]
pub fn ResultsView(
    sections: Vec<ResultSection>,
    tab: SearchTab,
    on_open: Callback<String>,
    on_show_tab: Callback<SearchTab>,
) -> impl IntoView {
    let is_all_tab = tab == SearchTab::All;
    let group_of = move |section: ResultSection| {
        view! { <ResultSectionGroup section is_all_tab on_open on_show_tab /> }
    };
    sections.into_iter().map(group_of).collect_view()
}

fn starting_icon_of(point: &StartingPoint) -> Icon {
    match point.kind {
        Some(kind) => kind_icon_of(kind),
        None => BookOpenIcon,
    }
}

#[component]
pub fn StartView(
    recent_searches: Vec<String>,
    on_pick_recent: Callback<String>,
    on_open: Callback<String>,
) -> impl IntoView {
    let has_recent = !recent_searches.is_empty();
    let recent_row_of = move |recent: String| {
        let value = format!("recent:{recent}");
        let picked = recent.clone();
        let pick = move |_| on_pick_recent.run(picked.clone());
        view! { <PaletteRow value glyph=HistoryIcon title=recent on_select=pick /> }
    };
    let point_row_of = move |point: &'static StartingPoint| {
        let open = move |_| on_open.run(point.href.to_string());
        view! {
            <PaletteRow
                value=format!("start:{}", point.href)
                glyph=starting_icon_of(point)
                title=point.title
                description=point.description
                on_select=open
            />
        }
    };
    let recent_group = has_recent.then(|| {
        view! {
            <CommandGroup heading="Recent searches">
                {recent_searches.into_iter().map(recent_row_of).collect_view()}
            </CommandGroup>
        }
    });
    view! {
        {recent_group}
        <CommandGroup heading="Start here">
            {STARTING_POINTS.iter().map(point_row_of).collect_view()}
        </CommandGroup>
    }
}

/// What a kind's tab shows before anything is typed: its pages, or its
/// items when its groups have no page.
#[component]
pub fn BrowseView(kind: SearchKind, on_open: Callback<String>) -> impl IntoView {
    let pages = browse_pages_of(kind);
    let has_pages = !pages.is_empty();
    if has_pages {
        let page_row_of = move |page: BrowsePage| {
            let open = move |_| on_open.run(page.href.to_string());
            view! {
                <PaletteRow
                    value=format!("page:{}", page.href)
                    glyph=kind_icon_of(kind)
                    title=page.name
                    meta=kind_count_of(kind, page.count)
                    on_select=open
                />
            }
        };
        let rows = pages.into_iter().map(page_row_of).collect_view();
        return view! { <CommandGroup>{rows}</CommandGroup> }.into_any();
    }
    let section_of = move |section: BrowseSection| {
        let records = section.records.into_iter();
        let rows = records.map(|record| view! { <ResultRow record on_open /> });
        let rows = rows.collect_view();
        view! { <CommandGroup heading=section.name>{rows}</CommandGroup> }
    };
    let sections = browse_sections_of(kind);
    sections
        .into_iter()
        .map(section_of)
        .collect_view()
        .into_any()
}

#[component]
pub fn EmptyView(
    query: String,
    tab: SearchTab,
    /// How many entries match in every kind.
    total_matches: usize,
    on_show_tab: Callback<SearchTab>,
    on_clear: Callback<()>,
) -> impl IntoView {
    let message = empty_message_of(&query, tab, total_matches);
    let action = match message.show_all_label {
        Some(label) => {
            let show_all = move |_| on_show_tab.run(SearchTab::All);
            view! {
                <PaletteRow
                    value="action:show-all".to_string()
                    glyph=LayoutGridIcon
                    title=label
                    on_select=show_all
                />
            }
        }
        None => {
            let clear = move |_| on_clear.run(());
            view! {
                <PaletteRow
                    value="action:clear".to_string()
                    glyph=XIcon
                    title="Clear the search"
                    on_select=clear
                />
            }
        }
    };
    view! {
        <div class="flex flex-col gap-0.5 px-2 pt-3 pb-2">
            <p class="text-foreground font-medium break-words">{message.title}</p>
            <p class="text-muted-foreground text-xs">{message.hint}</p>
        </div>
        {action}
    }
}
