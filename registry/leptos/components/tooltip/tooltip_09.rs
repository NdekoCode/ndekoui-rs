use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_leptos::tooltip::{TooltipPopup, TooltipPortal, TooltipPositioner};
use ndekoui_leptos::use_id;

use crate::components::lib::recipes::POPUP_TRANSITION;
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE, Tooltip, TooltipHandle, TooltipPayload, TooltipTrigger, use_tooltip_handle,
};

/// Where a visit came from.
#[derive(Clone, Copy)]
enum Source {
    Direct,
    Search,
    Referral,
}

struct SourceEntry {
    key: Source,
    label: &'static str,
    color_class: &'static str,
}

#[derive(Clone, Copy)]
struct Visits {
    direct: u32,
    search: u32,
    referral: u32,
}

/// One day of the week and its visits by source.
#[derive(Clone, Copy)]
struct DayVisits {
    day: &'static str,
    date: &'static str,
    visits: Visits,
}

const SOURCES: [SourceEntry; 3] = [
    SourceEntry {
        key: Source::Direct,
        label: "Direct",
        color_class: "bg-chart-1",
    },
    SourceEntry {
        key: Source::Search,
        label: "Search",
        color_class: "bg-chart-2",
    },
    SourceEntry {
        key: Source::Referral,
        label: "Referral",
        color_class: "bg-chart-3",
    },
];

const WEEK: [DayVisits; 7] = [
    DayVisits {
        day: "Mon",
        date: "Monday, Aug 12",
        visits: Visits {
            direct: 380,
            search: 690,
            referral: 110,
        },
    },
    DayVisits {
        day: "Tue",
        date: "Tuesday, Aug 13",
        visits: Visits {
            direct: 412,
            search: 736,
            referral: 128,
        },
    },
    DayVisits {
        day: "Wed",
        date: "Wednesday, Aug 14",
        visits: Visits {
            direct: 356,
            search: 640,
            referral: 96,
        },
    },
    DayVisits {
        day: "Thu",
        date: "Thursday, Aug 15",
        visits: Visits {
            direct: 440,
            search: 802,
            referral: 150,
        },
    },
    DayVisits {
        day: "Fri",
        date: "Friday, Aug 16",
        visits: Visits {
            direct: 398,
            search: 710,
            referral: 134,
        },
    },
    DayVisits {
        day: "Sat",
        date: "Saturday, Aug 17",
        visits: Visits {
            direct: 210,
            search: 388,
            referral: 64,
        },
    },
    DayVisits {
        day: "Sun",
        date: "Sunday, Aug 18",
        visits: Visits {
            direct: 186,
            search: 342,
            referral: 58,
        },
    },
];

const BAR_TRIGGER: &str = "hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-ring focus-visible:ring-offset-background flex h-full w-9.5 flex-col items-center gap-1.5 rounded-md px-[9px] pt-2 pb-1 outline-none focus-visible:ring-2 focus-visible:ring-offset-2";

const READOUT_SURFACE: &str =
    "surface-raised flex w-48 flex-col gap-2 rounded-xl p-3 text-[13px] outline-none";

const READOUT_INSTANT: &str = "data-instant:transition-none";

const BAR_DELAY: u32 = 0;

const READOUT_OFFSET: f64 = 6.0;

const TOUCH: &str = "touch";

/// The readout's classes: its surface, the popup transition, none while instant.
fn readout_class() -> String {
    let parts = [READOUT_SURFACE, POPUP_TRANSITION, READOUT_INSTANT];
    parts.join(" ")
}

fn count_of(day: &DayVisits, source: Source) -> u32 {
    match source {
        Source::Direct => day.visits.direct,
        Source::Search => day.visits.search,
        Source::Referral => day.visits.referral,
    }
}

fn total_of(day: &DayVisits) -> u32 {
    let Visits {
        direct,
        search,
        referral,
    } = day.visits;
    direct + search + referral
}

fn busiest_day_total() -> u32 {
    let totals = WEEK.iter().map(total_of);
    let busiest = totals.max();
    busiest.unwrap_or_default()
}

fn percent_of(part: u32, whole: u32) -> String {
    let ratio = f64::from(part) / f64::from(whole);
    let percent = ratio * 100.0;
    format!("{percent}%")
}

fn format_visits(count: u32) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return count.to_string();
    };
    format.format(f64::from(count))
}

fn visits_of_source(day: &DayVisits, source: &SourceEntry) -> String {
    let count = count_of(day, source.key);
    let count = format_visits(count);
    let label = source.label.to_lowercase();
    format!("{count} {label}")
}

fn readout_label_of(day: &DayVisits) -> String {
    let parts = SOURCES.iter().map(|source| visits_of_source(day, source));
    let parts: Vec<String> = parts.collect();
    let summary = parts.join(", ");
    format!("{}: {summary} visits", day.date)
}

