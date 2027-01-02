use gpui::{ClickEvent, DefiniteLength, Role};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tooltip::{TooltipPopup, TooltipPortal, TooltipPositioner};

use crate::components::lib::recipes::popup_transition;
use crate::components::ui::tooltip::{
    Tooltip, TooltipHandle, TooltipPayload, TooltipStore, TooltipTrigger, use_tooltip_handle,
};

#[derive(Clone, Copy)]
enum Source {
    Direct,
    Search,
    Referral,
}

#[derive(Clone)]
struct SourceEntry {
    key: Source,
    label: &'static str,
    color_look: fn() -> Look,
}

#[derive(Clone, Copy, PartialEq)]
struct Visits {
    direct: u32,
    search: u32,
    referral: u32,
}

#[derive(Clone, Copy, PartialEq)]
struct DayVisits {
    day: &'static str,
    date: &'static str,
    visits: Visits,
}

const SOURCES: [SourceEntry; 3] = [
    SourceEntry {
        key: Source::Direct,
        label: "Direct",
        color_look: || Look::new().bg(theme().chart_1),
    },
    SourceEntry {
        key: Source::Search,
        label: "Search",
        color_look: || Look::new().bg(theme().chart_2),
    },
    SourceEntry {
        key: Source::Referral,
        label: "Referral",
        color_look: || Look::new().bg(theme().chart_3),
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

fn bar_trigger_look() -> Look {
    Look::new()
        .flex()
        .h_full()
        .w(rems(2.375))
        .flex_col()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px(px(9.0))
        .pt_2()
        .pb_1()
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn readout_surface_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .w_48()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_3()
        .text_size(px(13.0))
}

fn readout_instant_look() -> Look {
    Look::new().when_data("instant", |look| look.no_transition())
}

const BAR_DELAY: u32 = 0;

const READOUT_OFFSET: f64 = 6.0;

const TOUCH: &str = "touch";

fn readout_look() -> Look {
    let parts = [
        readout_surface_look(),
        popup_transition(),
        readout_instant_look(),
    ];
    cn(parts)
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

fn share_of(part: u32, whole: u32) -> DefiniteLength {
    let share = f64::from(part) / f64::from(whole);
    relative(share as f32)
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

fn segment_style_of(day: &DayVisits, total: u32, source: &SourceEntry) -> Look {
    let count = count_of(day, source.key);
    let height = share_of(count, total);
    Look::new().h(height)
}

fn source_row(day: &DayVisits, source: &SourceEntry) -> AnyElement {
    let dot_look = cn([
        Look::new().size_2().flex_shrink_0().rounded_full(),
        (source.color_look)(),
    ]);
    let count = count_of(day, source.key);
    let visits = format_visits(count);
    div()
        .id(source.label)
        .look(Look::new().flex().items_center().gap_2())
        .child(div().look(dot_look).data("aria-hidden", true))
        .child(source.label)
        .child(
            div()
                .look(
                    Look::new()
                        .ml_auto()
                        .font_weight(FontWeight::MEDIUM)
                        .tabular(),
                )
                .child(visits),
        )
        .into_any_element()
}

fn readout_body(day: Option<DayVisits>) -> Roots {
    let Some(day) = day else {
        return Roots::new();
    };
    Roots::new()
        .child(
            div()
                .look(
                    Look::new()
                        .text_size(px(13.0))
                        .line_height(relative(1.0))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(day.date),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .role(Role::List)
                .children(SOURCES.iter().map(|source| source_row(&day, source))),
        )
}

pub struct Tooltip09 {
    key: Key,
}

component!(Tooltip09);
ndekoui_gpui::default_new!(Tooltip09);

#[allow(dead_code)]
impl Tooltip09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tooltip09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chart_id = use_id(window, cx);
        let readout = use_tooltip_handle::<DayVisits>(window, cx);
        let shown = readout.payload();
        let positioner_look = Look::new().z(50);
        let popup_look = readout_look();
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Visits by source, week of Aug 12"),
            )
            .child(
                div()
                    .look(Look::new().flex().h(rems(9.0)).items_end())
                    .children(WEEK.iter().map(|day| {
                        DayBar::new(*day, readout)
                            .key(day.day)
                            .trigger_id(trigger_id_of(&chart_id, day))
                    })),
            )
            .child(
                Tooltip::new().handle(TooltipStore::from(readout)).child(
                    TooltipPortal::new().child(
                        TooltipPositioner::new()
                            .look(positioner_look)
                            .side_offset(READOUT_OFFSET)
                            .child(
                                TooltipPopup::new()
                                    .look(popup_look)
                                    .children(readout_body(shown)),
                            ),
                    ),
                ),
            )
    }
}

struct DayBar {
    key: Key,
    day: DayVisits,
    trigger_id: String,
    readout: TooltipHandle<DayVisits>,
}

component!(DayBar);

impl DayBar {
    #[track_caller]
    pub fn new(day: DayVisits, readout: TooltipHandle<DayVisits>) -> Self {
        Self {
            key: Key::here(),
            day,
            trigger_id: String::new(),
            readout,
        }
    }

    pub fn trigger_id(mut self, trigger_id: impl Into<String>) -> Self {
        self.trigger_id = trigger_id.into();
        self
    }
}

impl RenderOnce for DayBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            day,
            trigger_id,
            readout,
            ..
        } = self;

        let pointer_type = use_hook(window, cx, || CopyValue::new(String::new()));
        let total = total_of(&day);
        let busiest = busiest_day_total();
        let bar_height = share_of(total, busiest);
        let label = readout_label_of(&day);
        let remember_pointer_type = {
            let pointer_type = pointer_type.clone();
            move |event: PointerEvent| {
                let kind = event.pointer_type();
                pointer_type.set(kind);
            }
        };
        let tap_trigger_id = trigger_id.clone();
        let open_on_tap = {
            let readout = readout.clone();
            move |_event: ClickEvent| {
                let is_tap = pointer_type.peek().as_str() == TOUCH;
                if !is_tap {
                    return;
                }
                readout.open(&tap_trigger_id);
            }
        };
        TooltipTrigger::new()
            .look(bar_trigger_look())
            .id(trigger_id)
            .handle(TooltipStore::from(readout))
            .payload(TooltipPayload::new(day))
            .delay(BAR_DELAY)
            .close_on_click(false)
            .plain(true)
            .on_pointer_down(remember_pointer_type)
            .on_click(open_on_tap)
            .aria_label(label)
            .child(
                div()
                    .look(Look::new().flex().w_full().flex_1().items_end())
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .flex()
                                    .w_full()
                                    .flex_col_reverse()
                                    .overflow_hidden()
                                    .rounded(px(3.0)),
                                Look::new().h(bar_height),
                            ]))
                            .children(SOURCES.iter().map(|source| {
                                div().id(source.label).look(cn([
                                    (source.color_look)(),
                                    segment_style_of(&day, total, source),
                                ]))
                            })),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .whitespace_nowrap()
                            .text_size(px(11.0)),
                    )
                    .child(day.day),
            )
    }
}
