use dioxus::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger, SelectValue,
};

struct Country {
    value: &'static str,
    name: &'static str,
}

impl PartialEq for Country {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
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
fn draw_country_label(value: String) -> Element {
    let mut rows = CONTINENTS
        .iter()
        .flat_map(|continent| continent.countries.iter());
    let found = rows.find(|country| country.value == value);
    let Some(country) = found else {
        return rsx! { "{value}" };
    };
    rsx! {
        CountryName { country }
    }
}

#[component]
fn CountryName(country: &'static Country) -> Element {
    rsx! {
        span { class: "flex min-w-0 items-center gap-2",
            span {
                aria_hidden: "true",
                class: "bg-foreground/[0.06] text-muted-foreground inline-flex h-4 w-6 shrink-0 items-center justify-center rounded-sm text-[10px] font-medium",
                "{country.value}"
            }
            span { class: "truncate", "{country.name}" }
        }
    }
}

/// Countries grouped by continent, each with its two-letter code.
#[component]
pub fn Select37() -> Element {
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Country" }
            Select { label_view: draw_country_label, default_value: "CA",
                SelectTrigger {
                    SelectValue { placeholder: "Pick a country" }
                }
                SelectContent {
                    for continent in CONTINENTS.iter() {
                        SelectGroup { key: "{continent.name}",
                            SelectLabel { "{continent.name}" }
                            for country in continent.countries.iter() {
                                SelectItem {
                                    key: "{country.value}",
                                    value: "{country.value}",
                                    label: "{country.name}",
                                    CountryName { country }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
