use ndekoui_gpui::combobox::use_combobox_items;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::combobox::{
    Combobox, ComboboxContent, ComboboxEmpty, ComboboxGroup, ComboboxGroupLabel, ComboboxInput,
    ComboboxItem, ComboboxList, ComboboxSelectTrigger, ComboboxValue, ItemLabel,
};
use crate::components::ui::field::{Field, FieldLabel};

#[derive(Clone)]
struct Country {
    value: &'static str,
    label: &'static str,
}

struct Continent {
    continent: &'static str,
    items: &'static [Country],
}

const CONTINENTS: &[Continent] = &[
    Continent {
        continent: "America",
        items: &[
            Country {
                value: "US",
                label: "United States",
            },
            Country {
                value: "CA",
                label: "Canada",
            },
            Country {
                value: "MX",
                label: "Mexico",
            },
        ],
    },
    Continent {
        continent: "Africa",
        items: &[
            Country {
                value: "CD",
                label: "DR Congo",
            },
            Country {
                value: "ZA",
                label: "South Africa",
            },
            Country {
                value: "NG",
                label: "Nigeria",
            },
            Country {
                value: "MA",
                label: "Morocco",
            },
        ],
    },
    Continent {
        continent: "Asia",
        items: &[
            Country {
                value: "CN",
                label: "China",
            },
            Country {
                value: "JP",
                label: "Japan",
            },
            Country {
                value: "IN",
                label: "India",
            },
        ],
    },
    Continent {
        continent: "Europe",
        items: &[
            Country {
                value: "GB",
                label: "United Kingdom",
            },
            Country {
                value: "FR",
                label: "France",
            },
            Country {
                value: "DE",
                label: "Germany",
            },
        ],
    },
    Continent {
        continent: "Oceania",
        items: &[
            Country {
                value: "AU",
                label: "Australia",
            },
            Country {
                value: "NZ",
                label: "New Zealand",
            },
        ],
    },
];

fn code_badge_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .text_color(theme().muted_foreground)
        .flex()
        .h_4()
        .w_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .text_size(px(10.0))
        .font_weight(FontWeight::MEDIUM)
}

fn countries() -> impl Iterator<Item = &'static Country> {
    CONTINENTS
        .iter()
        .flat_map(|continent| continent.items.iter())
}

fn country_item_label(row: &Country) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn countries_item_labels() -> Vec<ItemLabel> {
    countries().map(country_item_label).collect()
}

fn country_of(value: &str) -> Option<&'static Country> {
    let mut rows = countries();
    rows.find(|country| country.value == value)
}

fn is_kept(kept: &[ItemLabel], value: &str) -> bool {
    kept.iter().any(|item| item.value == value)
}

fn kept_countries_of(continent: &'static Continent, kept: &[ItemLabel]) -> Vec<&'static Country> {
    let rows = continent.items.iter();
    rows.filter(|country| is_kept(kept, country.value))
        .collect()
}

fn country_name(country: &Country) -> AnyElement {
    div()
        .look(Look::new().flex().min_w_0().items_center().gap_2())
        .child(
            div()
                .look(code_badge_look())
                .data("aria-hidden", true)
                .child(country.value),
        )
        .child(div().look(Look::new().truncate()).child(country.label))
        .into_any_element()
}

fn selected_country_of(values: Vec<String>) -> AnyElement {
    let first = values.first();
    let found = first.and_then(|value| country_of(value));
    let Some(country) = found else {
        return "Pick a country".into_any_element();
    };
    country_name(country)
}

struct CountryGroups {
    key: Key,
}

roots!(CountryGroups);

impl CountryGroups {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for CountryGroups {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let kept = use_combobox_items(window, cx);
        let kept = kept();
        Roots::new().children(
            CONTINENTS
                .iter()
                .filter(|&continent| !kept_countries_of(continent, &kept).is_empty())
                .map(|continent| {
                    ComboboxGroup::new()
                        .key(continent.continent)
                        .child(ComboboxGroupLabel::new().child(continent.continent))
                        .children(
                            kept_countries_of(continent, &kept)
                                .into_iter()
                                .map(|country| {
                                    ComboboxItem::new()
                                        .key(country.value)
                                        .value(country.value)
                                        .child(country_name(country))
                                }),
                        )
                }),
        )
    }
}

pub struct Select44 {
    key: Key,
}

component!(Select44);
ndekoui_gpui::default_new!(Select44);

#[allow(dead_code)]
impl Select44 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select44 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = countries_item_labels();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Country"))
            .child(
                Combobox::new()
                    .items(items)
                    .child(
                        ComboboxSelectTrigger::new()
                            .child(ComboboxValue::new().render(selected_country_of)),
                    )
                    .child(
                        ComboboxContent::new()
                            .look(Look::new().flex().flex_col().p_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hairline_b()
                                            .border_color(theme().border)
                                            .flex()
                                            .h_10()
                                            .flex_shrink_0()
                                            .items_center()
                                            .gap_2()
                                            .px_3(),
                                    )
                                    .child(
                                        SearchIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_4()
                                                .flex_shrink_0(),
                                        ),
                                    )
                                    .child(
                                        ComboboxInput::new()
                                            .look(Look::new().h_full().px_0())
                                            .aria_label("Search countries")
                                            .placeholder("Search countries"),
                                    ),
                            )
                            .child(ComboboxEmpty::new().child("No country matches your search."))
                            .child(
                                ComboboxList::new()
                                    .look(
                                        Look::new()
                                            .max_h_72()
                                            .overflow_y_scroll()
                                            .p_1()
                                            .empty(|look| look.hidden()),
                                    )
                                    .child(CountryGroups::new()),
                            ),
                    ),
            )
    }
}
