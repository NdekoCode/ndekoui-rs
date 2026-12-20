use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;

use super::data::{DayEvent, EventKind, STRIP, StripDay, events_of_day, kind_word_of};
use super::roving::roving_target_of;

const KINDS: [EventKind; 3] = [EventKind::Call, EventKind::Demo, EventKind::Deadline];

const MAX_DOTS: usize = 3;

const DAY_CELL: &str = "focus-visible:ring-ring/25 flex h-16 cursor-pointer flex-col items-center justify-center gap-1 rounded-lg transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] active:scale-[0.97]";

const DAY_NUMBER: &str = "inline-flex size-6 items-center justify-center rounded-full text-[13px] font-medium tabular-nums";

fn kind_dot_of(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Call => "bg-info",
        EventKind::Demo => "bg-primary",
        EventKind::Deadline => "bg-warning",
    }
}

fn is_weekend_day(day: &StripDay) -> bool {
    let is_saturday = day.weekday == "Sat";
    let is_sunday = day.weekday == "Sun";
    is_saturday || is_sunday
}

fn selected_class_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.04]"
}

fn weekday_tone_of(is_weekend: bool) -> &'static str {
    if is_weekend {
        return "text-muted-foreground/60";
    }
    "text-muted-foreground"
}

fn today_class_of(is_today: bool) -> &'static str {
    if is_today {
        return "bg-primary text-primary-foreground";
    }
    ""
}

fn tab_index_of(index: usize, owner: usize) -> i32 {
    if index == owner {
        return 0;
    }
    -1
}

/// The day that holds the one tab stop of the strip: the focused one, else the selected one,
/// else today.
fn owner_of(focus_index: Option<usize>, day_index: Option<usize>) -> usize {
    if let Some(index) = focus_index {
        return index;
    }
    day_index.unwrap_or(0)
}

fn dot_of(event: &'static DayEvent) -> impl IntoView {
    let class = cn(&["size-1.5 rounded-full", kind_dot_of(event.kind)]);
    view! { <span class=class></span> }
}

/// One day of the strip: its weekday, its date and a dot for each of its first events.
#[component]
fn DayCell(
    day: &'static StripDay,
    #[prop(into)] is_selected: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    #[prop(into)] tab_index: Signal<i32>,
    on_select: Callback<usize>,
    on_focus_day: Callback<usize>,
) -> impl IntoView {
    let index = day.index;
    let events = events_of_day(index);
    let is_today = index == 0;
    let is_weekend = is_weekend_day(day);
    let event_count = count_of(events.len(), "event", None);
    let spoken = format!("{}, {event_count}", day.spoken);
    let first_events = events.into_iter().take(MAX_DOTS);
    let dots = first_events.map(dot_of).collect_view();
    let weekday_class = cn(&["text-xs", weekday_tone_of(is_weekend)]);
    let number_class = cn(&[DAY_NUMBER, today_class_of(is_today)]);
    let select = move |_: ev::MouseEvent| on_select.run(index);
    let focus_day = move |_: ev::FocusEvent| on_focus_day.run(index);
    let classes = move || {
        let selected = selected_class_of(is_selected.get());
        let pressed = pressed_quiet_of(is_pressed.get());
        cn(&[DAY_CELL, selected, pressed])
    };
    view! {
        <button
            type="button"
            data-day=index.to_string()
            aria-label=spoken
            aria-pressed=move || is_selected.get().to_string()
            tabindex=move || tab_index.get()
            on:click=select
            on:focus=focus_day
            class=classes
        >
            <span class=weekday_class>{day.weekday}</span>
            <span class=number_class>{day.day_of_month}</span>
            <span aria-hidden="true" class="flex h-1.5 items-center gap-0.5">
                {dots}
            </span>
        </button>
    }
}

fn agenda_line(event: &'static DayEvent) -> impl IntoView {
    let dot_class = cn(&["size-1.5 shrink-0 rounded-full", kind_dot_of(event.kind)]);
    view! {
        <p class="flex items-center gap-2 text-[13px]">
            <span aria-hidden="true" class=dot_class></span>
            <span class="text-muted-foreground w-11 shrink-0 text-xs tabular-nums">
                {event.time}
            </span>
            <span class="min-w-0 flex-1 truncate">{event.title}</span>
            <span class="text-muted-foreground hidden shrink-0 text-xs @md/page:block">
                {kind_word_of(event.kind)}
            </span>
        </p>
    }
}

