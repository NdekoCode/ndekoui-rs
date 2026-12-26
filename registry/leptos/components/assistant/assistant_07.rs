use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CalendarCheckIcon, UndoIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::panel::{ENTER, HINT, PICK, PanelCard, WELL};

const FIRST: usize = 540;

const LAST: usize = 1_020;

const NOW: usize = 585;

const STEP: usize = 30;

const PIXELS_PER_HOUR: usize = 44;

const MOST_SLOTS: usize = 4;

struct Event {
    title: &'static str,
    from: usize,
    to: usize,
}

static EVENTS: [Event; 4] = [
    Event {
        title: "Team review",
        from: 540,
        to: 600,
    },
    Event {
        title: "Call with Halden Prints",
        from: 660,
        to: 705,
    },
    Event {
        title: "Lunch",
        from: 750,
        to: 810,
    },
    Event {
        title: "Workshop visit",
        from: 900,
        to: 990,
    },
];

const LENGTHS: [(&str, &str); 3] = [("30", "30 min"), ("45", "45 min"), ("60", "1 hour")];

const MOMENTS: [(&str, &str); 3] = [
    ("any", "Any time"),
    ("morning", "Morning"),
    ("afternoon", "Afternoon"),
];

fn is_free(from: usize, to: usize) -> bool {
    let mut events = EVENTS.iter();
    events.all(|event| to <= event.from || from >= event.to)
}

fn is_in_moment(from: usize, moment: &str) -> bool {
    match moment {
        "morning" => from < 720,
        "afternoon" => from >= 720,
        _ => true,
    }
}

fn slots_of(length: usize, moment: &str) -> Vec<usize> {
    let mut slots: Vec<usize> = Vec::new();
    let mut from = FIRST;
    while from + length <= LAST {
        let is_ahead = from >= NOW;
        let is_open = is_free(from, from + length);
        let is_fresh = slots.last().is_none_or(|last| from >= last + length + STEP);
        if is_ahead && is_open && is_fresh && is_in_moment(from, moment) {
            slots.push(from);
        }
        from += STEP;
    }
    slots.truncate(MOST_SLOTS);
    slots
}

fn clock_of(minute: usize) -> String {
    let hours = minute / 60;
    let minutes = minute % 60;
    format!("{hours:02}:{minutes:02}")
}

fn range_of(from: usize, length: usize) -> String {
    let start = clock_of(from);
    let end = clock_of(from + length);
    format!("{start} to {end}")
}

fn reason_of(from: usize, length: usize) -> &'static str {
    let to = from + length;
    let has_rest_before = is_free(from.saturating_sub(STEP), to);
    let has_rest_after = is_free(from, to + STEP);
    match (has_rest_before, has_rest_after) {
        (true, true) => "Half an hour free on both sides",
        (true, false) => "Free before, a meeting soon after",
        (false, true) => "Right after a meeting, free later",
        (false, false) => "Fits between two meetings",
    }
}

fn length_of(value: &str) -> usize {
    value.parse().unwrap_or(STEP)
}

fn segments_of(options: [(&'static str, &'static str); 3]) -> Vec<Segment> {
    let segments = options.into_iter();
    segments
        .map(|(value, label)| Segment::new(value, label))
        .collect()
}

fn pixels_of(minutes: usize) -> usize {
    minutes * PIXELS_PER_HOUR / 60
}

fn place_of(from: usize, to: usize) -> String {
    let top = pixels_of(from - FIRST);
    let height = pixels_of(to - from) - 2;
    format!("top:{top}px;height:{height}px")
}

fn hour_place_of(hour: usize) -> String {
    let top = pixels_of(hour * 60 - FIRST);
    format!("top:{top}px")
}

fn event_class_of(event: &Event) -> &'static str {
    if event.to <= NOW {
        return "bg-foreground/5 text-muted-foreground absolute inset-x-0 overflow-hidden rounded-md px-2 py-0.5 text-xs";
    }
    "bg-foreground/10 absolute inset-x-0 overflow-hidden rounded-md px-2 py-0.5 text-xs"
}

fn slot_class_of(is_picked: bool) -> String {
    let base = "flex w-full cursor-pointer flex-col gap-0.5 px-3 py-2.5";
    if is_picked {
        return cn(&[PICK, base, "bg-primary/10"]);
    }
    cn(&[
        PICK,
        base,
        "bg-foreground/[0.03] hover:bg-foreground/[0.06]",
    ])
}

fn preview_class_of(is_booked: bool) -> String {
    let base = "absolute inset-x-0 overflow-hidden rounded-md px-2 py-0.5 text-xs font-medium transition-[top,height,background-color,color] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";
    if is_booked {
        return cn(&[ENTER, base, "bg-primary text-primary-foreground"]);
    }
    cn(&[ENTER, base, "bg-primary/15 text-foreground"])
}

