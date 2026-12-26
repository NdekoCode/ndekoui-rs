use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronsUpDownIcon;
use ndekoui_leptos::position::Align;

use crate::components::ui::auth_card::{clock_of, use_countdown};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;
use crate::components::user_menu::parts::face::{FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Presence {
    Online,
    Away,
    Hidden,
}

impl Presence {
    fn parse(value: &str) -> Self {
        match value {
            "away" => Self::Away,
            "hidden" => Self::Hidden,
            _ => Self::Online,
        }
    }

    fn value(self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::Away => "away",
            Self::Hidden => "hidden",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Away => "Away",
            Self::Hidden => "Shown as offline",
        }
    }

    fn dot(self) -> &'static str {
        match self {
            Self::Online => "bg-success",
            Self::Away => "bg-warning",
            Self::Hidden => "bg-muted-foreground/60",
        }
    }
}

fn presence_segments() -> Vec<Segment> {
    vec![
        Segment::new("online", "Online"),
        Segment::new("away", "Away"),
        Segment::new("hidden", "Hidden"),
    ]
}

fn length_segments() -> Vec<Segment> {
    vec![
        Segment::new("25", "25 min"),
        Segment::new("50", "50 min"),
        Segment::new("90", "90 min"),
    ]
}

fn seconds_of(length: &str) -> u32 {
    let minutes: u32 = length.parse().unwrap_or(25);
    minutes * 60
}

fn hint_of(presence: Presence, seconds_left: u32) -> String {
    if seconds_left > 0 {
        let clock = clock_of(seconds_left);
        return format!("Focusing, {clock} left");
    }
    presence.label().to_string()
}

fn dot_of(presence: Presence, is_focusing: bool) -> &'static str {
    if is_focusing {
        return "bg-info";
    }
    presence.dot()
}

const FACE_DOT: &str = "ring-card absolute -right-0.5 -bottom-0.5 size-2.5 rounded-full ring-2 transition-colors duration-150";

const SECTION: &str = "flex flex-col gap-2";

const HEADING: &str = "text-muted-foreground text-xs font-medium";

#[component]
pub fn UserMenu12() -> impl IntoView {
    let presence = RwSignal::new(Presence::Online);
    let length = RwSignal::new("25".to_string());
    let is_muted = RwSignal::new(true);
    let seconds_left = use_countdown();
    let is_focusing = Memo::new(move |_| seconds_left.get() > 0);
    let hint = Signal::derive(move || hint_of(presence.get(), seconds_left.get()));
    let face_dot = move || cn(&[FACE_DOT, dot_of(presence.get(), is_focusing.get())]);
    let start = move |_: ev::MouseEvent| {
        let seconds = length.with_untracked(|length| seconds_of(length));
        seconds_left.set(seconds);
    };
    let end = move |_: ev::MouseEvent| seconds_left.set(0);
    let setup = move || {
        view! {
            <Segments
                label="Length of the focus"
                value=length
                segments=length_segments()
                class="w-full"
                item_class="flex-1"
                on_value_change=move |value: String| length.set(value)
            />
            <Button class="w-full" on_click=start>
                "Start focus"
            </Button>
        }
    };
    view! {
        <FaceStage>
            <Popover>
                <PopoverTrigger class=FACE_TRIGGER>
                    <Face name="Tove Amsel" hint=hint>
                        <span class=face_dot></span>
                    </Face>
                    <ChevronsUpDownIcon class=FACE_CHEVRON />
                </PopoverTrigger>
                <PopoverContent align=Align::Start class="flex w-72 flex-col gap-4 p-3">
                    <div class=SECTION>
                        <p class=HEADING>"Presence"</p>
                        <Segments
                            label="Presence"
                            value=Signal::derive(move || presence.get().value().to_string())
                            segments=presence_segments()
                            class="w-full"
                            item_class="flex-1"
                            on_value_change=move |value: String| {
                                presence.set(Presence::parse(&value));
                            }
                        />
                    </div>
                    <div class=SECTION>
                        <p class=HEADING>"Focus"</p>
                        <Show when=move || is_focusing.get() fallback=setup>
                            <div class="bg-info/10 flex items-center justify-between gap-3 rounded-lg p-3">
                                <span class="text-info-foreground text-lg font-semibold tabular-nums">
                                    {move || clock_of(seconds_left.get())}
                                </span>
                                <Button variant=ButtonVariant::Outline on_click=end>
                                    "End focus"
                                </Button>
                            </div>
                        </Show>
                    </div>
                    <label class="flex items-center justify-between gap-3 text-[13px]">
                        "Hold notifications while I focus"
                        <Switch
                            checked=is_muted
                            on_checked_change=move |next: bool| is_muted.set(next)
                        />
                    </label>
                </PopoverContent>
            </Popover>
        </FaceStage>
    }
}
