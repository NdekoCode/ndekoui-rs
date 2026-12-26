use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, TimerIcon, XIcon};

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuSub, DropdownMenuSubContent,
    DropdownMenuSubTrigger, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::user_menu::parts::face::{FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage};

struct Status {
    id: &'static str,
    label: &'static str,
    dot: &'static str,
}

static STATUSES: [Status; 4] = [
    Status {
        id: "available",
        label: "Available",
        dot: "bg-success",
    },
    Status {
        id: "meeting",
        label: "In a meeting",
        dot: "bg-warning",
    },
    Status {
        id: "focus",
        label: "Focusing",
        dot: "bg-info",
    },
    Status {
        id: "away",
        label: "Away",
        dot: "bg-muted-foreground/60",
    },
];

struct Expiry {
    id: &'static str,
    label: &'static str,
    until: &'static str,
}

static EXPIRIES: [Expiry; 4] = [
    Expiry {
        id: "half-hour",
        label: "In 30 minutes",
        until: "for 30 minutes",
    },
    Expiry {
        id: "hour",
        label: "In 1 hour",
        until: "for 1 hour",
    },
    Expiry {
        id: "today",
        label: "At the end of the day",
        until: "until tonight",
    },
    Expiry {
        id: "never",
        label: "Never",
        until: "",
    },
];

const DOT: &str = "size-2 shrink-0 rounded-full";

const FACE_DOT: &str = "ring-card absolute -right-0.5 -bottom-0.5 size-2.5 rounded-full ring-2 transition-colors duration-150";

fn status_of(id: &str) -> &'static Status {
    let found = STATUSES.iter().find(|status| status.id == id);
    found.unwrap_or(&STATUSES[0])
}

fn expiry_of(id: &str) -> &'static Expiry {
    let found = EXPIRIES.iter().find(|expiry| expiry.id == id);
    found.unwrap_or(&EXPIRIES[3])
}

fn hint_of(status_id: &str, expiry_id: &str) -> String {
    let status = status_of(status_id);
    let expiry = expiry_of(expiry_id);
    let has_end = !expiry.until.is_empty();
    let is_default = status.id == STATUSES[0].id;
    let shows_end = has_end && !is_default;
    if !shows_end {
        return status.label.to_string();
    }
    format!("{} {}", status.label, expiry.until)
}

#[component]
pub fn UserMenu02() -> impl IntoView {
    let status = RwSignal::new("meeting".to_string());
    let expiry = RwSignal::new("hour".to_string());
    let hint = Signal::derive(move || hint_of(&status.get(), &expiry.get()));
    let is_default = Signal::derive(move || status.get() == STATUSES[0].id);
    let face_dot = move || cn(&[FACE_DOT, status_of(&status.get()).dot]);
    let clear = move |_: ev::MouseEvent| status.set(STATUSES[0].id.to_string());
    let status_rows = || {
        let rows = STATUSES.iter().map(|option| {
            view! {
                <DropdownMenuRadioItem value=option.id>
                    <span class=cn(&[DOT, option.dot])></span>
                    {option.label}
                </DropdownMenuRadioItem>
            }
        });
        rows.collect_view()
    };
    let expiry_rows = || {
        let rows = EXPIRIES.iter().map(|option| {
            view! {
                <DropdownMenuRadioItem value=option.id>{option.label}</DropdownMenuRadioItem>
            }
        });
        rows.collect_view()
    };
    view! {
        <FaceStage>
            <DropdownMenu>
                <DropdownMenuTrigger class=FACE_TRIGGER>
                    <Face name="Ilan Brook" hint=hint>
                        <span class=face_dot></span>
                    </Face>
                    <ChevronsUpDownIcon class=FACE_CHEVRON />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-61">
                    <DropdownMenuLabel>"Status"</DropdownMenuLabel>
                    <DropdownMenuRadioGroup
                        value=status
                        on_value_change=move |next: String| status.set(next)
                    >
                        {status_rows()}
                    </DropdownMenuRadioGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger disabled=is_default>
                            <TimerIcon />
                            "Clear it"
                        </DropdownMenuSubTrigger>
                        <DropdownMenuSubContent class="w-48">
                            <DropdownMenuRadioGroup
                                value=expiry
                                on_value_change=move |next: String| expiry.set(next)
                            >
                                {expiry_rows()}
                            </DropdownMenuRadioGroup>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                    <DropdownMenuItem disabled=is_default on_click=clear>
                        <XIcon />
                        "Clear now"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
            <LiveRegion message=hint />
        </FaceStage>
    }
}
