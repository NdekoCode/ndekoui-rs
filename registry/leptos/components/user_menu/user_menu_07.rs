use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, LogOutIcon, ReceiptIcon};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::popover::{
    Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger,
};
use crate::components::ui::progress::{Progress, ProgressLabel};
use crate::components::user_menu::parts::face::{
    FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage, notice,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Plan {
    Starter,
    Team,
}

impl Plan {
    fn label(self) -> &'static str {
        match self {
            Self::Starter => "Starter plan",
            Self::Team => "Team plan",
        }
    }

    fn meters(self) -> [Meter; 2] {
        match self {
            Self::Starter => [
                Meter {
                    label: "Parcels",
                    used: 92,
                    limit: 100,
                },
                Meter {
                    label: "Seats",
                    used: 2,
                    limit: 3,
                },
            ],
            Self::Team => [
                Meter {
                    label: "Parcels",
                    used: 92,
                    limit: 1000,
                },
                Meter {
                    label: "Seats",
                    used: 2,
                    limit: 20,
                },
            ],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Meter {
    label: &'static str,
    used: u32,
    limit: u32,
}

const CARD: &str = "bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3";

const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-8 w-full items-center gap-2.5 rounded-md px-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:text-muted-foreground [&_svg]:size-4";

fn advice_of(plan: Plan) -> &'static str {
    match plan {
        Plan::Starter => "8 parcels left this month. Illustrative numbers.",
        Plan::Team => "Plenty of room this month. Illustrative numbers.",
    }
}

#[component]
fn MeterRow(meter: Meter) -> impl IntoView {
    let usage = format!("{} of {}", meter.used, meter.limit);
    view! {
        <Progress value=f64::from(meter.used) max=f64::from(meter.limit)>
            <div class="flex w-full items-center justify-between gap-2">
                <ProgressLabel class="text-xs">{meter.label}</ProgressLabel>
                <span class="text-muted-foreground text-xs tabular-nums">{usage}</span>
            </div>
        </Progress>
    }
}

#[component]
pub fn UserMenu07() -> impl IntoView {
    let plan = RwSignal::new(Plan::Starter);
    let is_starter = Memo::new(move |_| plan.get() == Plan::Starter);
    let hint = Signal::derive(move || plan.get().label().to_string());
    let upgrade = move |_: ev::MouseEvent| {
        plan.set(Plan::Team);
        toast::success("You are now on the Team plan", ToastOptions::new());
    };
    let downgrade = move |_: ev::MouseEvent| plan.set(Plan::Starter);
    let meters = move || {
        let meters = plan.get().meters().into_iter();
        let rows = meters.map(|meter| view! { <MeterRow meter=meter /> });
        rows.collect_view()
    };
    let way_back = move || {
        view! {
            <Button variant=ButtonVariant::Outline class="w-full" on_click=downgrade>
                "Go back to Starter"
            </Button>
        }
    };
    view! {
        <FaceStage>
            <Popover>
                <PopoverTrigger class=FACE_TRIGGER>
                    <Face name="Tove Amsel" hint=hint />
                    <ChevronsUpDownIcon class=FACE_CHEVRON />
                </PopoverTrigger>
                <PopoverContent align=Align::Start class="flex w-68 flex-col gap-1 p-1.5">
                    <div class=CARD>
                        <div class="flex items-center justify-between gap-2">
                            <PopoverTitle class="text-[13px] font-medium">"Usage"</PopoverTitle>
                            <Badge variant=BadgeVariant::Secondary>{move || hint.get()}</Badge>
                        </div>
                        {meters}
                        <PopoverDescription class="text-xs">
                            {move || advice_of(plan.get())}
                        </PopoverDescription>
                        <Show when=move || is_starter.get() fallback=way_back>
                            <Button class="w-full" on_click=upgrade>
                                "Upgrade to Team"
                            </Button>
                        </Show>
                    </div>
                    <button
                        type="button"
                        class=ROW
                        on:click=notice("Your invoices would open here")
                    >
                        <ReceiptIcon />
                        "Invoices"
                    </button>
                    <button type="button" class=ROW on:click=notice("You would be signed out here")>
                        <LogOutIcon />
                        "Sign out"
                    </button>
                </PopoverContent>
            </Popover>
        </FaceStage>
    }
}
