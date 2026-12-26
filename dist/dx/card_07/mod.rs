use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckCheckIcon, ClockIcon, FolderIcon, Icon, IconProps, ZapIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::spoken_unless;
use crate::components::card::Card;
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};

use self::parts::deck::wrap_index;
use self::parts::sample_note::SampleNote;
use self::parts::use_card_demo::use_card_demo;

#[derive(Clone, Copy)]
pub struct WeekFigure {
    pub id: &'static str,
    pub name: &'static str,
    pub value: &'static str,
    pub unit: Option<&'static str>,
    pub detail: &'static str,
    pub icon: Icon,
}

impl PartialEq for WeekFigure {
    fn eq(&self, other: &Self) -> bool {
        let is_same_figure = self.id == other.id;
        let reads_same = self.value == other.value;
        is_same_figure && reads_same
    }
}

const AWAY_PX: isize = 84;

const WHEEL_PEEK: &str = "[--peek:52px] @2xs:[--peek:46px]";

const ROW: &str = "absolute inset-x-0 top-1/2 -mt-7 flex h-14 flex-wrap content-center items-center gap-x-3 px-3 @2xs:flex-nowrap transition-[transform,opacity] duration-500 ease-(--ease-in-out-strong)";

const FADED_ENDS: &str = "[mask-image:linear-gradient(to_bottom,transparent,black_1.75rem,black_calc(100%_-_1.75rem),transparent)]";

const FRONT: &str = "transform:translateY(0px) scale(1);opacity:1";

#[derive(Clone, Copy, PartialEq)]
pub struct WeekFiguresHandle {
    step: CopyValue<Option<Signal<isize>>>,
}

impl WeekFiguresHandle {
    pub fn next(&self) {
        let Some(mut step) = self.step.cloned() else {
            return;
        };
        step.with_mut(|current| *current += 1);
    }
}

fn use_week_figures_handle() -> WeekFiguresHandle {
    let step = use_hook(|| CopyValue::new(None));
    WeekFiguresHandle { step }
}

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

#[component]
fn FigureRow(figure: WeekFigure, offset: isize) -> Element {
    let style = row_style_of(offset);
    let glyph = (figure.icon)(IconProps::default());
    rsx! {
        div { style, class: ROW,
            span { class: "keycap-3d text-muted-foreground hidden size-8 shrink-0 items-center justify-center rounded-lg @2xs:flex [&_svg]:size-4",
                {glyph}
            }
            p { class: "flex min-w-0 flex-1 items-baseline gap-1.5",
                span { class: "text-2xl leading-7 font-semibold tabular-nums", "{figure.value}" }
                if let Some(unit) = figure.unit {
                    span { class: "text-muted-foreground truncate text-[13px]", "{unit}" }
                }
            }
            p { class: "flex min-w-0 basis-full items-baseline gap-1.5 @2xs:block @2xs:basis-auto @2xs:text-end",
                span { class: "block truncate text-[13px] font-medium", "{figure.name}" }
                span { class: "text-muted-foreground block truncate text-xs", "{figure.detail}" }
            }
        }
    }
}

#[component]
fn WeekFigures(
    #[props(into)] title: String,
    #[props(into)] period: String,
    figures: Vec<WeekFigure>,
    #[props(into)] note: Option<String>,
    handle: Option<WeekFiguresHandle>,
    #[props(default)] is_silent: bool,
) -> Element {
    let title_id = use_id();
    let mut step = use_signal(|| 0_isize);
    if let Some(handle) = handle {
        let mut kept = handle.step;
        kept.set(Some(step));
    }
    let count = figures.len();
    let current = step();
    let active_index = wrap_index(current, count);
    let Some(active) = figures.get(active_index).copied() else {
        return rsx! {};
    };
    let reach = reach_of(count);
    let offsets = offsets_of(reach);
    let mut rows = Vec::new();
    for offset in offsets {
        let position = current + offset;
        let index = wrap_index(position, count);
        let figure = figures[index];
        rows.push((position, figure, offset));
    }
    let segments: Vec<Segment> = figures
        .iter()
        .map(|figure| Segment {
            value: figure.id.to_string(),
            label: figure.name.to_string(),
            is_disabled: false,
        })
        .collect();
    let picked = figures.clone();
    let pick = move |figure_id: String| {
        let found = picked.iter().position(|figure| figure.id == figure_id);
        let Some(target) = found else {
            return;
        };
        let from = wrap_index(*step.peek(), count);
        let turn = shortest_turn_of(from, target, count);
        step.with_mut(|current| *current += turn);
    };
    let spoken = spoken_figure_of(&active);
    let message = spoken_unless(is_silent, &spoken).to_string();
    let wheel_class = cn(&["relative h-36 overflow-hidden", FADED_ENDS, WHEEL_PEEK]);
    let labelled_by = title_id.clone();
    rsx! {
        Card {
            role: "group",
            aria_labelledby: labelled_by,
            class: "@container relative w-full gap-4 p-5",
            div { class: "flex items-start justify-between gap-3",
                div { class: "min-w-0",
                    h3 { id: title_id, class: "text-sm font-medium", "{title}" }
                    p { class: "text-muted-foreground truncate text-xs", "{period}" }
                }
                if let Some(text) = note {
                    SampleNote { text }
                }
            }
            div { "aria-hidden": "true", class: wheel_class,
                div { class: "bg-foreground/[0.04] absolute inset-x-0 top-1/2 -mt-7 h-14 rounded-lg" }
                for (position, figure, offset) in rows {
                    FigureRow { key: "{position}", figure, offset }
                }
            }
            dl { class: "sr-only",
                for figure in figures {
                    div { key: "{figure.id}",
                        dt { "{figure.name}" }
                        dd {
                            {amount_of(&figure)}
                            ", "
                            "{figure.detail}"
                        }
                    }
                }
            }
            Segments {
                value: active.id,
                segments,
                on_value_change: pick,
                label: "Figure in front",
                class: "w-full",
                item_class: "@max-3xs:px-1",
            }
            LiveRegion { message }
        }
    }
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

#[component]
pub fn Card07() -> Element {
    let wheel = use_week_figures_handle();
    let demo = use_card_demo(
        vec![AutoplayStep::new(2200.0, move || wheel.next())],
        AutoplayOptions::new().loop_after(0.0),
    );
    rsx! {
        div {
            class: "min-h-[17.5rem] w-full max-w-[21rem]",
            "data-ndekoui-autoplay": demo.autoplay_mark(),
            "data-ndekoui-kept-height": demo.kept_mark(),
            onmounted: move |event| demo.on_mounted(event),
            WeekFigures {
                title: "This week",
                period: "Nov 9 to 15",
                figures: figures(),
                note: "Illustrative",
                handle: wheel,
                is_silent: demo.is_autoplaying(),
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
