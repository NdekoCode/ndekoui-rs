use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::use_id;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::words::count_of;

use super::data::{NEW_LEADS, TREND_WEEKS};
use super::roving::roving_target_of;

const VIEW_WIDTH: f64 = 1000.0;

const PLOT_HEIGHT: f64 = 144.0;

/// `0 0 VIEW_WIDTH PLOT_HEIGHT`.
const VIEW_BOX: &str = "0 0 1000 144";

/// `{ height: PLOT_HEIGHT }`.
const PLOT_STYLE: &str = "height:144px";

const TOP_VALUE: f64 = 80.0;

const TICKS: [u32; 3] = [0, 40, 80];

const LAST_INDEX: usize = NEW_LEADS.len() - 1;

const LABEL_EVERY: usize = 3;

const LINE: &str =
    "stroke-primary fill-none stroke-2 [stroke-linecap:round] [stroke-linejoin:round]";

const DOT: &str = "bg-primary ring-card absolute size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full ring-2 transition-[top] duration-150 ease-(--ease-out-strong)";

/// `Math.round`, which rounds halves up.
fn js_round(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

/// What React writes for a number of pixels in a style: `0`, or the number with `px`.
fn px_of(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    format!("{value}px")
}

fn y_of(value: f64) -> f64 {
    let share = value / TOP_VALUE;
    PLOT_HEIGHT - share * PLOT_HEIGHT
}

fn x_share_of(index: usize) -> f64 {
    let position = index as f64;
    let last = LAST_INDEX as f64;
    position / last
}

fn command_letter_of(index: usize) -> &'static str {
    if index == 0 {
        return "M";
    }
    "L"
}

fn command_of(index: usize, value: u32) -> String {
    let share = x_share_of(index);
    let x = share * VIEW_WIDTH;
    let y = y_of(f64::from(value));
    let letter = command_letter_of(index);
    format!("{letter}{x:.1} {y:.1}")
}

fn line_path_of() -> String {
    let commands: Vec<String> = NEW_LEADS
        .iter()
        .enumerate()
        .map(|(index, value)| command_of(index, *value))
        .collect();
    commands.join(" ")
}

fn area_path_of(line_path: &str) -> String {
    format!("{line_path} L{VIEW_WIDTH} {PLOT_HEIGHT} L0 {PLOT_HEIGHT} Z")
}

fn is_labeled(index: usize) -> bool {
    let from_last = LAST_INDEX - index;
    from_last.is_multiple_of(LABEL_EVERY)
}

fn clamp_index(index: f64) -> usize {
    let at_least_first = index.max(0.0);
    let last = LAST_INDEX as f64;
    let bounded = at_least_first.min(last);
    bounded as usize
}

fn week_label_of(index: usize) -> String {
    if index == LAST_INDEX {
        return String::from("This week");
    }
    format!("Week of {}", TREND_WEEKS[index])
}

fn change_of(index: usize) -> String {
    let Some(previous) = index.checked_sub(1) else {
        return String::from("the first week shown");
    };
    let before = f64::from(NEW_LEADS[previous]);
    let current = f64::from(NEW_LEADS[index]);
    let difference = current - before;
    let ratio = difference / before;
    let percent = js_round(ratio * 100.0) as i64;
    if percent == 0 {
        return String::from("level with the week before");
    }
    if percent > 0 {
        return format!("up {percent}% on the week before");
    }
    let size = percent.abs();
    format!("down {size}% on the week before")
}

fn tick_label(tick: u32) -> impl IntoView {
    let y = y_of(f64::from(tick));
    let top = px_of(y);
    let style = format!("top:{top}");
    view! {
        <span
            class="text-muted-foreground absolute right-0 -translate-y-1/2 text-[11px] tabular-nums"
            style=style
        >
            {tick}
        </span>
    }
}

fn grid_line(tick: u32) -> impl IntoView {
    let y = y_of(f64::from(tick));
    let top = px_of(y);
    let style = format!("top:{top}");
    view! {
        <span
            aria-hidden="true"
            class="hairline-t border-border pointer-events-none absolute inset-x-0"
            style=style
        ></span>
    }
}

fn week_label(index: usize) -> impl IntoView {
    let percent = x_share_of(index) * 100.0;
    let style = format!("left:{percent}%;transform:translateX(-{percent}%)");
    view! {
        <span
            class="text-muted-foreground absolute top-0 text-[11px] whitespace-nowrap tabular-nums"
            style=style
        >
            {TREND_WEEKS[index]}
        </span>
    }
}

/// The ratio of the pointer across the element the handler sits on.
fn pointer_ratio_of(event: &ev::PointerEvent) -> Option<f64> {
    let target = event.current_target()?;
    let element = target.dyn_into::<Element>().ok()?;
    let rect = element.get_bounding_client_rect();
    let offset = f64::from(event.client_x()) - rect.left();
    Some(offset / rect.width())
}

