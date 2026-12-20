//! The contrasts of a theme, light beside dark, as `contrast-table.tsx`
//! draws them.

use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, CircleAlertIcon};

use super::model::colours::{CONTRAST_PAIRS, ContrastCheck, ContrastPair, ThemeMode, ratio_text};

fn verdict_of(check: ContrastCheck) -> AnyView {
    if check.passes {
        return view! {
            <CheckIcon class="text-success-foreground size-3.5" />
            <span class="sr-only">"Passes"</span>
        }
        .into_any();
    }
    let verdict = format!("Below {}:1", check.required);
    view! {
        <CircleAlertIcon class="text-destructive-ink size-3.5" />
        <span class="sr-only">{verdict}</span>
    }
    .into_any()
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
fn RatioCell(
    checks: Signal<Vec<ContrastCheck>>,
    label: &'static str,
    mode: ThemeMode,
) -> impl IntoView {
    let content = move || {
        let check = checks.with(|checks| check_for(checks, label, mode))?;
        let ratio = ratio_text(check.ratio);
        Some(view! {
            <span class="flex items-center justify-end gap-1.5 tabular-nums">
                {ratio} {verdict_of(check)}
            </span>
        })
    };
    view! { <td class="py-1 ps-3">{content}</td> }
}

fn summary_of(checks: &[ContrastCheck]) -> String {
    let passed = checks.iter().filter(|check| check.passes).count();
    let total = checks.len();
    format!(
        "AA asks 4.5:1 for text and 3:1 for the focus ring. Body, muted and status text on the page and cards are measured too: {passed} of {total} pairs pass."
    )
}

#[component]
pub fn ContrastTable(#[prop(into)] checks: Signal<Vec<ContrastCheck>>) -> impl IntoView {
    let row_of = move |pair: &'static ContrastPair| {
        let label = pair.label;
        view! {
            <tr>
                <th scope="row" class="py-1 text-start font-normal">
                    {label}
                </th>
                <RatioCell checks label mode=ThemeMode::Light />
                <RatioCell checks label mode=ThemeMode::Dark />
            </tr>
        }
    };
    let core_pairs = CONTRAST_PAIRS.iter().filter(|pair| pair.is_core);
    let rows = core_pairs.map(row_of).collect_view();
    let summary = move || checks.with(|checks| summary_of(checks));
    view! {
        <div class="bg-foreground/[0.04] flex flex-col gap-2 rounded-lg px-3 py-2.5">
            <table class="w-full text-[13px]">
                <caption class="sr-only">"Contrast of the colours this theme sets"</caption>
                <thead>
                    <tr class="text-muted-foreground text-xs">
                        <th scope="col" class="py-1 text-start font-normal">
                            "Pair"
                        </th>
                        <th scope="col" class="py-1 ps-3 text-end font-normal">
                            "Light"
                        </th>
                        <th scope="col" class="py-1 ps-3 text-end font-normal">
                            "Dark"
                        </th>
                    </tr>
                </thead>
                <tbody>{rows}</tbody>
            </table>
            <p class="text-muted-foreground text-xs text-pretty">{summary}</p>
        </div>
    }
}
