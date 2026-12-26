use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BriefcaseIcon, CalendarIcon, GaugeIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::wash::{Wash, WashShape};

use super::data::{FIGURES, JOBS, PRODUCT_NAME, SHIFTS, VIEWS, WEEK};

const ASIDE: &str = "bg-foreground/[0.03] relative isolate hidden min-h-[44rem] overflow-hidden rounded-2xl lg:flex lg:flex-col lg:justify-between";

const STAGE: &str =
    "pointer-events-none absolute top-40 left-14 w-[50rem] select-none [perspective:1800px]";

const WINDOW: &str = "bg-card hairline-ring ring-border flex h-[33rem] origin-top-left overflow-hidden rounded-xl shadow-xl shadow-black/8 [transform:rotateX(14deg)_rotateY(-16deg)_rotateZ(5deg)]";

const PANEL: &str = "flex flex-col gap-4 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-2 starting:opacity-0 motion-reduce:starting:translate-y-0";

const TILE: &str = "bg-foreground/[0.035] rounded-lg p-3.5";

fn nav_class_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.06] text-foreground flex items-center gap-2.5 rounded-md px-2.5 py-2 text-[13px] font-medium transition-colors duration-150";
    }
    "text-muted-foreground flex items-center gap-2.5 rounded-md px-2.5 py-2 text-[13px] transition-colors duration-150"
}

fn badge_of(status: &str) -> BadgeVariant {
    match status {
        "On site" => BadgeVariant::Info,
        "Done" => BadgeVariant::Success,
        _ => BadgeVariant::Secondary,
    }
}

fn nav_icon_of(view: &str) -> Element {
    match view {
        "Overview" => rsx! {
            GaugeIcon { class: "size-4" }
        },
        "Schedule" => rsx! {
            CalendarIcon { class: "size-4" }
        },
        _ => rsx! {
            BriefcaseIcon { class: "size-4" }
        },
    }
}

fn segments_of() -> Vec<Segment> {
    let segments = VIEWS.iter().map(|view| Segment::new(*view, *view));
    segments.collect()
}

#[component]
fn OverviewPanel() -> Element {
    rsx! {
        div { class: PANEL,
            div { class: "grid grid-cols-3 gap-3",
                for figure in FIGURES {
                    div { key: "{figure.label}", class: TILE,
                        p { class: "text-muted-foreground text-xs", "{figure.label}" }
                        p { class: "mt-1 text-xl font-semibold tabular-nums", "{figure.value}" }
                    }
                }
            }
            div { class: TILE,
                p { class: "text-[13px] font-medium", "Crew hours booked" }
                div { class: "mt-4 flex h-44 items-end gap-3",
                    for load in WEEK {
                        div { key: "{load.day}", class: "flex h-full flex-1 flex-col justify-end gap-2",
                            span {
                                class: "bg-primary/70 rounded-sm",
                                style: "height:{load.share}%",
                            }
                            span { class: "text-muted-foreground text-center text-xs", "{load.day}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SchedulePanel() -> Element {
    rsx! {
        div { class: PANEL,
            for shift in SHIFTS {
                div { key: "{shift.crew}", class: "flex items-center gap-4",
                    span { class: "text-muted-foreground w-24 shrink-0 text-xs", "{shift.crew}" }
                    div { class: "bg-foreground/[0.035] relative h-12 flex-1 rounded-lg",
                        span {
                            class: "bg-primary/15 text-primary-ink absolute inset-y-1.5 flex items-center truncate rounded-md px-2.5 text-xs font-medium",
                            style: "left:{shift.start}%;width:{shift.length}%",
                            "{shift.job}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn JobsPanel() -> Element {
    rsx! {
        div { class: PANEL,
            for job in JOBS {
                div { key: "{job.title}", class: "bg-foreground/[0.035] flex items-center gap-3 rounded-lg p-3",
                    Avatar { seed: job.owner }
                    div { class: "min-w-0 flex-1",
                        p { class: "truncate text-[13px] font-medium", "{job.title}" }
                        p { class: "text-muted-foreground text-xs", "{job.owner}" }
                    }
                    Badge { variant: badge_of(job.status), "{job.status}" }
                }
            }
        }
    }
}

#[component]
pub fn ProductPreview() -> Element {
    let mut view = use_signal(|| VIEWS[0].to_string());
    let current = view();
    let panel = match current.as_str() {
        "Overview" => rsx! {
            OverviewPanel {}
        },
        "Schedule" => rsx! {
            SchedulePanel {}
        },
        _ => rsx! {
            JobsPanel {}
        },
    };
    rsx! {
        aside { class: ASIDE, aria_label: "A look at {PRODUCT_NAME}",
            Wash { shape: WashShape::Cover }
            div { class: "max-w-md p-10",
                p { class: "text-xl font-semibold text-balance",
                    "Every crew, job and quote of the week on one board"
                }
            }
            div { "aria-hidden": "true", class: STAGE,
                div { class: WINDOW,
                    div { class: "bg-sidebar flex w-44 shrink-0 flex-col gap-1 p-3",
                        p { class: "px-2.5 pt-1 pb-3 text-[13px] font-semibold", "{PRODUCT_NAME}" }
                        for item in VIEWS {
                            span { key: "{item}", class: nav_class_of(item == current),
                                {nav_icon_of(item)}
                                "{item}"
                            }
                        }
                    }
                    div { class: "flex min-w-0 flex-1 flex-col gap-5 p-6",
                        p { class: "text-sm font-semibold", "{current}" }
                        {panel}
                    }
                }
            }
            div { class: "from-background/90 relative flex items-center justify-between gap-4 bg-linear-to-t to-transparent p-6",
                Segments {
                    value: current.clone(),
                    segments: segments_of(),
                    on_value_change: move |next: String| view.set(next),
                    label: "Part of the app shown",
                    class: "bg-card",
                }
                p { class: "text-muted-foreground text-xs", "Illustrative figures" }
            }
        }
    }
}
