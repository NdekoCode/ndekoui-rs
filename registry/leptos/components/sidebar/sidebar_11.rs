use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::sidebar::parts::demo::{
    BrandRow, DemoFrame, PageButton, PageView, PersonFace,
};
use crate::components::sidebar::parts::pages::{page_of, pages_of};
use crate::components::ui::button::Button;
use crate::components::ui::progress::{Progress, ProgressLabel};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarFooter, SidebarGroup, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem,
    SidebarProvider,
};

const MAIN: [&str; 5] = ["inbox", "tasks", "orders", "customers", "reports"];

const TRIAL_DAYS: u32 = 14;

const PARCEL_LIMIT: u32 = 500;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Fresh,
    Ending,
    Over,
    Paid,
}

impl Stage {
    fn parse(value: &str) -> Self {
        match value {
            "ending" => Self::Ending,
            "over" => Self::Over,
            "paid" => Self::Paid,
            _ => Self::Fresh,
        }
    }

    fn value(self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::Ending => "ending",
            Self::Over => "over",
            Self::Paid => "paid",
        }
    }

    fn days_left(self) -> u32 {
        match self {
            Self::Fresh => 11,
            Self::Ending => 1,
            Self::Over => 0,
            Self::Paid => 0,
        }
    }

    fn parcels(self) -> u32 {
        match self {
            Self::Fresh => 86,
            Self::Ending => 462,
            Self::Over => 500,
            Self::Paid => 500,
        }
    }

    fn title(self) -> String {
        if self == Self::Over {
            return "Your trial is over".to_string();
        }
        let days = self.days_left();
        if days == 1 {
            return "1 day left".to_string();
        }
        format!("{days} days left")
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Over => "Your data is safe for 30 days",
            _ => "Trial of the Team plan",
        }
    }

    fn color(self) -> &'static str {
        match self {
            Self::Fresh => "var(--primary)",
            Self::Ending => "var(--warning)",
            Self::Over => "var(--destructive)",
            Self::Paid => "var(--success)",
        }
    }
}

fn stage_segments() -> Vec<Segment> {
    vec![
        Segment::new("fresh", "Day 3"),
        Segment::new("ending", "Day 13"),
        Segment::new("over", "Ended"),
        Segment::new("paid", "Paid"),
    ]
}

fn dash_of(days: u32) -> String {
    let share = f64::from(days) / f64::from(TRIAL_DAYS);
    let drawn = share * 100.0;
    format!("{drawn} 100")
}

const CARD: &str = "surface-raised flex flex-col gap-3 rounded-lg p-3 transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none";

const RING: &str = "size-8 shrink-0 -rotate-90";

const RING_ARC: &str = "transition-[stroke-dasharray,stroke] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

const STAGE_BAR: &str = "bg-foreground/[0.03] mx-4 mb-4 flex flex-wrap items-center justify-between gap-2 rounded-lg p-3";

#[component]
fn DayRing(stage: Signal<Stage>) -> impl IntoView {
    let dash = move || dash_of(stage.get().days_left());
    let color = move || format!("stroke:{}", stage.get().color());
    view! {
        <svg viewBox="0 0 32 32" aria-hidden="true" class=RING>
            <circle
                cx="16"
                cy="16"
                r="13"
                fill="none"
                stroke="currentColor"
                stroke-opacity="0.1"
                stroke-width="4"
            />
            <circle
                cx="16"
                cy="16"
                r="13"
                fill="none"
                stroke-width="4"
                pathLength="100"
                stroke-dasharray=dash
                style=color
                class=RING_ARC
            />
        </svg>
    }
}

#[component]
fn TrialCard(stage: Signal<Stage>, on_upgrade: Callback<()>) -> impl IntoView {
    let parcels = Signal::derive(move || f64::from(stage.get().parcels()));
    let usage = move || format!("{} of {PARCEL_LIMIT}", stage.get().parcels());
    let upgrade = move |_: ev::MouseEvent| on_upgrade.run(());
    view! {
        <div class=CARD>
            <div class="flex items-center gap-2.5">
                <DayRing stage=stage />
                <div class="min-w-0">
                    <p class="truncate text-[13px] font-medium">{move || stage.get().title()}</p>
                    <p class="text-muted-foreground truncate text-xs">
                        {move || stage.get().hint()}
                    </p>
                </div>
            </div>
            <Progress value=parcels max=f64::from(PARCEL_LIMIT)>
                <div class="flex w-full items-center justify-between gap-2">
                    <ProgressLabel class="text-xs">"Parcels"</ProgressLabel>
                    <span class="text-muted-foreground text-xs tabular-nums">{usage}</span>
                </div>
            </Progress>
            <Button class="w-full" on_click=upgrade>
                "Upgrade"
            </Button>
        </div>
    }
}

#[component]
pub fn Sidebar11() -> impl IntoView {
    let active = RwSignal::new("orders".to_string());
    let stage = RwSignal::new(Stage::Fresh);
    let shown_stage = Signal::derive(move || stage.get());
    let is_paid = Memo::new(move |_| stage.get() == Stage::Paid);
    let upgrade = Callback::new(move |()| {
        stage.set(Stage::Paid);
        toast::success("Halden is now on the Team plan", ToastOptions::new());
    });
    let page = Signal::derive(move || page_of(&active.get()));
    let buttons = move || {
        let buttons = pages_of(&MAIN)
            .into_iter()
            .map(move |page| view! { <PageButton page=page active=active /> });
        buttons.collect_view()
    };
    let trial = move || view! { <TrialCard stage=shown_stage on_upgrade=upgrade /> };
    view! {
        <DemoFrame>
            <SidebarProvider contained=true breakpoint=SidebarBreakpoint::Compact class="h-full">
                <Sidebar label="Halden navigation">
                    <SidebarHeader>
                        <BrandRow name="Halden" />
                    </SidebarHeader>
                    <SidebarContent>
                        <SidebarGroup>
                            <SidebarMenu>{buttons}</SidebarMenu>
                        </SidebarGroup>
                    </SidebarContent>
                    <SidebarFooter>
                        <Show when=move || is_paid.get() fallback=trial>
                            <SidebarMenu>
                                <SidebarMenuItem>
                                    <SidebarMenuButton size=SidebarMenuButtonSize::Lg>
                                        <PersonFace name="Naomi Adler" hint="Team plan" />
                                    </SidebarMenuButton>
                                </SidebarMenuItem>
                            </SidebarMenu>
                        </Show>
                    </SidebarFooter>
                </Sidebar>
                <SidebarInset>
                    <PageView page=page />
                    <div class=STAGE_BAR>
                        <p class="text-muted-foreground text-xs">
                            "Illustrative trial, choose a moment"
                        </p>
                        <Segments
                            label="Moment of the trial"
                            value=Signal::derive(move || stage.get().value().to_string())
                            segments=stage_segments()
                            on_value_change=move |value: String| stage.set(Stage::parse(&value))
                        />
                    </div>
                </SidebarInset>
            </SidebarProvider>
        </DemoFrame>
    }
}