fn trigger_id_of(chart_id: &str, day: &DayVisits) -> String {
    format!("{chart_id}-{}", day.day)
}

/// One source's share of a day's bar.
fn segment_of(day: &DayVisits, total: u32, source: &SourceEntry) -> impl IntoView + use<> {
    let count = count_of(day, source.key);
    let height = percent_of(count, total);
    let style = format!("height:{height}");
    let class = source.color_class;
    view! { <span class=class style=style></span> }
}

/// One source's row in the readout.
fn source_row_of(day: &DayVisits, source: &SourceEntry) -> impl IntoView + use<> {
    let dot_class = cn(&["size-2 shrink-0 rounded-full", source.color_class]);
    let count = count_of(day, source.key);
    let visits = format_visits(count);
    let label = source.label;
    view! {
        <li class="flex items-center gap-2">
            <span class=dot_class aria-hidden="true"></span>
            {label}
            <span class="ml-auto font-medium tabular-nums">{visits}</span>
        </li>
    }
}

/// The date and each source's visits, for the day that opened the readout.
fn readout_body_of(day: Option<DayVisits>) -> Option<AnyView> {
    let day = day?;
    let rows = SOURCES.iter().map(|source| source_row_of(&day, source));
    let rows = rows.collect_view();
    let view = view! {
        <p class="text-[13px] leading-none font-medium">{day.date}</p>
        <ul class="flex flex-col gap-1.5 text-xs">{rows}</ul>
    };
    Some(view.into_any())
}

fn day_bar_of(
    chart_id: &str,
    day: &DayVisits,
    readout: TooltipHandle<DayVisits>,
) -> impl IntoView + use<> {
    let trigger_id = trigger_id_of(chart_id, day);
    let day = *day;
    view! { <DayBar day=day trigger_id=trigger_id readout=readout /> }
}

/// A week's bars of visits by source, each opening the shared readout of
/// its day, on hover, on focus and on a tap.
#[component]
pub fn Tooltip09() -> impl IntoView {
    let chart_id = use_id();
    let readout = use_tooltip_handle::<DayVisits>();
    let positioner_class = cn(&["z-50", TOOLTIP_GLIDE]);
    let positioner_class = StoredValue::new(positioner_class);
    let popup_class = readout_class();
    let popup_class = StoredValue::new(popup_class);
    let bars = move || {
        let bars = WEEK.iter().map(|day| day_bar_of(&chart_id, day, readout));
        bars.collect_view()
    };
    view! {
        <figure class="flex flex-col gap-2">
            <figcaption class="text-muted-foreground text-xs">
                "Visits by source, week of Aug 12"
            </figcaption>
            <div class="flex h-36 items-end">{bars}</div>
            <Tooltip handle=readout>
                <TooltipPortal>
                    <TooltipPositioner
                        side_offset=READOUT_OFFSET
                        class=positioner_class.get_value()
                    >
                        <TooltipPopup class=popup_class.get_value()>
                            {move || readout_body_of(readout.payload())}
                        </TooltipPopup>
                    </TooltipPositioner>
                </TooltipPortal>
            </Tooltip>
        </figure>
    }
}

/// One day's bar: its sources stacked, its height the share of the
/// busiest day.
#[component]
fn DayBar(day: DayVisits, trigger_id: String, readout: TooltipHandle<DayVisits>) -> impl IntoView {
    let pointer_type = StoredValue::new(String::new());
    let total = total_of(&day);
    let busiest = busiest_day_total();
    let bar_height = percent_of(total, busiest);
    let bar_style = format!("height:{bar_height}");
    let label = readout_label_of(&day);
    let segments = SOURCES.iter().map(|source| segment_of(&day, total, source));
    let segments = segments.collect_view();
    let remember_pointer_type = move |event: ev::PointerEvent| {
        let kind = event.pointer_type();
        pointer_type.set_value(kind);
    };
    let tap_trigger_id = trigger_id.clone();
    // Base UI tooltips ignore touch, so a tap opens the readout itself.
    let open_on_tap = move |_event: ev::MouseEvent| {
        let is_tap = pointer_type.with_value(|kind| kind.as_str() == TOUCH);
        if !is_tap {
            return;
        }
        readout.open(&tap_trigger_id);
    };
    view! {
        <TooltipTrigger
            id=trigger_id
            handle=readout
            payload=TooltipPayload::new(day)
            delay=BAR_DELAY
            close_on_click=false
            plain=true
            on_pointer_down=remember_pointer_type
            on_click=open_on_tap
            class=BAR_TRIGGER
            attr:aria-label=label
        >
            <span class="flex w-full flex-1 items-end">
                <span
                    class="flex w-full flex-col-reverse overflow-hidden rounded-[3px]"
                    style=bar_style
                >
                    {segments}
                </span>
            </span>
            <span class="text-muted-foreground text-[11px]">{day.day}</span>
        </TooltipTrigger>
    }
}
