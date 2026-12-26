use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{GlobeIcon, RefreshCwIcon};

use crate::components::auth_kit::parts::account_kit::{ENTER, ICON_TILE};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::SwapLabel;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::switch::Switch;

const CHECK_MS: u64 = 1600;

const DOMAIN: &str = "fernhollow.example";

const SHELL: &str = "bg-foreground/[0.03] hairline-ring ring-border flex w-full min-w-0 max-w-xl flex-col rounded-2xl p-1 text-[13px]";

const CARD: &str =
    "bg-card hairline-ring ring-border flex flex-col rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const RECORD: [(&str, &str); 3] = [
    ("Type", "TXT"),
    ("Name", "_halden"),
    ("Value", "halden-verify=q7m2x9fk4td1"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    Waiting,
    Checking,
    Missing,
    Verified,
}

fn tone_of(check: Check) -> StatusOrbTone {
    match check {
        Check::Waiting => StatusOrbTone::Neutral,
        Check::Checking => StatusOrbTone::Loading,
        Check::Missing => StatusOrbTone::Warning,
        Check::Verified => StatusOrbTone::Success,
    }
}

fn title_of(check: Check) -> &'static str {
    match check {
        Check::Waiting => "Waiting for the record",
        Check::Checking => "Looking for the record",
        Check::Missing => "No record found yet",
        Check::Verified => "Domain verified",
    }
}

fn line_of(check: Check) -> &'static str {
    match check {
        Check::Waiting => "Add it at your DNS provider, then check",
        Check::Checking => "Asking the name servers of your domain",
        Check::Missing => {
            "A new record can take up to an hour to appear. We also check on our own."
        }
        Check::Verified => "Keep the record in place. We check it again every week.",
    }
}

fn badge_of(check: Check) -> (BadgeVariant, &'static str) {
    if check == Check::Verified {
        return (BadgeVariant::Success, "Verified");
    }
    (BadgeVariant::Secondary, "Not verified")
}

fn action_of(check: Check) -> &'static str {
    if check == Check::Missing {
        return "Check again";
    }
    "Check the record"
}

fn result_of(attempts: u32) -> Check {
    if attempts > 1 {
        return Check::Verified;
    }
    Check::Missing
}

fn spin_of(check: Check) -> &'static str {
    if check == Check::Checking {
        return "size-4 animate-spin";
    }
    "size-4"
}

#[component]
fn RecordTable() -> impl IntoView {
    let rows = RECORD.iter().map(|(label, value)| {
        view! {
            <div class="flex min-h-9 items-center gap-3 ps-3 pe-1">
                <dt class="text-muted-foreground w-12 shrink-0 text-xs">{*label}</dt>
                <dd class="flex min-w-0 flex-1 items-center gap-3 font-mono text-xs">
                    <span class="min-w-0 flex-1 truncate" title=*value>
                        {*value}
                    </span>
                    <CopyButton text=*value label=format!("Copy {label}") />
                </dd>
            </div>
        }
    });
    view! {
        <dl class="bg-foreground/[0.03] mx-4 flex flex-col rounded-lg py-1 sm:mx-5">
            {rows.collect_view()}
        </dl>
    }
}

#[component]
pub fn AuthKit37() -> impl IntoView {
    let check = RwSignal::new(Check::Waiting);
    let attempts = RwSignal::new(0_u32);
    let joins = RwSignal::new(true);
    let timeouts = use_timeouts();
    let is_checking = Signal::derive(move || check.get() == Check::Checking);
    let is_verified = Memo::new(move |_| check.get() == Check::Verified);
    let tone = Signal::derive(move || tone_of(check.get()));
    let title = Signal::derive(move || title_of(check.get()).to_string());
    let badge_variant = Signal::derive(move || badge_of(check.get()).0);
    let badge_label = move || badge_of(check.get()).1;
    let spin = Signal::derive(move || spin_of(check.get()).to_string());
    let start = move |_: ev::MouseEvent| {
        attempts.update(|attempts| *attempts += 1);
        check.set(Check::Checking);
        let finish = move || {
            let result = result_of(attempts.get_untracked());
            check.set(result);
        };
        timeouts.schedule(finish, CHECK_MS);
    };
    let remove = move |_: ev::MouseEvent| {
        attempts.set(0);
        check.set(Check::Waiting);
    };
    let change_joins = move |is_on: bool| joins.set(is_on);
    let instructions = move || {
        view! {
            <p class="text-muted-foreground px-4 pb-3 text-pretty sm:px-5">
                "Add this record where you manage your domain. It proves the domain is yours and changes nothing else."
            </p>
            <RecordTable />
            <div class="flex justify-end p-4 sm:px-5">
                <Button disabled=is_checking on_click=start>
                    <RefreshCwIcon class=spin />
                    {move || action_of(check.get())}
                </Button>
            </div>
        }
    };

    view! {
        <section aria-label="Domain verification" class=SHELL>
            <div class=CARD>
                <header class="flex items-center gap-3 px-4 pt-4 pb-3 sm:px-5">
                    <span class=ICON_TILE>
                        <GlobeIcon />
                    </span>
                    <div class="flex min-w-0 flex-1 flex-col">
                        <h2 class="truncate text-sm font-medium">{DOMAIN}</h2>
                        <p class="text-muted-foreground truncate text-xs">
                            "Added today by Ines Valcourt"
                        </p>
                    </div>
                    <Badge variant=badge_variant>{badge_label}</Badge>
                </header>
                <Show when=move || is_verified.get() fallback=instructions>
                    <label class=cn(
                        &[
                            "mx-4 mb-4 flex cursor-pointer items-center justify-between gap-4 rounded-lg bg-foreground/[0.03] p-3 sm:mx-5",
                            ENTER,
                        ],
                    )>
                        <span class="flex min-w-0 flex-col gap-0.5">
                            <span class="font-medium">"Let colleagues join on their own"</span>
                            <span class="text-muted-foreground text-xs text-pretty">
                                "Anyone with an email at " {DOMAIN} " becomes a member"
                            </span>
                        </span>
                        <Switch checked=joins on_checked_change=change_joins />
                    </label>
                </Show>
            </div>
            <div role="status" class="flex items-start gap-3 px-4 py-3">
                <StatusOrb tone=tone />
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span class="font-medium">
                        <SwapLabel text=title />
                    </span>
                    <span class="text-muted-foreground text-xs text-pretty">
                        {move || line_of(check.get())}
                    </span>
                </div>
                <Show when=move || is_verified.get()>
                    <Button variant=ButtonVariant::Ghost on_click=remove>
                        "Remove"
                    </Button>
                </Show>
            </div>
        </section>
    }
}
