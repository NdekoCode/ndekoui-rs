use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger, SelectValue,
};

#[derive(Clone)]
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

fn draw_country_label(value: String) -> AnyElement {
    let mut rows = CONTINENTS
        .iter()
        .flat_map(|continent| continent.countries.iter());
    let found = rows.find(|country| country.value == value);
    let Some(country) = found else {
        return value.into_any_element();
    };
    CountryName::new(country).into_any_element()
}

struct CountryName {
    key: Key,
    country: &'static Country,
}

component!(CountryName);

impl CountryName {
    #[track_caller]
    pub fn new(country: &'static Country) -> Self {
        Self {
            key: Key::here(),
            country,
        }
    }
}

impl RenderOnce for CountryName {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { country, .. } = self;

        div()
            .look(Look::new().flex().min_w_0().items_center().gap_2())
            .child(
                div()
                    .look(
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
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .data("aria-hidden", true)
                    .child(country.value),
            )
            .child(div().look(Look::new().truncate()).child(country.name))
    }
}

pub struct Select37 {
    key: Key,
}

component!(Select37);
ndekoui_gpui::default_new!(Select37);

#[allow(dead_code)]
impl Select37 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select37 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Country"))
            .child(
                Select::new()
                    .label_view(Callback::new(draw_country_label))
                    .default_value("CA")
                    .child(
                        SelectTrigger::new()
                            .child(SelectValue::new().placeholder("Pick a country")),
                    )
                    .child(
                        SelectContent::new().children(CONTINENTS.iter().map(|continent| {
                            SelectGroup::new()
                                .key(continent.name)
                                .child(SelectLabel::new().child(continent.name))
                                .children(continent.countries.iter().map(|country| {
                                    SelectItem::new()
                                        .key(country.value)
                                        .value(country.value)
                                        .label(country.name)
                                        .child(CountryName::new(country))
                                }))
                        })),
                    ),
            )
    }
}
