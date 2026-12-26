use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{EyeIcon, LogInIcon, PlusIcon};

use crate::components::auth_kit::parts::account_kit::{ENTER, PANEL_FOOT, ROW, RowText};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::{clock_of, use_countdown};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

const START_MS: u64 = 1000;

const SESSION_SECONDS: u32 = 30 * 60;

const EXTENSION_SECONDS: u32 = 10 * 60;

const LONGEST_SECONDS: u32 = 60 * 60;

const NEARLY_OVER: u32 = 2 * 60;

const PERSON: &str = "Priya Sandhill";

const SHELL: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-3xl flex-col overflow-hidden rounded-xl text-[13px]";

const BANNER: &str = "flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-2.5 transition-colors duration-200";

const PROJECTS: [(&str, &str); 3] = [
    ("Spring catalogue", "Edited by Priya yesterday"),
    (
        "Packaging for the tea range",
        "Edited by Priya on 18 December",
    ),
    ("Shop window, January", "Shared with 4 people"),
];

fn banner_tone_of(seconds: u32) -> &'static str {
    if seconds == 0 {
        return "bg-foreground/[0.04]";
    }
    if seconds <= NEARLY_OVER {
        return "bg-destructive/10";
    }
    "bg-warning/15"
}

fn extended(seconds: u32) -> u32 {
    let longer = seconds + EXTENSION_SECONDS;
    longer.min(LONGEST_SECONDS)
}

fn announcement_of(seconds: u32) -> &'static str {
    match seconds {
        0 => "The session has ended",
        NEARLY_OVER => "Two minutes left",
        _ => "",
    }
}

fn morph_of(is_starting: bool) -> MorphState {
    if is_starting {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn start_labels() -> MorphLabels {
    MorphLabels::new("View as Priya", "Opening", "Open")
}

#[component]
fn PageAsPerson() -> impl IntoView {
    let rows = PROJECTS.iter().map(|(title, line)| {
        view! {
            <li class=ROW>
                <RowText title=*title line=*line />
                <Badge variant=BadgeVariant::Secondary>"Read only"</Badge>
            </li>
        }
    });
    view! {
        <div class=cn(&["flex flex-col gap-3 p-4 sm:p-6", ENTER])>
            <div class="flex items-center gap-2.5">
                <Avatar seed=PERSON class="size-7" />
                <h2 class="text-sm font-medium">"Projects of " {PERSON}</h2>
            </div>
            <ul class="bg-card hairline-ring ring-border hairline-divide-y divide-border flex flex-col rounded-xl">
                {rows.collect_view()}
            </ul>
        </div>
    }
}

#[component]
pub fn AuthKit42() -> impl IntoView {
    let seconds = use_countdown();
    let is_starting = RwSignal::new(false);
    let timeouts = use_timeouts();
    let is_viewing = Memo::new(move |_| seconds.get() > 0);
    let is_longest = Signal::derive(move || seconds.get() > LONGEST_SECONDS - EXTENSION_SECONDS);
    let morph = Signal::derive(move || morph_of(is_starting.get()));
    let announcement = Signal::derive(move || announcement_of(seconds.get()).to_string());
    let banner_class = move || cn(&[BANNER, banner_tone_of(seconds.get())]);
    let clock = move || format!("{} left", clock_of(seconds.get()));
    seconds.set(SESSION_SECONDS);
    let start = move |_: ev::MouseEvent| {
        is_starting.set(true);
        let finish = move || {
            is_starting.set(false);
            seconds.set(SESSION_SECONDS);
        };
        timeouts.schedule(finish, START_MS);
    };
    let extend = move |_: ev::MouseEvent| {
        let current = seconds.get_untracked();
        seconds.set(extended(current));
    };
    let stop = move |_: ev::MouseEvent| seconds.set(0);
    let back_line = || {
        view! {
            <p class="text-muted-foreground text-pretty">"You are back in your own account"</p>
        }
    };
    let request = move || {
        view! {
            <div class=cn(&["flex flex-col items-start gap-4 p-4 sm:p-6", ENTER])>
                <div class="flex items-center gap-3">
                    <Avatar seed=PERSON class="size-10" />
                    <div class="flex min-w-0 flex-col gap-0.5">
                        <h2 class="text-sm font-medium">{PERSON}</h2>
                        <p class="text-muted-foreground text-xs">
                            "Member, asked for help with a missing project"
                        </p>
                    </div>
                </div>
                <MorphButton
                    state=morph
                    labels=start_labels()
                    idle_icon=|| view! { <LogInIcon /> }
                    on_click=start
                />
            </div>
        }
    };

    view! {
        <section aria-label="Viewing as another member" class=SHELL>
            <LiveRegion message=announcement />
            <div class=banner_class>
                <Show when=move || is_viewing.get() fallback=back_line>
                    <p class="flex min-w-0 flex-1 basis-56 items-center gap-2">
                        <EyeIcon class="size-4 shrink-0" />
                        <span class="min-w-0 text-pretty">
                            "You see Halden as " <span class="font-medium">{PERSON}</span>
                        </span>
                    </p>
                    <div class="flex items-center gap-1.5">
                        <span role="timer" class="me-1 font-medium tabular-nums">
                            {clock}
                        </span>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            disabled=is_longest
                            on_click=extend
                        >
                            <PlusIcon class="size-3.5" />
                            "10 minutes"
                        </Button>
                        <Button size=ButtonSize::Sm class="rounded-md" on_click=stop>
                            "Stop"
                        </Button>
                    </div>
                </Show>
            </div>
            <Show when=move || is_viewing.get() fallback=request>
                <PageAsPerson />
            </Show>
            <p class=PANEL_FOOT>
                "Viewing lasts 30 minutes, changes nothing and is written to the audit log. Priya gets an email."
            </p>
        </section>
    }
}
