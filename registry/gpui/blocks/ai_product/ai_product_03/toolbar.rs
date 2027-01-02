use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::select_native::{SelectNative, SelectOption};

use super::data::{LeadStatus, OWNERS};
use super::session::{OwnerFilter, StatusFilter};

const ALL: &str = "all";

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

pub struct Toolbar {
    key: Key,
    query: String,
    status: StatusFilter,
    owner: OwnerFilter,
    on_query: EventHandler<String>,
    on_status: EventHandler<StatusFilter>,
    on_owner: EventHandler<OwnerFilter>,
}

component!(Toolbar);

#[allow(dead_code)]
impl Toolbar {
    #[track_caller]
    pub fn new(status: StatusFilter, owner: OwnerFilter) -> Self {
        Self {
            key: Key::here(),
            query: String::new(),
            status,
            owner,
            on_query: Callback::new(|_| {}),
            on_status: Callback::new(|_| {}),
            on_owner: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn on_query(mut self, on_query: impl Fn(String) + 'static) -> Self {
        self.on_query = Callback::new(on_query);
        self
    }

    pub fn on_status(mut self, on_status: impl Fn(StatusFilter) + 'static) -> Self {
        self.on_status = Callback::new(on_status);
        self
    }

    pub fn on_owner(mut self, on_owner: impl Fn(OwnerFilter) + 'static) -> Self {
        self.on_owner = Callback::new(on_owner);
        self
    }
}

impl RenderOnce for Toolbar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            query,
            status,
            owner,
            on_query,
            on_status,
            on_owner,
            ..
        } = self;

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
        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_2())
            .child(
                div()
                    .look(Look::new().relative().min_w(rems(11.0)).flex_1())
                    .child(
                        SearchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .pointer_events_none()
                                .absolute()
                                .left_2p5()
                                .top_1_2()
                                .size_4()
                                .translate_y(relative(-0.5)),
                        ),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().pl_8())
                            .r#type("search")
                            .aria_label("Search leads")
                            .data("leads-search", true)
                            .placeholder("Search name, company or city")
                            .value(query)
                            .on_value_change(move |text: String| on_query.call(text)),
                    ),
            )
            .child(
                Segments::new()
                    .label("Status")
                    .value(status_value)
                    .segments(status_segments())
                    .on_value_change(pick_status),
            )
            .child(
                SelectNative::new()
                    .look(Look::new().w(rems(9.0)))
                    .aria_label("Owner")
                    .on_change(pick_owner)
                    .child(
                        SelectOption::new()
                            .value(ALL)
                            .selected(is_all_owners)
                            .child("All owners"),
                    )
                    .children(OWNERS.iter().map(|candidate| {
                        SelectOption::new()
                            .key(candidate.id)
                            .value(candidate.id)
                            .selected(owner_value == candidate.id)
                            .child(candidate.name)
                    })),
            )
    }
}
