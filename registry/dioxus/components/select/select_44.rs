use dioxus::prelude::*;
use ndekoui_dioxus::combobox::use_combobox_items;
use ndekoui_dioxus::icons::SearchIcon;

use crate::components::ui::combobox::{
    Combobox, ComboboxContent, ComboboxEmpty, ComboboxGroup, ComboboxGroupLabel, ComboboxInput,
    ComboboxItem, ComboboxList, ComboboxSelectTrigger, ComboboxValue, ItemLabel,
};
use crate::components::ui::field::{Field, FieldLabel};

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

const CODE_BADGE: &str = "bg-foreground/[0.06] text-muted-foreground inline-flex h-4 w-6 shrink-0 items-center justify-center rounded-sm text-[10px] font-medium";

fn countries() -> impl Iterator<Item = &'static Country> {
    CONTINENTS
        .iter()
        .flat_map(|continent| continent.items.iter())
}

/// The label the trigger shows for one row's value.
fn country_item_label(row: &Country) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels the trigger shows for every country of every continent.
fn countries_item_labels() -> Vec<ItemLabel> {
    countries().map(country_item_label).collect()
}

/// The row that holds `value`.
fn country_of(value: &str) -> Option<&'static Country> {
    let mut rows = countries();
    rows.find(|country| country.value == value)
}

/// Whether the query keeps the country of `value`.
fn is_kept(kept: &[ItemLabel], value: &str) -> bool {
    kept.iter().any(|item| item.value == value)
}

/// The countries of a continent the query keeps.
fn kept_countries_of(continent: &'static Continent, kept: &[ItemLabel]) -> Vec<&'static Country> {
    let rows = continent.items.iter();
    rows.filter(|country| is_kept(kept, country.value))
        .collect()
}

fn country_name(country: &Country) -> Element {
    rsx! {
        span { class: "flex min-w-0 items-center gap-2",
            span { aria_hidden: "true", class: CODE_BADGE, "{country.value}" }
            span { class: "truncate", "{country.label}" }
        }
    }
}

/// The chosen country's name, or the prompt while none is chosen.
fn selected_country_of(values: Vec<String>) -> Element {
    let first = values.first();
    let found = first.and_then(|value| country_of(value));
    let Some(country) = found else {
        return rsx! { "Pick a country" };
    };
    country_name(country)
}

/// The continents with the countries the query keeps; a continent whose
/// countries are all filtered out is left out.
#[component]
fn CountryGroups() -> Element {
    let kept = use_combobox_items();
    let kept = kept();
    rsx! {
        for continent in CONTINENTS.iter() {
            if !kept_countries_of(continent, &kept).is_empty() {
                ComboboxGroup { key: "{continent.continent}",
                    ComboboxGroupLabel { "{continent.continent}" }
                    for country in kept_countries_of(continent, &kept) {
                        ComboboxItem { key: "{country.value}", value: country.value, {country_name(country)} }
                    }
                }
            }
        }
    }
}

/// A searchable country select whose countries sit under their continent.
#[component]
pub fn Select44() -> Element {
    let items = countries_item_labels();
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Country" }
            Combobox { items,
                ComboboxSelectTrigger {
                    ComboboxValue { render: selected_country_of }
                }
                ComboboxContent { class: "flex flex-col p-0",
                    div { class: "hairline-b border-border flex h-10 shrink-0 items-center gap-2 px-3",
                        SearchIcon { class: "text-muted-foreground size-4 shrink-0" }
                        ComboboxInput {
                            aria_label: "Search countries",
                            "placeholder": "Search countries",
                            class: "h-full px-0",
                        }
                    }
                    ComboboxEmpty { "No country matches your search." }
                    ComboboxList { class: "max-h-72 overflow-y-auto p-1 empty:hidden", CountryGroups {} }
                }
            }
        }
    }
}
