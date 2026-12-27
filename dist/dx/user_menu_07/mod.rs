use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, LogOutIcon, ReceiptIcon};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonVariant};
use crate::components::popover::{
    Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger,
};
use crate::components::progress::{Progress, ProgressLabel};
use crate::components::user_menu_07::parts::face::{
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
fn MeterRow(meter: Meter) -> Element {
    rsx! {
        Progress { value: f64::from(meter.used), max: f64::from(meter.limit),
            div { class: "flex w-full items-center justify-between gap-2",
                ProgressLabel { class: "text-xs", "{meter.label}" }
                span { class: "text-muted-foreground text-xs tabular-nums", "{meter.used} of {meter.limit}" }
            }
        }
    }
}

#[component]
pub fn UserMenu07() -> Element {
    let mut plan = use_signal(|| Plan::Starter);
    let is_starter = plan() == Plan::Starter;
    let upgrade = move |_: MouseEvent| {
        plan.set(Plan::Team);
        toast::success("You are now on the Team plan", ToastOptions::new());
    };
    rsx! {
        FaceStage {
            Popover {
                PopoverTrigger { class: FACE_TRIGGER,
                    Face { name: "Tove Amsel", hint: plan().label() }
                    ChevronsUpDownIcon { class: FACE_CHEVRON }
                }
                PopoverContent { align: Align::Start, class: "flex w-68 flex-col gap-1 p-1.5",
                    div { class: CARD,
                        div { class: "flex items-center justify-between gap-2",
                            PopoverTitle { class: "text-[13px] font-medium", "Usage" }
                            Badge { variant: BadgeVariant::Secondary, "{plan().label()}" }
                        }
                        for meter in plan().meters() {
                            MeterRow { key: "{meter.label}", meter }
                        }
                        PopoverDescription { class: "text-xs", "{advice_of(plan())}" }
                        if is_starter {
                            Button { class: "w-full", onclick: upgrade, "Upgrade to Team" }
                        } else {
                            Button {
                                variant: ButtonVariant::Outline,
                                class: "w-full",
                                onclick: move |_| plan.set(Plan::Starter),
                                "Go back to Starter"
                            }
                        }
                    }
                    button { r#type: "button", class: ROW, onclick: notice("Your invoices would open here"),
                        ReceiptIcon {}
                        "Invoices"
                    }
                    button { r#type: "button", class: ROW, onclick: notice("You would be signed out here"),
                        LogOutIcon {}
                        "Sign out"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
