use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::SearchIcon;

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

/// One choice of the owner select. The attribute draws the choice on the
/// server; the property moves the select when the filters change later.
#[component]
fn OwnerOption(
    value: &'static str,
    label: &'static str,
    owner: Signal<OwnerFilter>,
) -> impl IntoView {
    let is_picked = move || owner_value_of(owner.get()) == value;
    view! {
        <option value=value selected=is_picked prop:selected=is_picked>
            {label}
        </option>
    }
}

/// The search field, the status segments and the owner select above the
/// leads.
#[component]
pub fn Toolbar(
    query: Signal<String>,
    status: Signal<StatusFilter>,
    owner: Signal<OwnerFilter>,
    on_query: Callback<String>,
    on_status: Callback<StatusFilter>,
    on_owner: Callback<OwnerFilter>,
) -> impl IntoView {
    let status_value = Signal::derive(move || {
        let value = status_value_of(status.get());
        value.to_string()
    });
    let pick_status = Callback::new(move |value: String| {
        let Some(picked) = status_filter_of(&value) else {
            return;
        };
        on_status.run(picked);
    });
    let pick_owner = move |event: ev::Event| {
        let value = event_target_value(&event);
        let Some(picked) = owner_filter_of(&value) else {
            return;
        };
        on_owner.run(picked);
    };
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <div class="relative min-w-44 flex-1">
                <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
                <Input
                    attr:r#type="search"
                    attr:aria-label="Search leads"
                    attr:data-leads-search="true"
                    attr:autocomplete="off"
                    attr:placeholder="Search name, company or city"
                    value=query
                    on_value_change=on_query
                    class="ps-8"
                />
            </div>
            <Segments
                label="Status"
                value=status_value
                segments=status_segments()
                on_value_change=pick_status
            />
            <SelectNative attr:aria-label="Owner" on:change=pick_owner class="w-36">
                <OwnerOption value=ALL label="All owners" owner=owner />
                {OWNERS
                    .iter()
                    .map(|candidate| {
                        view! { <OwnerOption value=candidate.id label=candidate.name owner=owner /> }
                    })
                    .collect_view()}
            </SelectNative>
        </div>
    }
}
