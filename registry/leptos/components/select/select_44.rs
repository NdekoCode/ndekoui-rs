use leptos::prelude::*;
use ndekoui_leptos::combobox::use_combobox_items;
use ndekoui_leptos::icons::SearchIcon;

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

fn country_name(country: &'static Country) -> impl IntoView + use<> {
    let code = country.value;
    let label = country.label;
    view! {
        <span class="flex min-w-0 items-center gap-2">
            <span aria-hidden="true" class=CODE_BADGE>
                {code}
            </span>
            <span class="truncate">{label}</span>
        </span>
    }
}

/// The chosen country's name, or the prompt while none is chosen.
fn selected_country_of(values: Vec<String>) -> AnyView {
    let first = values.first();
    let found = first.and_then(|value| country_of(value));
    let Some(country) = found else {
        return "Pick a country".into_any();
    };
    country_name(country).into_any()
}

fn country_item(country: &'static Country) -> impl IntoView + use<> {
    let value = country.value;
    view! { <ComboboxItem value=value>{country_name(country)}</ComboboxItem> }
}

/// A continent's group, or nothing when the query keeps none of its
/// countries.
fn group_of(continent: &'static Continent, kept: &[ItemLabel]) -> Option<AnyView> {
    let rows = kept_countries_of(continent, kept);
    if rows.is_empty() {
        return None;
    }
    let items = move || {
        let items = rows.iter().copied().map(country_item);
        items.collect_view()
    };
    let label = continent.continent;
    let group = view! {
        <ComboboxGroup>
            <ComboboxGroupLabel>{label}</ComboboxGroupLabel>
            {items}
        </ComboboxGroup>
    };
    Some(group.into_any())
}

/// The continents with the countries the query keeps.
#[component]
fn CountryGroups() -> impl IntoView {
    let kept = use_combobox_items();
    move || {
        let kept = kept.get();
        let groups = CONTINENTS
            .iter()
            .filter_map(|continent| group_of(continent, &kept));
        groups.collect_view()
    }
}

/// A searchable country select whose countries sit under their continent.
#[component]
pub fn Select44() -> impl IntoView {
    let items = countries_item_labels();
    let chosen = Callback::new(selected_country_of);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Country"</FieldLabel>
            <Combobox items=items>
                <ComboboxSelectTrigger>
                    <ComboboxValue children=chosen />
                </ComboboxSelectTrigger>
                <ComboboxContent class="flex flex-col p-0">
                    <div class="hairline-b border-border flex h-10 shrink-0 items-center gap-2 px-3">
                        <SearchIcon class="text-muted-foreground size-4 shrink-0" />
                        <ComboboxInput
                            attr:aria-label="Search countries"
                            attr:placeholder="Search countries"
                            class="h-full px-0"
                        />
                    </div>
                    <ComboboxEmpty>"No country matches your search."</ComboboxEmpty>
                    <ComboboxList class="max-h-72 overflow-y-auto p-1 empty:hidden">
                        <CountryGroups />
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}
