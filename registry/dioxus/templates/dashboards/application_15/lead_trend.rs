use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::words::count_of;

use super::data::{NEW_LEADS, TREND_WEEKS};
use super::roving::roving_target_of;

const VIEW_WIDTH: f64 = 1000.0;

const PLOT_HEIGHT: f64 = 144.0;

const TOP_VALUE: f64 = 80.0;

const TICKS: [u32; 3] = [0, 40, 80];

const LAST_INDEX: usize = NEW_LEADS.len() - 1;

const LABEL_EVERY: usize = 3;

const PLOT_STYLE: &str = "height:144px";

const LINE: &str =
    "stroke-primary fill-none stroke-2 [stroke-linecap:round] [stroke-linejoin:round]";

const DOT: &str = "bg-primary ring-card absolute size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full ring-2 transition-[top] duration-150 ease-(--ease-out-strong)";

fn y_of(value: u32) -> f64 {
    let share = f64::from(value) / TOP_VALUE;
    let height = share * PLOT_HEIGHT;
    PLOT_HEIGHT - height
}

fn x_share_of(index: usize) -> f64 {
    let position = index as f64;
    let last = LAST_INDEX as f64;
    position / last
}

/// A length in pixels as React writes a number in a style: `0` alone, any other value with `px`.
fn px_of(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    format!("{value}px")
}

fn top_style_of(value: u32) -> String {
    let top = px_of(y_of(value));
    format!("top:{top}")
}

fn command_letter_of(index: usize) -> char {
    if index == 0 {
        return 'M';
    }
    'L'
}

fn command_of(index: usize, value: u32) -> String {
    let x = x_share_of(index) * VIEW_WIDTH;
    let y = y_of(value);
    let letter = command_letter_of(index);
    format!("{letter}{x:.1} {y:.1}")
}

fn line_path_of() -> String {
    let mut commands = Vec::new();
    for (index, value) in NEW_LEADS.iter().enumerate() {
        commands.push(command_of(index, *value));
    }
    commands.join(" ")
}

fn area_path_of(line_path: &str) -> String {
    format!("{line_path} L{VIEW_WIDTH} {PLOT_HEIGHT} L0 {PLOT_HEIGHT} Z")
}

fn is_labeled(index: usize) -> bool {
    let from_last = LAST_INDEX - index;
    from_last.is_multiple_of(LABEL_EVERY)
}

fn labeled_weeks() -> Vec<(usize, &'static str)> {
    let weeks = TREND_WEEKS.iter().copied().enumerate();
    let labeled = weeks.filter(|(index, _)| is_labeled(*index));
    labeled.collect()
}

fn label_style_of(index: usize) -> String {
    let percent = x_share_of(index) * 100.0;
    format!("left:{percent}%;transform:translateX(-{percent}%)")
}

fn guide_style_of(index: usize) -> String {
    let percent = x_share_of(index) * 100.0;
    format!("transform:translateX({percent}cqw)")
}

fn clamp_index(index: f64) -> usize {
    let last = LAST_INDEX as f64;
    let bounded = index.clamp(0.0, last);
    bounded as usize
}

fn week_label_of(index: usize) -> String {
    if index == LAST_INDEX {
        return String::from("This week");
    }
    let week = TREND_WEEKS[index];
    format!("Week of {week}")
}

fn change_of(index: usize) -> String {
    let Some(previous) = index.checked_sub(1) else {
        return String::from("the first week shown");
    };
    let before = f64::from(NEW_LEADS[previous]);
    let now = f64::from(NEW_LEADS[index]);
    let difference = now - before;
    let ratio = difference / before;
    let scaled = ratio * 100.0;
    let percent = scaled.round();
    if percent == 0.0 {
        return String::from("level with the week before");
    }
    if percent > 0.0 {
        return format!("up {percent}% on the week before");
    }
    let size = percent.abs();
    format!("down {size}% on the week before")
}

/// The week under the pointer, from the box of the plot.
async fn index_from(plot: Option<Rc<MountedData>>, client_x: f64) -> Option<usize> {
    let plot = plot?;
    let rect = plot.get_client_rect().await.ok()?;
    let offset = client_x - rect.origin.x;
    let ratio = offset / rect.size.width;
    let last = LAST_INDEX as f64;
    let scaled = ratio * last;
    let index = scaled.round();
    Some(clamp_index(index))
}

