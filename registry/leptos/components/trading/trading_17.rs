use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BellIcon, BellOffIcon, CalendarIcon, ChevronDownIcon};

use super::parts::panel::{ILLUSTRATIVE, Panel};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

const ROW_BUTTON: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.03] flex min-h-12 min-w-0 flex-1 cursor-pointer items-center gap-3 rounded-md px-2 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-transform duration-200 motion-reduce:transition-none";

const FIGURES: &str = "grid grid-cols-3 gap-2 px-2 pt-1 pb-3 sm:ps-16";

const NOT_OUT: &str = "Not out yet";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Impact {
    Low,
    Medium,
    High,
}

impl Impact {
    fn level(self) -> usize {
        match self {
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 3,
        }
    }

    fn words(self) -> &'static str {
        match self {
            Self::Low => "Low impact",
            Self::Medium => "Medium impact",
            Self::High => "High impact",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Release {
    id: u32,
    day: &'static str,
    time: &'static str,
    title: &'static str,
    region: &'static str,
    impact: Impact,
    previous: &'static str,
    expected: &'static str,
    actual: Option<&'static str>,
}

const DAYS: [&str; 3] = ["Today", "Tomorrow", "Friday"];

const RELEASES: [Release; 7] = [
    Release {
        id: 1,
        day: "Today",
        time: "08:30",
        title: "Consumer prices",
        region: "Northern Union",
        impact: Impact::High,
        previous: "2.6%",
        expected: "2.5%",
        actual: Some("2.4%"),
    },
    Release {
        id: 2,
        day: "Today",
        time: "10:00",
        title: "Factory orders",
        region: "Westmark",
        impact: Impact::Medium,
        previous: "0.3%",
        expected: "0.5%",
        actual: None,
    },
    Release {
        id: 3,
        day: "Today",
        time: "14:00",
        title: "Crude stockpiles",
        region: "Westmark",
        impact: Impact::Low,
        previous: "1.9M",
        expected: "1.2M",
        actual: None,
    },
    Release {
        id: 4,
        day: "Tomorrow",
        time: "09:00",
        title: "Central bank rate decision",
        region: "Northern Union",
        impact: Impact::High,
        previous: "3.25%",
        expected: "3.00%",
        actual: None,
    },
    Release {
        id: 5,
        day: "Tomorrow",
        time: "11:30",
        title: "Retail sales",
        region: "Southport",
        impact: Impact::Medium,
        previous: "0.8%",
        expected: "0.4%",
        actual: None,
    },
    Release {
        id: 6,
        day: "Friday",
        time: "08:30",
        title: "New jobs",
        region: "Westmark",
        impact: Impact::High,
        previous: "142K",
        expected: "155K",
        actual: None,
    },
    Release {
        id: 7,
        day: "Friday",
        time: "10:00",
        title: "Consumer mood survey",
        region: "Southport",
        impact: Impact::Low,
        previous: "71.8",
        expected: "72.5",
        actual: None,
    },
];

fn impact_segments() -> Vec<Segment> {
    vec![
        Segment::new("1", "All"),
        Segment::new("2", "Medium up"),
        Segment::new("3", "High only"),
    ]
}

fn releases_on(day: &str, least: &str) -> Vec<Release> {
    let least = least.parse::<usize>().unwrap_or(1);
    RELEASES
        .into_iter()
        .filter(|release| {
            let is_same_day = release.day == day;
            let is_heavy_enough = release.impact.level() >= least;
            is_same_day && is_heavy_enough
        })
        .collect()
}

fn toggled(known: &[u32], id: u32) -> Vec<u32> {
    let mut next = known.to_vec();
    if next.contains(&id) {
        next.retain(|other| *other != id);
    } else {
        next.push(id);
    }
    next
}

fn bar_class_of(place: usize, level: usize) -> &'static str {
    if place > level {
        return "bg-foreground/15 w-1 rounded-full";
    }
    if level == 3 {
        return "bg-destructive w-1 rounded-full";
    }
    if level == 2 {
        return "bg-warning w-1 rounded-full";
    }
    "bg-foreground/50 w-1 rounded-full"
}

fn bar_style_of(place: usize) -> String {
    let height = 4 + place * 3;
    format!("height:{height}px")
}

fn chevron_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[CHEVRON, "rotate-180"]);
    }
    CHEVRON.to_string()
}

fn reminder_label_of(is_on: bool, release: &Release) -> String {
    let title = release.title;
    if is_on {
        return format!("Stop the reminder for {title}");
    }
    format!("Remind me before {title}")
}

fn reminder_spoken_of(is_on: bool, release: &Release) -> String {
    let title = release.title;
    if is_on {
        return format!("Reminder set 10 minutes before {title}");
    }
    format!("Reminder removed for {title}")
}

fn count_words_of(count: usize) -> String {
    if count == 0 {
        return "No reminders set".to_string();
    }
    if count == 1 {
        return "1 reminder, 10 minutes before".to_string();
    }
    format!("{count} reminders, 10 minutes before each")
}

#[component]
fn ImpactMark(impact: Impact) -> impl IntoView {
    let bars = (1..=3_usize)
        .map(|place| {
            let class = bar_class_of(place, impact.level());
            view! { <span class=class style=bar_style_of(place)></span> }
        })
        .collect_view();
    view! {
        <span
            role="img"
            aria-label=impact.words()
            title=impact.words()
            class="flex h-3.5 shrink-0 items-end gap-0.5"
        >
            {bars}
        </span>
    }
}

