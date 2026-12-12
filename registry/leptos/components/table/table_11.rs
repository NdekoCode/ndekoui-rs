use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, MonitorIcon, SmartphoneIcon, XIcon};

use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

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

const GRID_ROW: &str = "*:border-border [&>:not(:last-child)]:hairline-r";

const VERTICAL_LABEL: &str = "relative left-[calc(50%-0.5rem)] block rotate-180 leading-4 whitespace-nowrap [text-orientation:sideways] [writing-mode:vertical-rl]";

/// Nothing, for a cell that stays empty.
fn no_content() -> impl IntoView {}

/// Every availability of a feature: desktop first, then mobile.
fn availabilities_of(feature: &'static Feature) -> impl Iterator<Item = &'static Availability> {
    let desktop = feature.desktop.iter();
    desktop.chain(feature.mobile.iter())
}

fn availability_mark(since: Option<&'static str>) -> AnyView {
    let Some(since) = since else {
        let none = view! {
            <XIcon class="text-muted-foreground/60 inline-flex size-4" />
            <span class="sr-only">"Not available"</span>
            <div class="text-muted-foreground text-xs font-medium">"No"</div>
        };
        return none.into_any();
    };
    let mark = view! {
        <CheckIcon class="text-success-foreground inline-flex size-4" />
        <span class="sr-only">"Available since version"</span>
        <div class="text-muted-foreground text-xs font-medium tabular-nums">{since}</div>
    };
    mark.into_any()
}

fn feature_row(feature: &'static Feature) -> impl IntoView {
    let cells = move || {
        availabilities_of(feature)
            .map(|availability| {
                view! {
                    <TableCell class="space-y-1 text-center">
                        {availability_mark(availability.since)}
                    </TableCell>
                }
            })
            .collect_view()
    };
    let row_class = GRID_ROW.to_string();
    view! {
        <TableRow class=row_class>
            <TableHead attr:scope="row" class="text-foreground text-[13px] font-medium">
                {feature.name}
            </TableHead>
            {cells}
        </TableRow>
    }
}

/// Grouped platform columns with a mark and a version for each feature.
#[component]
pub fn Table11() -> impl IntoView {
    let first = &FEATURES[0];
    let desktop_span = first.desktop.len();
    let mobile_span = first.mobile.len();
    let group_row_class = format!("{GRID_ROW} hover:bg-transparent");
    let platform_row_class = group_row_class.clone();
    let platform_heads = move || {
        availabilities_of(first)
            .map(|availability| {
                view! {
                    <TableHead class="text-foreground h-auto py-3 align-bottom">
                        <span class=VERTICAL_LABEL>{availability.platform}</span>
                    </TableHead>
                }
            })
            .collect_view()
    };
    let rows = move || FEATURES.iter().map(feature_row).collect_view();
    view! {
        <div class="w-full">
            <Table>
                <TableHeader class="[&_tr:first-child]:border-b-0">
                    <TableRow class=group_row_class>
                        <TableCell>{no_content()}</TableCell>
                        <TableHead attr:colspan=desktop_span class="hairline-b border-border text-center">
                            <span class="inline-flex items-center gap-1.5">
                                <MonitorIcon class="size-4" />
                                "Desktop"
                            </span>
                        </TableHead>
                        <TableHead attr:colspan=mobile_span class="hairline-b border-border text-center">
                            <span class="inline-flex items-center gap-1.5">
                                <SmartphoneIcon class="size-4" />
                                "Mobile"
                            </span>
                        </TableHead>
                    </TableRow>
                    <TableRow class=platform_row_class>
                        <TableCell>{no_content()}</TableCell>
                        {platform_heads}
                    </TableRow>
                </TableHeader>
                <TableBody>{rows}</TableBody>
            </Table>
        </div>
    }
}
