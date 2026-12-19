use leptos::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::CallStatus;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{CHECK_COUNT, CHECKS, CheckInfo};
use super::session::{Check, Checks, check_at, passed_count_of};

fn fill_of(passed: usize) -> String {
    let share = passed as f64 / CHECK_COUNT as f64;
    format!("transform:scaleX({share})")
}

#[component]
fn CheckRow(name: &'static str, check: Signal<Check>) -> impl IntoView {
    let status = Signal::derive(move || check.with(|check| check.status));
    let is_running = Signal::derive(move || status.get() == CallStatus::Running);
    let attempt = Signal::derive(move || check.with(|check| check.attempt));
    let is_rerun = move || attempt.get() > 1;
    let span = Signal::derive(move || check.with(|check| check.span));
    let run_label = move || format!("Run {}", attempt.get());

    view! {
        <li class="flex h-9 items-center gap-2.5 text-[13px]">
            <CallStatusMark status=status />
            <span class="min-w-0 flex-1 truncate">{name}</span>
            <Show when=is_rerun>
                <Badge
                    variant=BadgeVariant::Secondary
                    class="transition-opacity duration-300 starting:opacity-0"
                >
                    {run_label}
                </Badge>
            </Show>
            <LiveDuration
                item=span
                is_running=is_running
                class="text-muted-foreground w-10 shrink-0 text-end text-xs"
            />
        </li>
    }
}

fn check_row(checks: Signal<Option<Checks>>, info: &'static CheckInfo) -> impl IntoView {
    let id = info.id;
    let check = Signal::derive(move || checks.with(|checks| check_at(checks, id)));
    view! { <CheckRow name=info.name check=check /> }
}

/// The pull request's checks: how many passed, a bar that fills with them,
/// and a row per check with its status, its run and how long it took.
#[component]
pub fn ChecksBox(#[prop(into)] checks: Signal<Option<Checks>>) -> impl IntoView {
    let passed = Memo::new(move |_| checks.with(passed_count_of));
    let passed_value = Signal::derive(move || passed.get() as f64);
    let fill_style = move || fill_of(passed.get());
    let has_checks = move || checks.with(Option::is_some);
    let rows = move || {
        CHECKS
            .iter()
            .map(|info| check_row(checks, info))
            .collect_view()
    };
    let passed_text = format!(" of {CHECK_COUNT} passed");

    view! {
        <section aria-label="Checks" class="flex flex-col gap-3">
            <div class="flex items-end justify-between gap-3">
                <h3 class="text-sm font-medium">"Checks"</h3>
                <p class="text-muted-foreground text-xs">
                    <MotionNumber
                        value=passed_value
                        class="text-foreground text-xl leading-none font-semibold"
                    />
                    {passed_text}
                </p>
            </div>
            <div
                role="progressbar"
                aria-label="Checks passed"
                aria-valuemin="0"
                aria-valuemax=CHECK_COUNT.to_string()
                aria-valuenow=move || passed.get().to_string()
                class="bg-foreground/[0.06] h-1.5 overflow-hidden rounded-full"
            >
                <div
                    style=fill_style
                    class="bg-success h-full origin-left rounded-full transition-transform duration-500 ease-(--ease-out-strong)"
                />
            </div>
            <Show
                when=has_checks
                fallback=|| {
                    view! {
                        <p class="text-muted-foreground text-[13px]">
                            "Checks start when the pull request opens"
                        </p>
                    }
                }
            >
                <ul class="flex flex-col">{rows}</ul>
            </Show>
        </section>
    }
}