fn hour_view(hour: usize) -> impl IntoView {
    view! {
        <div
            aria-hidden="true"
            class="bg-foreground/[0.07] absolute inset-x-0 h-px"
            style=hour_place_of(hour)
        >
            <span class="text-muted-foreground absolute -left-11 -translate-y-1/2 text-xs tabular-nums">
                {clock_of(hour * 60)}
            </span>
        </div>
    }
}

fn event_view(event: &'static Event) -> impl IntoView {
    view! {
        <div class=event_class_of(event) style=place_of(event.from, event.to)>
            <span class="block truncate">{event.title}</span>
        </div>
    }
}

#[component]
pub fn Assistant07() -> impl IntoView {
    let length = RwSignal::new("45".to_string());
    let moment = RwSignal::new("any".to_string());
    let picked = RwSignal::new(None::<usize>);
    let is_booked = RwSignal::new(false);
    let minutes = move || length.with(|value| length_of(value));
    let slots = Memo::new(move |_| moment.with(|value| slots_of(minutes(), value)));
    let has_no_pick = Signal::derive(move || picked.get().is_none());
    let start = move || picked.get().unwrap_or(FIRST);
    let change_length = move |next: String| {
        length.set(next);
        picked.set(None);
    };
    let change_moment = move |next: String| {
        moment.set(next);
        picked.set(None);
    };
    let book = move |_: ev::MouseEvent| is_booked.set(true);
    let take_back = move |_: ev::MouseEvent| is_booked.set(false);
    let slot_view = move |(from, size): (usize, usize)| {
        let is_picked = move || picked.get() == Some(from);
        view! {
            <button
                type="button"
                aria-pressed=move || is_picked().to_string()
                class=move || slot_class_of(is_picked())
                on:click=move |_| picked.set(Some(from))
            >
                <span class="text-[13px] font-medium tabular-nums">{range_of(from, size)}</span>
                <span class=HINT>{reason_of(from, size)}</span>
            </button>
        }
    };
    let sized_slots = move || {
        let size = minutes();
        let slots = slots.get().into_iter();
        slots
            .map(|from| (from, size))
            .collect::<Vec<(usize, usize)>>()
    };
    let booked_view = move || {
        view! {
            <div
                role="status"
                class=cn(
                    &[WELL, ENTER, "flex flex-col items-start gap-3 p-4 text-[13px]"],
                )
            >
                <CalendarCheckIcon class="text-success-foreground size-5" />
                <p>
                    {move || {
                        let range = range_of(start(), minutes());
                        format!("Booked, {range}. Jonas gets the invitation.")
                    }}
                </p>
                <Button variant=ButtonVariant::Outline on_click=take_back>
                    <UndoIcon />
                    "Take it back"
                </Button>
            </div>
        }
    };
    let hours = (9..=17).map(hour_view);
    let events = EVENTS.iter().map(event_view);

    view! {
        <PanelCard
            class="max-w-2xl"
            title="A moment with Jonas"
            hint="Thursday. The times come from the gaps in both calendars."
            note="Fictional calendar."
        >
            <div class="grid gap-5 sm:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
                <div class="flex flex-col gap-3">
                    <Show when=move || !is_booked.get() fallback=booked_view>
                        <Segments
                            value=length
                            segments=segments_of(LENGTHS)
                            label="Length of the meeting"
                            on_value_change=change_length
                        />
                        <Segments
                            value=moment
                            segments=segments_of(MOMENTS)
                            label="Part of the day"
                            on_value_change=change_moment
                        />
                        <div aria-live="polite" class="flex flex-col gap-1.5">
                            <Show when=move || slots.with(Vec::is_empty)>
                                <p class="text-muted-foreground py-6 text-center text-[13px]">
                                    "No gap is long enough. Try a shorter meeting."
                                </p>
                            </Show>
                            <For each=sized_slots key=|slot| *slot children=slot_view />
                        </div>
                        <Button disabled=has_no_pick on_click=book>
                            "Book this time"
                        </Button>
                    </Show>
                </div>
                <div
                    class="relative ms-11 mt-2 mb-2"
                    style=format!("height:{}px", pixels_of(LAST - FIRST))
                >
                    {hours.collect_view()}
                    {events.collect_view()}
                    <Show when=move || !has_no_pick.get()>
                        <div
                            class=move || preview_class_of(is_booked.get())
                            style=move || place_of(start(), start() + minutes())
                        >
                            <span class="block truncate">"With Jonas"</span>
                        </div>
                    </Show>
                    <div
                        aria-hidden="true"
                        class="bg-destructive pointer-events-none absolute inset-x-0 h-px"
                        style=format!("top:{}px", pixels_of(NOW - FIRST))
                    >
                        <span class="bg-destructive absolute -left-1 size-2 -translate-y-[3.5px] rounded-full"></span>
                    </div>
                </div>
            </div>
        </PanelCard>
    }
}