/// What the selected day holds, drawn again for each day so it fades in, as React's
/// `key={dayIndex}` does.
fn agenda_of(day_index: Option<usize>) -> AnyView {
    let Some(index) = day_index else {
        return view! {
            <p class="text-muted-foreground px-1 py-2 text-xs">
                "Select a day to see what is planned"
            </p>
        }
        .into_any();
    };
    let day = &STRIP[index];
    let events = events_of_day(index);
    let has_events = !events.is_empty();
    let empty = (!has_events).then(|| {
        view! { <p class="text-muted-foreground text-xs">"Nothing planned"</p> }
    });
    view! {
        <div class="flex flex-col gap-1.5 px-1 py-2 transition-opacity duration-300 starting:opacity-0">
            <p class="text-xs font-medium">{day.spoken.clone()}</p>
            {empty}
            <For each=move || events.clone() key=|event| event.id let:event>
                {agenda_line(event)}
            </For>
        </div>
    }
    .into_any()
}

fn legend_item(kind: EventKind) -> impl IntoView {
    let class = cn(&["size-1.5 rounded-full", kind_dot_of(kind)]);
    view! {
        <li class="flex items-center gap-1.5">
            <span aria-hidden="true" class=class></span>
            {kind_word_of(kind)}
        </li>
    }
}

fn focus_day_in(group: NodeRef<Div>, index: usize) {
    let Some(group) = group.get_untracked() else {
        return;
    };
    let selector = format!("[data-day=\"{index}\"]");
    let Ok(Some(found)) = group.query_selector(&selector) else {
        return;
    };
    let Ok(element) = found.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = element.focus();
}

/// The next fourteen days with a dot per event, and the agenda of the day selected. The arrow
/// keys walk the days.
#[component]
pub fn DayStrip(
    #[prop(into)] day_index: Signal<Option<usize>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_select: Callback<usize>,
) -> impl IntoView {
    let title_id = use_id();
    let heading_id = title_id.clone();
    let group_ref = NodeRef::<Div>::new();
    let focus_index = RwSignal::new(None::<usize>);
    let shown_index = Memo::new(move |_| day_index.get());
    let owner = Memo::new(move |_| owner_of(focus_index.get(), shown_index.get()));
    let walk = move |event: ev::KeyboardEvent| {
        let Some(target) = event.target() else {
            return;
        };
        let Ok(target) = target.dyn_into::<HtmlElement>() else {
            return;
        };
        let Some(day) = target.get_attribute("data-day") else {
            return;
        };
        let Ok(current) = day.parse::<usize>() else {
            return;
        };
        let key = event.key();
        let Some(next) = roving_target_of(&key, current, STRIP.len()) else {
            return;
        };
        if next == current {
            return;
        }
        event.prevent_default();
        focus_day_in(group_ref, next);
    };
    let focus_day = Callback::new(move |index: usize| focus_index.set(Some(index)));
    let cell_of = move |day: &'static StripDay| {
        let index = day.index;
        let press = format!("day-{index}");
        let is_selected = Signal::derive(move || shown_index.get() == Some(index));
        let is_pressed = Signal::derive(move || pressed.get() == Some(press.as_str()));
        let tab_index = Signal::derive(move || tab_index_of(index, owner.get()));
        view! {
            <DayCell
                day=day
                is_selected=is_selected
                is_pressed=is_pressed
                tab_index=tab_index
                on_select=on_select
                on_focus_day=focus_day
            />
        }
    };
    let cells = move || STRIP.iter().map(cell_of).collect_view();
    let legend = KINDS.into_iter().map(legend_item).collect_view();
    let agenda = move || agenda_of(shown_index.get());

    view! {
        <section
            data-section="calendar"
            aria-labelledby=title_id
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex scroll-mt-4 flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex flex-wrap items-center gap-x-4 gap-y-1">
                <h2 id=heading_id class="mr-auto text-sm font-medium">
                    "Next 14 days"
                </h2>
                <ul class="text-muted-foreground flex items-center gap-3 text-xs">{legend}</ul>
            </header>
            <div
                node_ref=group_ref
                role="group"
                aria-label="Days. The arrow keys move between them"
                on:keydown=walk
                class="grid grid-cols-7 gap-1 @2xl/page:grid-cols-[repeat(14,minmax(0,1fr))]"
            >
                {cells}
            </div>
            <AnimatedSize>{agenda}</AnimatedSize>
        </section>
    }
}
