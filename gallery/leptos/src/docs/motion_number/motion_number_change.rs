//! The signed percent change of ndekoui's Motion Number page, as
//! `app/docs/motion-number/motion-number-change.tsx` draws it: a team count
//! and its change, both rolling as the period changes, the change tinted by
//! its sign.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::{NumberFormatOptions, NumberStyle, SignDisplay};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

/// The periods, in the order the tabs show them.
const PERIODS: [&str; 3] = ["7d", "30d", "90d"];

/// The figures of one period: its tab's label, the active teams and their
/// change.
struct PeriodFigures {
    label: &'static str,
    teams: u32,
    change: f64,
}

/// The figures of each period, in the order of `PERIODS`.
const FIGURES: [PeriodFigures; 3] = [
    PeriodFigures {
        label: "7 days",
        teams: 1284,
        change: 0.042,
    },
    PeriodFigures {
        label: "30 days",
        teams: 1197,
        change: -0.018,
    },
    PeriodFigures {
        label: "90 days",
        teams: 1046,
        change: 0.125,
    },
];

/// A percent with one decimal and its sign, as `{ style: 'percent',
/// signDisplay: 'exceptZero', minimumFractionDigits: 1,
/// maximumFractionDigits: 1 }`.
const CHANGE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Percent,
    sign_display: SignDisplay::ExceptZero,
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const CHANGE_BADGE: &str = "rounded-sm px-1.5 text-xs font-medium transition-colors duration-200";

const FALLING_TONE: &str = "bg-destructive/10 text-destructive-ink";

const RISING_TONE: &str = "bg-success/10 text-success-foreground";

fn is_period(value: &str) -> bool {
    PERIODS.contains(&value)
}

fn figures_of(period: &str) -> &'static PeriodFigures {
    let position = PERIODS.iter().position(|known| *known == period);
    let index = position.unwrap_or(0);
    &FIGURES[index]
}

fn change_tone_of(change: f64) -> &'static str {
    if change < 0.0 {
        return FALLING_TONE;
    }
    RISING_TONE
}

fn period_tab(period: &'static str) -> impl IntoView {
    let figures = figures_of(period);
    view! { <TabsTab value=period>{figures.label}</TabsTab> }
}

#[component]
pub fn MotionNumberChange() -> impl IntoView {
    let period = RwSignal::new(PERIODS[0].to_string());
    let chosen = Signal::derive(move || Some(period.get()));
    let teams = Signal::derive(move || {
        let current = period.get();
        let figures = figures_of(&current);
        f64::from(figures.teams)
    });
    let change = Signal::derive(move || {
        let current = period.get();
        let figures = figures_of(&current);
        figures.change
    });
    let badge_classes = move || {
        let tone = change_tone_of(change.get());
        cn(&[CHANGE_BADGE, tone])
    };
    let select_period = Callback::new(move |next_period: String| {
        let is_known = is_period(&next_period);
        if is_known {
            period.set(next_period);
        }
    });

    view! {
        <div class="bg-card hairline-ring ring-border flex w-full max-w-xs flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <Tabs value=chosen on_value_change=select_period>
                <TabsList variant=TabsListVariant::Segmented attr:aria-label="Period">
                    {PERIODS.map(period_tab)}
                </TabsList>
            </Tabs>
            <div class="flex flex-col gap-1">
                <span class="text-muted-foreground text-xs">"Active teams"</span>
                <div class="flex items-center gap-2">
                    <MotionNumber value=teams class="text-foreground text-3xl font-semibold" />
                    <span class=badge_classes>
                        <MotionNumber value=change format=CHANGE_FORMAT />
                    </span>
                </div>
                <span class="text-muted-foreground text-xs">"Illustrative figures"</span>
            </div>
        </div>
    }
}
