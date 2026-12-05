use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger, SelectValue,
};

struct Country {
    value: &'static str,
    name: &'static str,
}

struct Continent {
    name: &'static str,
    countries: &'static [Country],
}

const CONTINENTS: &[Continent] = &[
    Continent {
        name: "America",
        countries: &[
            Country {
                value: "US",
                name: "United States",
            },
            Country {
                value: "CA",
                name: "Canada",
            },
            Country {
                value: "MX",
                name: "Mexico",
            },
        ],
    },
    Continent {
        name: "Africa",
        countries: &[
            Country {
                value: "CD",
                name: "DR Congo",
            },
            Country {
                value: "ZA",
                name: "South Africa",
            },
            Country {
                value: "NG",
                name: "Nigeria",
            },
            Country {
                value: "MA",
                name: "Morocco",
            },
        ],
    },
    Continent {
        name: "Asia",
        countries: &[
            Country {
                value: "CN",
                name: "China",
            },
            Country {
                value: "JP",
                name: "Japan",
            },
            Country {
                value: "IN",
                name: "India",
            },
        ],
    },
    Continent {
        name: "Europe",
        countries: &[
            Country {
                value: "GB",
                name: "United Kingdom",
            },
            Country {
                value: "FR",
                name: "France",
            },
            Country {
                value: "DE",
                name: "Germany",
            },
        ],
    },
    Continent {
        name: "Oceania",
        countries: &[
            Country {
                value: "AU",
                name: "Australia",
            },
            Country {
                value: "NZ",
                name: "New Zealand",
            },
        ],
    },
];

/// The label the trigger shows for a value of `COUNTRIES`, or the value
/// itself when no row holds it.
fn draw_country_label(value: String) -> AnyView {
    let mut rows = CONTINENTS
        .iter()
        .flat_map(|continent| continent.countries.iter());
    let found = rows.find(|country| country.value == value);
    let Some(country) = found else {
        return value.into_any();
    };
    view! { <CountryName country=country /> }.into_any()
}

fn country_of(country: &'static Country) -> impl IntoView + use<> {
    let value = country.value;
    let label = country.name;
    view! {
        <SelectItem value=value label=label>
            <CountryName country=country />
        </SelectItem>
    }
}

fn continent_of(continent: &'static Continent) -> impl IntoView + use<> {
    let countries = move || {
        let countries = continent.countries.iter().map(country_of);
        countries.collect_view()
    };
    let text = continent.name;
    view! {
        <SelectGroup>
            <SelectLabel>{text}</SelectLabel>
            {countries}
        </SelectGroup>
    }
}

#[component]
fn CountryName(country: &'static Country) -> impl IntoView {
    view! {
        <span class="flex min-w-0 items-center gap-2">
            <span
                aria-hidden="true"
                class="bg-foreground/[0.06] text-muted-foreground inline-flex h-4 w-6 shrink-0 items-center justify-center rounded-sm text-[10px] font-medium"
            >
                {country.value}
            </span>
            <span class="truncate">{country.name}</span>
        </span>
    }
}

/// Countries grouped by continent, each with its two-letter code.
#[component]
pub fn Select37() -> impl IntoView {
    let continents = move || {
        let continents = CONTINENTS.iter().map(continent_of);
        continents.collect_view()
    };
    let label_view = Callback::new(draw_country_label);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Country"</FieldLabel>
            <Select label_view=label_view default_value="CA">
                <SelectTrigger>
                    <SelectValue placeholder="Pick a country" />
                </SelectTrigger>
                <SelectContent>{continents}</SelectContent>
            </Select>
        </Field>
    }
}