#[component]
fn ReleaseFigure(label: &'static str, value: &'static str) -> impl IntoView {
    view! {
        <div>
            <dt class="text-muted-foreground text-xs">{label}</dt>
            <dd class="text-[13px] font-medium tabular-nums">{value}</dd>
        </div>
    }
}

#[component]
fn ReleaseRow(
    release: Release,
    #[prop(into)] is_open: Signal<bool>,
    #[prop(into)] is_reminded: Signal<bool>,
    on_toggle: Callback<u32>,
    on_remind: Callback<u32>,
) -> impl IntoView {
    let is_out = release.actual.is_some();
    let toggle = move |_: ev::MouseEvent| on_toggle.run(release.id);
    let remind = move |_: ev::MouseEvent| on_remind.run(release.id);
    let actual = release.actual.map(|actual| {
        view! { <span class="text-[13px] font-medium tabular-nums">{actual}</span> }
    });
    let chevron_class = Signal::derive(move || chevron_class_of(is_open.get()));
    view! {
        <li>
            <div class="flex items-center gap-1">
                <button
                    type="button"
                    aria-expanded=move || is_open.get().to_string()
                    class=ROW_BUTTON
                    on:click=toggle
                >
                    <span class="text-muted-foreground w-10 shrink-0 text-xs tabular-nums">
                        {release.time}
                    </span>
                    <ImpactMark impact=release.impact />
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class="truncate text-[13px] font-medium">{release.title}</span>
                        <span class="text-muted-foreground truncate text-xs">
                            {release.region}
                        </span>
                    </span>
                    {actual}
                    <ChevronDownIcon class=chevron_class />
                </button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    disabled=is_out
                    on_click=remind
                    attr:aria-pressed=move || is_reminded.get().to_string()
                    attr:aria-label=move || reminder_label_of(is_reminded.get(), &release)
                >
                    <Show
                        when=move || is_reminded.get()
                        fallback=|| {
                            view! { <BellOffIcon class="text-muted-foreground size-3.5" /> }
                        }
                    >
                        <BellIcon class="text-primary size-3.5" />
                    </Show>
                </Button>
            </div>
            <AnimatedSize>
                <Show when=move || is_open.get()>
                    <dl class=FIGURES>
                        <ReleaseFigure label="Previous" value=release.previous />
                        <ReleaseFigure label="Expected" value=release.expected />
                        <ReleaseFigure
                            label="Actual"
                            value=release.actual.unwrap_or(NOT_OUT)
                        />
                    </dl>
                </Show>
            </AnimatedSize>
        </li>
    }
}

#[component]
pub fn Trading17() -> impl IntoView {
    let least = RwSignal::new("1".to_string());
    let open = RwSignal::new(vec![1_u32]);
    let reminders = RwSignal::new(vec![4_u32]);
    let spoken = RwSignal::new(String::new());
    let remind = Callback::new(move |id: u32| {
        let next = reminders.with_untracked(|reminders| toggled(reminders, id));
        let is_on = next.contains(&id);
        reminders.set(next);
        let release = RELEASES.into_iter().find(|release| release.id == id);
        if let Some(release) = release {
            spoken.set(reminder_spoken_of(is_on, &release));
        }
    });
    let toggle = Callback::new(move |id: u32| {
        let next = open.with_untracked(|open| toggled(open, id));
        open.set(next);
    });
    let release_row = move |release: Release| {
        let is_open = Signal::derive(move || open.with(|open| open.contains(&release.id)));
        let is_reminded =
            Signal::derive(move || reminders.with(|reminders| reminders.contains(&release.id)));
        view! {
            <ReleaseRow
                release=release
                is_open=is_open
                is_reminded=is_reminded
                on_toggle=toggle
                on_remind=remind
            />
        }
    };
    let day_section = move |day: &'static str| {
        let releases = Memo::new(move |_| least.with(|least| releases_on(day, least)));
        let is_empty = move || releases.with(Vec::is_empty);
        view! {
            <section aria-label=day class="px-2 pt-2">
                <h4 class="text-muted-foreground px-2 pb-1 text-xs font-medium">{day}</h4>
                <ul class="flex flex-col">
                    <For
                        each=move || releases.get()
                        key=|release| release.id
                        children=release_row
                    />
                    <Show when=is_empty>
                        <li class="text-muted-foreground px-2 py-3 text-[13px]">
                            "Nothing this heavy planned"
                        </li>
                    </Show>
                </ul>
            </section>
        }
    };
    view! {
        <Panel title="Economic calendar" note=ILLUSTRATIVE class="max-w-lg">
            <div class="px-4 pb-2">
                <Segments
                    value=least
                    segments=impact_segments()
                    label="Smallest impact shown"
                    class="w-full"
                    on_value_change=move |id: String| least.set(id)
                />
            </div>
            {DAYS.into_iter().map(day_section).collect_view()}
            <p class="text-muted-foreground flex items-center gap-2 px-4 py-3 text-xs">
                <CalendarIcon class="size-3.5" />
                {move || count_words_of(reminders.with(Vec::len))}
            </p>
            <LiveRegion message=spoken />
        </Panel>
    }
}