/// The new leads of the last twelve weeks as a line. The pointer or the arrow keys read one
/// week; at rest it reads this week.
#[component]
pub fn LeadTrend() -> impl IntoView {
    let title_id = use_id();
    let heading_id = title_id.clone();
    let reading = RwSignal::new(None::<usize>);
    let shown_index = Memo::new(move |_| reading.get().unwrap_or(LAST_INDEX));
    let value = Signal::derive(move || {
        let index = shown_index.get();
        f64::from(NEW_LEADS[index])
    });
    let caption = move || {
        let index = shown_index.get();
        let label = week_label_of(index);
        let change = change_of(index);
        format!("{label}, {change}")
    };
    let spoken = move || {
        let index = shown_index.get();
        let leads = NEW_LEADS[index] as usize;
        let count = count_of(leads, "new lead", None);
        format!("{}, {count}", TREND_WEEKS[index])
    };
    let guide_style = move || {
        let share = x_share_of(shown_index.get());
        let percent = share * 100.0;
        format!("transform:translateX({percent}cqw)")
    };
    let dot_style = move || {
        let y = y_of(value.get());
        let top = px_of(y);
        format!("top:{top}")
    };
    let read_from_pointer = move |event: ev::PointerEvent| {
        let Some(ratio) = pointer_ratio_of(&event) else {
            return;
        };
        let last = LAST_INDEX as f64;
        let index = js_round(ratio * last);
        reading.set(Some(clamp_index(index)));
    };
    let read_from_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            reading.set(None);
            return;
        }
        let current = shown_index.get_untracked();
        let next = roving_target_of(&key, current, NEW_LEADS.len());
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        reading.set(Some(next));
    };
    let stop_on_leave = move |_: ev::PointerEvent| reading.set(None);
    let stop_on_blur = move |_: ev::FocusEvent| reading.set(None);
    let line_path = line_path_of();
    let area_path = area_path_of(&line_path);
    let tick_labels = TICKS.into_iter().map(tick_label).collect_view();
    let grid_lines = TICKS.into_iter().map(grid_line).collect_view();
    let labeled = (0..NEW_LEADS.len()).filter(|index| is_labeled(*index));
    let week_labels = labeled.map(week_label).collect_view();

    view! {
        <section
            aria-labelledby=title_id
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex flex-col gap-1">
                <h2 id=heading_id class="text-sm font-medium">
                    "New leads"
                </h2>
                <p class="flex items-baseline gap-1.5">
                    <MotionNumber value=value class="text-2xl leading-8 font-semibold" />
                    <span class="text-muted-foreground text-[13px]">"new leads"</span>
                </p>
                <p class="text-muted-foreground text-xs">{caption}</p>
            </header>
            <div class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-2">
                <div aria-hidden="true" class="relative w-6 shrink-0" style=PLOT_STYLE>
                    {tick_labels}
                </div>
                <div
                    role="slider"
                    tabindex="0"
                    aria-label="New leads by week. The arrow keys read each week"
                    aria-orientation="horizontal"
                    aria-valuemin="0"
                    aria-valuemax=LAST_INDEX.to_string()
                    aria-valuenow=move || shown_index.get().to_string()
                    aria-valuetext=spoken
                    on:pointermove=read_from_pointer
                    on:pointerleave=stop_on_leave
                    on:keydown=read_from_keys
                    on:blur=stop_on_blur
                    class="focus-visible:ring-ring/25 @container relative touch-pan-y rounded-md outline-none focus-visible:ring-[3px]"
                    style=PLOT_STYLE
                >
                    {grid_lines}
                    <svg
                        aria-hidden="true"
                        viewBox=VIEW_BOX
                        preserveAspectRatio="none"
                        class="pointer-events-none absolute inset-0 size-full overflow-visible"
                    >
                        <path d=area_path class="fill-primary/10" />
                        <path d=line_path vector-effect="non-scaling-stroke" class=LINE />
                    </svg>
                    <div
                        aria-hidden="true"
                        class="pointer-events-none absolute inset-y-0 left-0 w-0 transition-transform duration-150 ease-(--ease-out-strong)"
                        style=guide_style
                    >
                        <span class="bg-foreground/15 absolute inset-y-0 w-px -translate-x-1/2"></span>
                        <span class=DOT style=dot_style></span>
                    </div>
                </div>
                <div class="col-start-2 row-start-2 mt-2 h-4">
                    <div aria-hidden="true" class="relative">
                        {week_labels}
                    </div>
                </div>
            </div>
        </section>
    }
}
