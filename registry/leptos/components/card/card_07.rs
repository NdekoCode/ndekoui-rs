use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckCheckIcon, ClockIcon, FolderIcon, Icon, IconProps, ZapIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::card::Card;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::deck::wrap_index;
use super::parts::sample_note::SampleNote;
use super::parts::use_card_demo::use_card_demo;

/// One figure of the week.
#[derive(Clone, Copy)]
pub struct WeekFigure {
    pub id: &'static str,
    /// One word, for the switch and the row: "Focus".
    pub name: &'static str,
    /// The figure as it reads, already formatted: "18h 40m", "23".
    pub value: &'static str,
    /// What the figure counts when it does not say so itself.
    pub unit: Option<&'static str>,
    pub detail: &'static str,
    pub icon: Icon,
}

const AWAY_PX: isize = 84;

/// A narrow card stacks each figure over its label, so the faint
/// neighbours of the front row sit further out there.
const WHEEL_PEEK: &str = "[--peek:52px] @2xs:[--peek:46px]";

const ROW: &str = "absolute inset-x-0 top-1/2 -mt-7 flex h-14 flex-wrap content-center items-center gap-x-3 px-3 @2xs:flex-nowrap transition-[transform,opacity] duration-500 ease-(--ease-in-out-strong)";

const FADED_ENDS: &str = "[mask-image:linear-gradient(to_bottom,transparent,black_1.75rem,black_calc(100%_-_1.75rem),transparent)]";

const FRONT: &str = "transform:translateY(0px) scale(1);opacity:1";

/// Rolls the wheel from outside, for a demonstration or a timer of the
/// page.
#[derive(Clone, Copy)]
pub struct WeekFiguresHandle {
    step: StoredValue<Option<RwSignal<isize>>>,
}

impl Default for WeekFiguresHandle {
    fn default() -> Self {
        Self {
            step: StoredValue::new(None),
        }
    }
}

impl WeekFiguresHandle {
    /// The next figure comes to the front.
    pub fn next(&self) {
        let Some(step) = self.step.get_value() else {
            return;
        };
        step.update(|current| *current += 1);
    }
}

/// The row in front sits in the middle, one row shows faintly on each
/// side, and the rest wait out of sight.
fn row_style_of(offset: isize) -> String {
    let distance = offset.abs();
    let side = offset.signum();
    if distance == 0 {
        return FRONT.to_string();
    }
    if distance == 1 {
        return format!("transform:translateY(calc({side} * var(--peek))) scale(0.86);opacity:0.4");
    }
    let shift = side * AWAY_PX;
    format!("transform:translateY({shift}px) scale(0.8);opacity:0")
}

/// How far the rows are kept on each side of the front one. A row that
/// will show after a turn is already there, waiting out of sight, so it
/// travels in instead of appearing.
fn reach_of(count: usize) -> isize {
    if count < 2 {
        return 0;
    }
    let farthest_turn = count / 2;
    let reach = farthest_turn + 1;
    reach as isize
}

fn offsets_of(reach: isize) -> Vec<isize> {
    let range = -reach..=reach;
    range.collect()
}

/// The shortest way round the loop from one figure to another: forward
/// when both ways are equal.
fn shortest_turn_of(from: usize, to: usize, count: usize) -> isize {
    let to = to as isize;
    let from = from as isize;
    let gap = to - from;
    let ahead = wrap_index(gap, count);
    let behind = count - ahead;
    if ahead <= behind {
        return ahead as isize;
    }
    let behind = behind as isize;
    -behind
}

fn amount_of(figure: &WeekFigure) -> String {
    let Some(unit) = figure.unit else {
        return figure.value.to_string();
    };
    format!("{} {unit}", figure.value)
}

fn spoken_figure_of(figure: &WeekFigure) -> String {
    let amount = amount_of(figure);
    format!("{}: {amount}, {}", figure.name, figure.detail)
}

/// One figure on the wheel, placed by its offset from the front row.
#[component]
fn FigureRow(figure: WeekFigure, offset: Signal<isize>) -> impl IntoView {
    let style = move || row_style_of(offset.get());
    let glyph = (figure.icon)(IconProps::builder().build());
    view! {
        <div style=style class=ROW>
            <span class="keycap-3d text-muted-foreground hidden size-8 shrink-0 items-center justify-center rounded-lg @2xs:flex [&_svg]:size-4">
                {glyph}
            </span>
            <p class="flex min-w-0 flex-1 items-baseline gap-1.5">
                <span class="text-2xl leading-7 font-semibold tabular-nums">{figure.value}</span>
                {figure
                    .unit
                    .map(|unit| {
                        view! {
                            <span class="text-muted-foreground truncate text-[13px]">{unit}</span>
                        }
                    })}
            </p>
            <p class="flex min-w-0 basis-full items-baseline gap-1.5 @2xs:block @2xs:basis-auto @2xs:text-end">
                <span class="block truncate text-[13px] font-medium">{figure.name}</span>
                <span class="text-muted-foreground block truncate text-xs">{figure.detail}</span>
            </p>
        </div>
    }
}

