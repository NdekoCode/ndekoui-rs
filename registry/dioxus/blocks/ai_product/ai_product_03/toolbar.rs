use dioxus::prelude::*;
use ndekoui_dioxus::icons::SearchIcon;

use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::select_native::SelectNative;

use super::data::{LeadStatus, OWNERS};
use super::session::{OwnerFilter, StatusFilter};

const ALL: &str = "all";

/// The status filters, each with the value its segment carries.
static STATUS_FILTERS: [(&str, StatusFilter); 4] = [
    (ALL, StatusFilter::All),
    ("new", StatusFilter::Only(LeadStatus::New)),
    ("contacted", StatusFilter::Only(LeadStatus::Contacted)),
    ("qualified", StatusFilter::Only(LeadStatus::Qualified)),
];

fn status_label_of(filter: StatusFilter) -> &'static str {
    let StatusFilter::Only(status) = filter else {
        return "All";
    };
    status.label()
}

fn status_segments() -> Vec<Segment> {
    let segments = STATUS_FILTERS
        .iter()
        .map(|(value, filter)| Segment::new(*value, status_label_of(*filter)));
    segments.collect()
}

fn status_value_of(status: StatusFilter) -> &'static str {
    let found = STATUS_FILTERS.iter().find(|(_, filter)| *filter == status);
    found.map_or(ALL, |(value, _)| *value)
}

fn status_filter_of(value: &str) -> Option<StatusFilter> {
    let found = STATUS_FILTERS
        .iter()
        .find(|(candidate, _)| *candidate == value);
    found.map(|(_, filter)| *filter)
}

fn owner_value_of(owner: OwnerFilter) -> &'static str {
    let OwnerFilter::Only(id) = owner else {
        return ALL;
    };
    id
}

fn owner_filter_of(value: &str) -> Option<OwnerFilter> {
    if value == ALL {
        return Some(OwnerFilter::All);
    }
    let owner = OWNERS.iter().find(|candidate| candidate.id == value)?;
    Some(OwnerFilter::Only(owner.id))
}

/// The search field, the status segments and the owner select above the
/// leads.
#[component]
pub fn Toolbar(
    query: String,
    status: StatusFilter,
    owner: OwnerFilter,
    on_query: EventHandler<String>,
    on_status: EventHandler<StatusFilter>,
    on_owner: EventHandler<OwnerFilter>,
) -> Element {
    let status_value = status_value_of(status);
    let owner_value = owner_value_of(owner);
    let is_all_owners = owner_value == ALL;
    let pick_status = move |value: String| {
        let Some(picked) = status_filter_of(&value) else {
            return;
        };
        on_status.call(picked);
    };
    let pick_owner = move |event: FormEvent| {
        let value = event.value();
        let Some(picked) = owner_filter_of(&value) else {
            return;
        };
        on_owner.call(picked);
    };
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            div { class: "relative min-w-44 flex-1",
                SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
                Input {
                    r#type: "search",
                    aria_label: "Search leads",
                    "data-leads-search": "true",
                    autocomplete: "off",
                    placeholder: "Search name, company or city",
                    value: query,
                    on_value_change: move |text: String| on_query.call(text),
                    class: "ps-8",
                }
            }
            Segments {
                label: "Status",
                value: status_value,
                segments: status_segments(),
                on_value_change: pick_status,
            }
            SelectNative { aria_label: "Owner", onchange: pick_owner, class: "w-36",
                option { value: ALL, selected: is_all_owners, "All owners" }
                for candidate in OWNERS.iter() {
                    option {
                        key: "{candidate.id}",
                        value: candidate.id,
                        selected: owner_value == candidate.id,
                        "{candidate.name}"
                    }
                }
            }
        }
    }
}