/// New leads week by week. The pointer or the arrow keys read a week; at rest it reads this week.
#[component]
pub fn LeadTrend() -> Element {
    let title_id = use_id();
    let mut reading = use_signal(|| None::<usize>);
    let plot = use_signal(|| None::<Rc<MountedData>>);
    let shown_index = reading().unwrap_or(LAST_INDEX);
    let value = NEW_LEADS[shown_index];
    let label = week_label_of(shown_index);
    let change = change_of(shown_index);
    let caption = format!("{label}, {change}");
    let new_leads = count_of(value as usize, "new lead", None);
    let week = TREND_WEEKS[shown_index];
    let spoken = format!("{week}, {new_leads}");
    let line_path = line_path_of();
    let area_path = area_path_of(&line_path);
    let view_box = format!("0 0 {VIEW_WIDTH} {PLOT_HEIGHT}");
    let guide_style = guide_style_of(shown_index);
    let dot_style = top_style_of(value);
    let mount = move |event: MountedEvent| {
        let mut plot = plot;
        plot.set(Some(event.data()));
    };
    let read_from_pointer = move |event: PointerEvent| {
        let client_x = event.client_coordinates().x;
        let mounted = plot.peek().clone();
        let mut reading = reading;
        spawn(async move {
            let index = index_from(mounted, client_x).await;
            let Some(index) = index else {
                return;
            };
            reading.set(Some(index));
        });
    };
    let read_from_keys = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key == "Escape" {
            reading.set(None);
            return;
        }
        let next = roving_target_of(&key, shown_index, NEW_LEADS.len());
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        reading.set(Some(next));
    };
    rsx! {
        section {
            "aria-labelledby": "{title_id}",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex flex-col gap-1",
                h2 { id: "{title_id}", class: "text-sm font-medium", "New leads" }
                p { class: "flex items-baseline gap-1.5",
                    MotionNumber {
                        value: f64::from(value),
                        class: "text-2xl leading-8 font-semibold",
                    }
                    span { class: "text-muted-foreground text-[13px]", "new leads" }
                }
                p { class: "text-muted-foreground text-xs", "{caption}" }
            }
            div { class: "grid grid-cols-[auto_minmax(0,1fr)] gap-x-2",
                div {
                    "aria-hidden": "true",
                    class: "relative w-6 shrink-0",
                    style: PLOT_STYLE,
                    for tick in TICKS {
                        span {
                            key: "{tick}",
                            class: "text-muted-foreground absolute right-0 -translate-y-1/2 text-[11px] tabular-nums",
                            style: top_style_of(tick),
                            "{tick}"
                        }
                    }
                }
                div {
                    role: "slider",
                    tabindex: "0",
                    "aria-label": "New leads by week. The arrow keys read each week",
                    "aria-orientation": "horizontal",
                    "aria-valuemin": "0",
                    "aria-valuemax": "{LAST_INDEX}",
                    "aria-valuenow": "{shown_index}",
                    "aria-valuetext": "{spoken}",
                    onmounted: mount,
                    onpointermove: read_from_pointer,
                    onpointerleave: move |_| reading.set(None),
                    onkeydown: read_from_keys,
                    onblur: move |_| reading.set(None),
                    class: "focus-visible:ring-ring/25 @container relative touch-pan-y rounded-md outline-none focus-visible:ring-[3px]",
                    style: PLOT_STYLE,
                    for tick in TICKS {
                        span {
                            key: "{tick}",
                            "aria-hidden": "true",
                            class: "hairline-t border-border pointer-events-none absolute inset-x-0",
                            style: top_style_of(tick),
                        }
                    }
                    svg {
                        "aria-hidden": "true",
                        "viewBox": "{view_box}",
                        "preserveAspectRatio": "none",
                        class: "pointer-events-none absolute inset-0 size-full overflow-visible",
                        path { "d": "{area_path}", class: "fill-primary/10" }
                        path {
                            "d": "{line_path}",
                            "vector-effect": "non-scaling-stroke",
                            class: LINE,
                        }
                    }
                    div {
                        "aria-hidden": "true",
                        class: "pointer-events-none absolute inset-y-0 left-0 w-0 transition-transform duration-150 ease-(--ease-out-strong)",
                        style: "{guide_style}",
                        span { class: "bg-foreground/15 absolute inset-y-0 w-px -translate-x-1/2" }
                        span { class: DOT, style: "{dot_style}" }
                    }
                }
                div { class: "col-start-2 row-start-2 mt-2 h-4",
                    div { "aria-hidden": "true", class: "relative",
                        for (index, week) in labeled_weeks() {
                            span {
                                key: "{week}",
                                class: "text-muted-foreground absolute top-0 text-[11px] whitespace-nowrap tabular-nums",
                                style: label_style_of(index),
                                "{week}"
                            }
                        }
                    }
                }
            }
        }
    }
}
