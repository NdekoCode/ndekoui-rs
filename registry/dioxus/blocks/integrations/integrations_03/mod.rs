pub mod constellation;
pub mod data;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronRightIcon;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::button::{Button, ButtonVariant};

use self::constellation::Constellation;
use self::data::{AREAS, SECTION};

const CARD_SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

fn all_brands() -> Vec<BrandSlug> {
    AREAS
        .iter()
        .flat_map(|area| area.brands.iter().copied())
        .collect::<Vec<BrandSlug>>()
}

fn tool_count_of(count: i32) -> String {
    if count == 1 {
        return "1 tool".to_string();
    }
    format!("{count} tools")
}

fn area_count_of(count: i32) -> String {
    if count == 1 {
        return "1 area".to_string();
    }
    format!("{count} areas")
}

fn lead() -> String {
    format!(
        "{} in {}. {}",
        tool_count_of(all_brands().len() as i32),
        area_count_of(AREAS.len() as i32),
        SECTION.description
    )
}

/// One card per area of tools with a short line, a tool count, a link and a
/// cluster of round marks that float gently.
#[component]
pub fn Integrations03() -> Element {
    rsx! {
        section { class: "px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div { class: "mx-auto flex max-w-6xl flex-col gap-10",
                div { class: "flex max-w-2xl flex-col gap-3",
                    h2 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                        "{SECTION.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{lead()}" }
                }
                ul { class: "grid gap-4 lg:grid-cols-2",
                    for area in AREAS.iter() {
                        li {
                            key: "{area.id}",
                            class: cn(&[CARD_SURFACE, "flex flex-col gap-1.5 p-1.5 sm:flex-row"]),
                            div { class: "flex flex-1 flex-col items-start p-3.5 sm:p-4",
                                div { class: "flex w-full items-baseline justify-between gap-3",
                                    h3 { class: "text-base font-semibold text-balance",
                                        "{area.title}"
                                    }
                                    span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                                        {tool_count_of(area.brands.len() as i32)}
                                    }
                                }
                                p { class: "text-muted-foreground mt-2 text-sm leading-relaxed text-pretty",
                                    "{area.description}"
                                }
                                div { class: "mt-auto pt-4",
                                    Button {
                                        variant: ButtonVariant::Link,
                                        class: "h-auto px-0",
                                        href: "#",
                                        "{area.link_label}"
                                        ChevronRightIcon { class: "size-3.5" }
                                    }
                                }
                            }
                            div { class: "bg-foreground/[0.025] flex shrink-0 items-center justify-center rounded-[calc(var(--radius-xl)-0.375rem)] sm:w-60",
                                Constellation {
                                    label: format!("{} tools", area.title),
                                    brands: area.brands,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
