//! The contrasts of a theme, light beside dark, as `contrast-table.tsx`
//! draws them.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, CircleAlertIcon};

use super::model::colours::{CONTRAST_PAIRS, ContrastCheck, ThemeMode, ratio_text};

fn verdict_of(check: ContrastCheck) -> Element {
    if check.passes {
        return rsx! {
            CheckIcon { class: "text-success-foreground size-3.5" }
            span { class: "sr-only", "Passes" }
        };
    }
    rsx! {
        CircleAlertIcon { class: "text-destructive-ink size-3.5" }
        span { class: "sr-only", "Below {check.required}:1" }
    }
}

fn check_for(
    checks: &[ContrastCheck],
    label: &'static str,
    mode: ThemeMode,
) -> Option<ContrastCheck> {
    let mut mode_checks = checks.iter().filter(|check| check.mode == mode);
    mode_checks.find(|check| check.label == label).copied()
}

#[component]
fn RatioCell(check: Option<ContrastCheck>) -> Element {
    let Some(check) = check else {
        return rsx! {
            td { class: "py-1 ps-3" }
        };
    };
    let ratio = ratio_text(check.ratio);
    rsx! {
        td { class: "py-1 ps-3",
            span { class: "flex items-center justify-end gap-1.5 tabular-nums",
                "{ratio}"
                {verdict_of(check)}
            }
        }
    }
}

fn summary_of(checks: &[ContrastCheck]) -> String {
    let passed = checks.iter().filter(|check| check.passes).count();
    let total = checks.len();
    format!(
        "AA asks 4.5:1 for text and 3:1 for the focus ring. Body, muted and status text on the page and cards are measured too: {passed} of {total} pairs pass."
    )
}

#[component]
pub fn ContrastTable(checks: Vec<ContrastCheck>) -> Element {
    let summary = summary_of(&checks);
    let core_pairs = CONTRAST_PAIRS.iter().filter(|pair| pair.is_core);
    rsx! {
        div { class: "bg-foreground/[0.04] flex flex-col gap-2 rounded-lg px-3 py-2.5",
            table { class: "w-full text-[13px]",
                caption { class: "sr-only", "Contrast of the colours this theme sets" }
                thead {
                    tr { class: "text-muted-foreground text-xs",
                        th { scope: "col", class: "py-1 text-start font-normal", "Pair" }
                        th { scope: "col", class: "py-1 ps-3 text-end font-normal", "Light" }
                        th { scope: "col", class: "py-1 ps-3 text-end font-normal", "Dark" }
                    }
                }
                tbody {
                    for pair in core_pairs {
                        tr { key: "{pair.label}",
                            th { scope: "row", class: "py-1 text-start font-normal",
                                "{pair.label}"
                            }
                            RatioCell { check: check_for(&checks, pair.label, ThemeMode::Light) }
                            RatioCell { check: check_for(&checks, pair.label, ThemeMode::Dark) }
                        }
                    }
                }
            }
            p { class: "text-muted-foreground text-xs text-pretty", "{summary}" }
        }
    }
}
