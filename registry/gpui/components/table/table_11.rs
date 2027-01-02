use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{CheckIcon, MonitorIcon, SmartphoneIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::sideways;

use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

#[derive(Clone)]
struct Availability {
    platform: &'static str,
    since: Option<&'static str>,
}

struct Feature {
    name: &'static str,
    desktop: &'static [Availability],
    mobile: &'static [Availability],
}

const FEATURES: &[Feature] = &[
    Feature {
        name: "Offline mode",
        desktop: &[
            Availability {
                platform: "macOS",
                since: Some("2.1"),
            },
            Availability {
                platform: "Windows",
                since: Some("2.1"),
            },
            Availability {
                platform: "Linux",
                since: Some("2.3"),
            },
            Availability {
                platform: "Web",
                since: None,
            },
        ],
        mobile: &[
            Availability {
                platform: "iOS",
                since: Some("3.0"),
            },
            Availability {
                platform: "iPadOS",
                since: Some("3.0"),
            },
            Availability {
                platform: "Android",
                since: Some("3.2"),
            },
        ],
    },
    Feature {
        name: "Screen recording",
        desktop: &[
            Availability {
                platform: "macOS",
                since: Some("1.8"),
            },
            Availability {
                platform: "Windows",
                since: Some("1.8"),
            },
            Availability {
                platform: "Linux",
                since: None,
            },
            Availability {
                platform: "Web",
                since: Some("2.4"),
            },
        ],
        mobile: &[
            Availability {
                platform: "iOS",
                since: None,
            },
            Availability {
                platform: "iPadOS",
                since: None,
            },
            Availability {
                platform: "Android",
                since: Some("3.4"),
            },
        ],
    },
    Feature {
        name: "Global shortcuts",
        desktop: &[
            Availability {
                platform: "macOS",
                since: Some("1.2"),
            },
            Availability {
                platform: "Windows",
                since: Some("1.2"),
            },
            Availability {
                platform: "Linux",
                since: Some("1.5"),
            },
            Availability {
                platform: "Web",
                since: None,
            },
        ],
        mobile: &[
            Availability {
                platform: "iOS",
                since: None,
            },
            Availability {
                platform: "iPadOS",
                since: Some("3.1"),
            },
            Availability {
                platform: "Android",
                since: None,
            },
        ],
    },
    Feature {
        name: "Live cursors",
        desktop: &[
            Availability {
                platform: "macOS",
                since: Some("2.6"),
            },
            Availability {
                platform: "Windows",
                since: Some("2.6"),
            },
            Availability {
                platform: "Linux",
                since: Some("2.6"),
            },
            Availability {
                platform: "Web",
                since: Some("2.6"),
            },
        ],
        mobile: &[
            Availability {
                platform: "iOS",
                since: Some("3.3"),
            },
            Availability {
                platform: "iPadOS",
                since: Some("3.3"),
            },
            Availability {
                platform: "Android",
                since: Some("3.3"),
            },
        ],
    },
];

fn grid_row_look() -> Look {
    Look::new().children_look(|look| {
        look.border_color(theme().border)
            .not_last(|look| look.hairline_r())
    })
}

fn availabilities_of(feature: &'static Feature) -> impl Iterator<Item = &'static Availability> {
    let desktop = feature.desktop.iter();
    desktop.chain(feature.mobile.iter())
}

fn availability_mark(since: Option<&'static str>) -> Roots {
    let Some(since) = since else {
        return Roots::new()
            .child(
                XIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground.opacity(0.6))
                        .flex()
                        .size_4(),
                ),
            )
            .child(div().look(Look::new().sr_only()).child("Not available"))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("No"),
            );
    };
    Roots::new()
        .child(
            CheckIcon::new().look(
                Look::new()
                    .text_color(theme().success_foreground)
                    .flex()
                    .size_4(),
            ),
        )
        .child(
            div()
                .look(Look::new().sr_only())
                .child("Available since version"),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0))
                        .font_weight(FontWeight::MEDIUM)
                        .tabular(),
                )
                .child(since),
        )
}

pub struct Table11 {
    key: Key,
}

component!(Table11);
ndekoui_gpui::default_new!(Table11);

#[allow(dead_code)]
impl Table11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let first = &FEATURES[0];
        let desktop_span = first.desktop.len();
        let mobile_span = first.mobile.len();
        let header_row_look = cn([
            grid_row_look(),
            Look::new().hover(|look| look.bg(transparent_black())),
        ]);
        div().look(Look::new().w_full()).child(
            Table::new()
                .child(
                    TableHeader::new()
                        .look(
                            Look::new()
                                .descendants("tr", |look| look.first(|look| look.border_b_0())),
                        )
                        .child(
                            TableRow::new()
                                .look(header_row_look.clone())
                                .child(TableCell::new())
                                .child(
                                    TableHead::new()
                                        .look(
                                            Look::new()
                                                .hairline_b()
                                                .border_color(theme().border)
                                                .text_center(),
                                        )
                                        .colspan(desktop_span)
                                        .child(
                                            div()
                                                .look(Look::new().flex().items_center().gap_1p5())
                                                .child(
                                                    MonitorIcon::new().look(Look::new().size_4()),
                                                )
                                                .child("Desktop"),
                                        ),
                                )
                                .child(
                                    TableHead::new()
                                        .look(
                                            Look::new()
                                                .hairline_b()
                                                .border_color(theme().border)
                                                .text_center(),
                                        )
                                        .colspan(mobile_span)
                                        .child(
                                            div()
                                                .look(Look::new().flex().items_center().gap_1p5())
                                                .child(
                                                    SmartphoneIcon::new()
                                                        .look(Look::new().size_4()),
                                                )
                                                .child("Mobile"),
                                        ),
                                ),
                        )
                        .child(
                            TableRow::new()
                                .look(header_row_look)
                                .child(TableCell::new())
                                .children(availabilities_of(first).map(|availability| {
                                    TableHead::new()
                                        .key(availability.platform)
                                        .look(
                                            Look::new()
                                                .text_color(theme().foreground)
                                                .h_auto()
                                                .py_3()
                                                .items_center()
                                                .justify_end()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(sideways::upward(availability.platform))
                                })),
                        ),
                )
                .child(TableBody::new().children(FEATURES.iter().map(|feature| {
                    TableRow::new()
                        .key(feature.name)
                        .look(grid_row_look())
                        .child(
                            TableHead::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().foreground)
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(feature.name),
                        )
                        .children(availabilities_of(feature).map(|availability| {
                            TableCell::new()
                                .key(availability.platform)
                                .look(Look::new().flex().flex_col().gap_y_1().text_center())
                                .children(availability_mark(availability.since))
                        }))
                }))),
        )
    }
}
