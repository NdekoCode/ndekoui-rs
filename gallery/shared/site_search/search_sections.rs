//! The results and the pages each tab of the search shows, as
//! `app/_site/site-search/search-sections.ts` groups them.

use std::cmp::Reverse;

use super::search_kinds::{SEARCH_KINDS, SearchKind, SearchTab};
use super::search_score::{RankedRecord, SEARCH_RECORDS, SearchRecord};

/// The best matches of one kind.
#[derive(Clone, PartialEq)]
pub struct ResultSection {
    pub kind: SearchKind,
    pub items: Vec<RankedRecord>,
    pub total: usize,
}

/// A page that lists items of one kind.
#[derive(Clone, PartialEq)]
pub struct BrowsePage {
    pub name: &'static str,
    pub href: &'static str,
    pub count: usize,
}

/// The items of a group that has no page of its own.
#[derive(Clone, PartialEq)]
pub struct BrowseSection {
    pub name: &'static str,
    pub records: Vec<&'static SearchRecord>,
}

/// Enough to show the best of each kind side by side; the kind's tab holds
/// the rest.
const ALL_TAB_LIMIT: usize = 4;

/// Past this many rows a longer query finds faster than scrolling.
const KIND_TAB_LIMIT: usize = 50;

/// The section of `kind`, when something in it matches.
fn section_of(kind: SearchKind, ranked: &[RankedRecord], limit: usize) -> Option<ResultSection> {
    let of_kind = ranked.iter().filter(|item| item.record.entry.kind == kind);
    let mut items: Vec<RankedRecord> = of_kind.copied().collect();
    let total = items.len();
    if total == 0 {
        return None;
    }
    items.truncate(limit);
    Some(ResultSection { kind, items, total })
}

fn best_score_of(section: &ResultSection) -> u32 {
    let first = section.items.first();
    first.map(|item| item.score).unwrap_or_default()
}

/// In All, the kind holding the best match comes first; a tie keeps the
/// order of the tabs.
pub fn sections_for_tab(ranked: &[RankedRecord], tab: SearchTab) -> Vec<ResultSection> {
    if let SearchTab::Kind(kind) = tab {
        let section = section_of(kind, ranked, KIND_TAB_LIMIT);
        return section.into_iter().collect();
    }
    let mut sections = Vec::new();
    for kind in SEARCH_KINDS {
        let section = section_of(kind, ranked, ALL_TAB_LIMIT);
        sections.extend(section);
    }
    sections.sort_by_key(|section| Reverse(best_score_of(section)));
    sections
}

/// How many entries `tab` holds: those that match, or all of them while
/// nothing is typed.
pub fn tab_count_of(tab: SearchTab, ranked: &[RankedRecord], has_query: bool) -> usize {
    if has_query {
        let matches = ranked
            .iter()
            .filter(|item| tab.holds(item.record.entry.kind));
        return matches.count();
    }
    let entries = SEARCH_RECORDS
        .iter()
        .filter(|record| tab.holds(record.entry.kind));
    entries.count()
}

fn records_of_kind(kind: SearchKind) -> impl Iterator<Item = &'static SearchRecord> {
    let records = SEARCH_RECORDS.iter();
    records.filter(move |record| record.entry.kind == kind)
}

pub fn browse_pages_of(kind: SearchKind) -> Vec<BrowsePage> {
    let mut pages: Vec<BrowsePage> = Vec::new();
    for record in records_of_kind(kind) {
        let Some(href) = record.entry.group_href.as_deref() else {
            continue;
        };
        let known = pages.iter_mut().find(|page| page.href == href);
        if let Some(page) = known {
            page.count += 1;
            continue;
        }
        pages.push(BrowsePage {
            name: &record.entry.group,
            href,
            count: 1,
        });
    }
    pages
}

pub fn browse_sections_of(kind: SearchKind) -> Vec<BrowseSection> {
    let mut sections: Vec<BrowseSection> = Vec::new();
    for record in records_of_kind(kind) {
        let name = record.entry.group.as_str();
        let known = sections.iter_mut().find(|section| section.name == name);
        if let Some(section) = known {
            section.records.push(record);
            continue;
        }
        sections.push(BrowseSection {
            name,
            records: vec![record],
        });
    }
    sections
}
