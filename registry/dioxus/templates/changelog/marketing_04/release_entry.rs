use dioxus::prelude::*;

use crate::components::ui::chip::Chip;

use super::data::{Release, TagStyle, tag_style_of};

const ENTRY: &str = "focus-visible:ring-ring/25 grid gap-3 rounded-lg outline-none focus-visible:ring-[3px] md:grid-cols-[10rem_minmax(0,1fr)] md:gap-8";

const BULLET: &str = "bg-foreground/25 size-1 shrink-0 translate-y-[-0.2em] rounded-full";

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn month_of(month: &str) -> &'static str {
    let number: usize = month.parse().unwrap_or(1);
    let index = number.saturating_sub(1);
    let name = MONTHS.get(index);
    name.copied().unwrap_or_default()
}

/// An ISO date as `d MMM yyyy` writes it: `28 Oct 2026`.
fn readable_date_of(iso_date: &str) -> String {
    let mut parts = iso_date.split('-');
    let year = parts.next().unwrap_or_default();
    let month = parts.next().unwrap_or_default();
    let day = parts.next().unwrap_or_default();
    let month_name = month_of(month);
    let day_number: u32 = day.parse().unwrap_or(1);
    format!("{day_number} {month_name} {year}")
}

/// The id of a release's entry, which "Load more" focuses.
pub fn release_anchor_of(version: &str) -> String {
    format!("marketing-04-release-{version}")
}

/// One release: its date and version beside its title, kinds of change,
/// summary and list of changes.
#[component]
pub fn ReleaseEntry(release: Release) -> Element {
    let readable_date = readable_date_of(release.date);
    let anchor = release_anchor_of(release.version);
    let title_id = format!("{anchor}-title");
    let tag_styles: Vec<TagStyle> = release.tags.iter().map(|tag| tag_style_of(*tag)).collect();
    rsx! {
        article {
            id: "{anchor}",
            tabindex: "-1",
            aria_labelledby: "{title_id}",
            class: ENTRY,
            div { class: "flex items-baseline gap-3 md:flex-col md:gap-1",
                time { datetime: release.date, class: "text-[13px] font-medium", "{readable_date}" }
                span { class: "text-muted-foreground text-xs tabular-nums", "Version {release.version}" }
            }
            div { class: "flex flex-col gap-3",
                div { class: "flex flex-col gap-2",
                    h2 {
                        id: "{title_id}",
                        class: "text-lg font-semibold text-balance",
                        "{release.title}"
                    }
                    ul {
                        aria_label: "Kind of change",
                        class: "flex flex-wrap gap-1.5",
                        for tag_style in tag_styles {
                            li { key: "{tag_style.label}",
                                Chip { color: tag_style.color, "{tag_style.label}" }
                            }
                        }
                    }
                }
                p { class: "text-muted-foreground max-w-2xl text-sm leading-relaxed text-pretty",
                    "{release.summary}"
                }
                ul { class: "flex flex-col gap-1.5 text-[13px]",
                    for change in release.changes.iter() {
                        li {
                            key: "{change}",
                            class: "flex items-baseline gap-2.5",
                            span { aria_hidden: "true", class: BULLET }
                            "{change}"
                        }
                    }
                }
            }
        }
    }
}