/// The figures of a week on a wheel: one in front, its neighbours faint
/// above and below. The switch under it brings any figure to the front by
/// the shortest way round.
#[component]
fn WeekFigures(
    #[prop(into)] title: String,
    /// The days the figures cover: "Nov 9 to 15".
    #[prop(into)]
    period: String,
    figures: Vec<WeekFigure>,
    /// Says the figures are made up. Leave it out for real figures.
    #[prop(into, optional)]
    note: Option<String>,
    /// Rolls the wheel from outside.
    #[prop(optional)]
    handle: Option<WeekFiguresHandle>,
    /// Keeps the live region quiet while a demonstration rolls the wheel.
    #[prop(into, optional)]
    is_silent: Signal<bool>,
) -> impl IntoView {
    let title_id = use_id();
    let step = RwSignal::new(0_isize);
    if let Some(handle) = handle {
        handle.step.set_value(Some(step));
    }
    let count = figures.len();
    if count == 0 {
        return ().into_any();
    }
    let all = StoredValue::new(figures);
    let active_index = move || wrap_index(step.get(), count);
    let active = move || all.with_value(|figures| figures[active_index()]);
    let reach = reach_of(count);
    let offsets = offsets_of(reach);
    let figure_at = move |position: isize| {
        let index = wrap_index(position, count);
        all.with_value(|figures| figures[index])
    };
    let positions = move || {
        let current = step.get();
        let placed: Vec<isize> = offsets.iter().map(|offset| current + offset).collect();
        placed
    };
    let segments: Vec<Segment> = all.with_value(|figures| {
        figures
            .iter()
            .map(|figure| Segment {
                value: figure.id.to_string(),
                label: figure.name.to_string(),
                is_disabled: false,
            })
            .collect()
    });
    let pick = Callback::new(move |figure_id: String| {
        let found =
            all.with_value(|figures| figures.iter().position(|figure| figure.id == figure_id));
        let Some(target) = found else {
            return;
        };
        let from = wrap_index(step.get_untracked(), count);
        let turn = shortest_turn_of(from, target, count);
        step.update(|current| *current += turn);
    });
    let active_id = Signal::derive(move || active().id.to_string());
    let announcement = Signal::derive(move || {
        let spoken = spoken_figure_of(&active());
        let silent = is_silent.get();
        spoken_unless(silent, &spoken).to_string()
    });
    let summary = all.with_value(|figures| {
        figures
            .iter()
            .map(|figure| {
                let amount = amount_of(figure);
                view! {
                    <div>
                        <dt>{figure.name}</dt>
                        <dd>{amount} ", " {figure.detail}</dd>
                    </div>
                }
            })
            .collect_view()
    });
    let wheel_class = cn(&["relative h-36 overflow-hidden", FADED_ENDS, WHEEL_PEEK]);
    let labelled_by = title_id.clone();
    view! {
        <Card
            attr:role="group"
            attr:aria-labelledby=labelled_by
            class="@container relative w-full gap-4 p-5"
        >
            <div class="flex items-start justify-between gap-3">
                <div class="min-w-0">
                    <h3 id=title_id class="text-sm font-medium">
                        {title}
                    </h3>
                    <p class="text-muted-foreground truncate text-xs">{period}</p>
                </div>
                {note.map(|text| view! { <SampleNote text=text /> })}
            </div>
            <div aria-hidden="true" class=wheel_class>
                <div class="bg-foreground/[0.04] absolute inset-x-0 top-1/2 -mt-7 h-14 rounded-lg"></div>
                <For each=positions key=|position| *position let:position>
                    <FigureRow
                        figure=figure_at(position)
                        offset=Signal::derive(move || position - step.get())
                    />
                </For>
            </div>
            <dl class="sr-only">{summary}</dl>
            <Segments
                value=active_id
                segments=segments
                on_value_change=pick
                label="Figure in front"
                class="w-full"
                item_class="@max-3xs:px-1"
            />
            <LiveRegion message=announcement />
        </Card>
    }
    .into_any()
}

fn figures() -> Vec<WeekFigure> {
    vec![
        WeekFigure {
            id: "focus",
            name: "Focus",
            value: "18h 40m",
            unit: None,
            detail: "of 24h planned",
            icon: ClockIcon,
        },
        WeekFigure {
            id: "tasks",
            name: "Tasks",
            value: "23",
            unit: Some("done"),
            detail: "4 more than last week",
            icon: CheckCheckIcon,
        },
        WeekFigure {
            id: "streak",
            name: "Streak",
            value: "9",
            unit: Some("days"),
            detail: "longest this quarter",
            icon: ZapIcon,
        },
        WeekFigure {
            id: "projects",
            name: "Projects",
            value: "4",
            unit: Some("active"),
            detail: "with time logged",
            icon: FolderIcon,
        },
    ]
}

/// The figures of a week on a wheel that rolls one figure at a time. The
/// demonstration rolls it on its own.
#[component]
pub fn Card07() -> impl IntoView {
    let wheel = WeekFiguresHandle::default();
    let steps = vec![AutoplayStep::new(2200.0, move || wheel.next())];
    let options = AutoplayOptions::new().loop_after(0.0);
    let demo = use_card_demo(steps, options);
    view! {
        <div node_ref=demo.node_ref class="min-h-[17.5rem] w-full max-w-[21rem]">
            <WeekFigures
                title="This week"
                period="Nov 9 to 15"
                figures=figures()
                note="Illustrative"
                handle=wheel
                is_silent=demo.is_autoplaying
            />
        </div>
    }
}
