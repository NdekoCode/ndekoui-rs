//! The full calendar: a header with the period, the way to move through it
//! and the view switcher, then the chosen view, and the dialog that edits events.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::Button;

use super::agenda_view::AgendaView;
use super::calendar_dnd_context::CalendarDndProvider;
use super::calendar_header::CalendarHeader;
use super::calendar_time::{Moment, now};
use super::constants::{
    EVENT_COLORS, EVENT_GAP, EVENT_HEIGHT, SCROLL_AREA_HEIGHT, WEEK_CELLS_HEIGHT, all_views,
};
use super::day_events_panel::DayEventsPanel;
use super::day_view::DayView;
use super::event_dialog::EventDialog;
use super::month_view::MonthView;
use super::navigation::{period_key_of, shift_date};
use super::types::{CalendarEvent, CalendarView, EventColorOption};
use super::use_event_editor::{EventEditor, use_event_editor};
use super::use_event_list::EventList;
use super::utils::default_start_of;
use super::view_switcher::ViewSwitcher;
use super::week_view::WeekView;
use super::year_view::YearView;

const ROOT: &str = "@container bg-card hairline-ring ring-border flex w-full min-w-0 flex-col rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The calendar takes the height of its parent, as in an app shell.
const FILL_HEIGHT: &str = "h-full min-h-0";

/// A view that fills the calendar scrolls inside it, with no height cap of its own.
const FILL_SCROLL_HEIGHT: &str = "none";

const FILL_FRAME: &str = "flex min-h-0 flex-1 flex-col";

const FADE_FRAME: &str = "flex flex-col";

const NEW_EVENT: &str = "@max-md:w-8 @max-md:px-0";

/// The new period starts slightly faded rather than blank, so quick clicks never flash.
const FADED_STYLE: &str = "opacity:0.35";

const RECOVERING_STYLE: &str = "opacity:1;transition:opacity 0.16s cubic-bezier(0.23, 1, 0.32, 1)";

const TODAY_SHORTCUT: &str = "t";

/// Where the fade of a new period stands.
#[derive(Clone, Copy, PartialEq)]
enum FadeStep {
    Rest,
    Faded,
    Recovering,
}

fn fade_style_of(step: FadeStep) -> Option<&'static str> {
    match step {
        FadeStep::Rest => None,
        FadeStep::Faded => Some(FADED_STYLE),
        FadeStep::Recovering => Some(RECOVERING_STYLE),
    }
}

fn shortcut_view_of(key: &str) -> Option<CalendarView> {
    match key {
        "d" => Some(CalendarView::Day),
        "w" => Some(CalendarView::Week),
        "m" => Some(CalendarView::Month),
        "y" => Some(CalendarView::Year),
        "a" => Some(CalendarView::Agenda),
        _ => None,
    }
}

fn has_modifier_key(key_event: &ev::KeyboardEvent) -> bool {
    let modifiers = [
        key_event.meta_key(),
        key_event.ctrl_key(),
        key_event.alt_key(),
    ];
    modifiers.contains(&true)
}

fn first_view_of(initial_view: CalendarView, views: &[CalendarView]) -> CalendarView {
    if views.contains(&initial_view) {
        return initial_view;
    }
    views.first().copied().unwrap_or(initial_view)
}

fn root_class_of(fill_height: bool) -> String {
    if fill_height {
        return cn(&[ROOT, FILL_HEIGHT]);
    }
    ROOT.to_string()
}

fn scroll_height_of(fill_height: bool) -> &'static str {
    if fill_height {
        return FILL_SCROLL_HEIGHT;
    }
    SCROLL_AREA_HEIGHT
}

fn root_style_of(fill_height: bool) -> String {
    let scroll_height = scroll_height_of(fill_height);
    format!(
        "--event-height:{EVENT_HEIGHT}px;--event-gap:{EVENT_GAP}px;--week-cells-height:{WEEK_CELLS_HEIGHT}px;--calendar-scroll-height:{scroll_height}"
    )
}

fn direction_towards(target: Moment, from: Moment) -> i64 {
    let difference = target - from;
    difference.signum()
}

/// The new period or view replaces the old one in place, with a short fade and no sliding.
#[component]
fn ViewFade(
    #[prop(into)] change_key: Signal<String>,
    class: &'static str,
    children: Children,
) -> impl IntoView {
    let step = RwSignal::new(FadeStep::Rest);
    let previous_key = StoredValue::new(change_key.get_untracked());
    // Effects run after the page shows the new period.
    Effect::new(move |_| {
        let key = change_key.get();
        if previous_key.get_value() == key {
            return;
        }
        previous_key.set_value(key);
        step.set(FadeStep::Faded);
        // The faded look paints for one frame before it eases back.
        request_animation_frame(move || {
            request_animation_frame(move || step.set(FadeStep::Recovering));
        });
    });
    view! {
        <div class=class style=move || fade_style_of(step.get())>
            {children()}
        </div>
    }
}

/// Fills the calendar, each view scrolling inside, or grows and shrinks to the view.
#[component]
fn ViewFrame(
    fill_height: bool,
    #[prop(into)] change_key: Signal<String>,
    children: Children,
) -> impl IntoView {
    if fill_height {
        return view! {
            <ViewFade change_key=change_key class=FILL_FRAME>
                {children()}
            </ViewFade>
        }
        .into_any();
    }
    view! {
        <AnimatedSize class="m-0 rounded-b-xl" content_class="p-0">
            <ViewFade change_key=change_key class=FADE_FRAME>
                {children()}
            </ViewFade>
        </AnimatedSize>
    }
    .into_any()
}

/// With a day view the year opens the picked day; on its own it lists the picked day beside it.
fn year_pane(
    current_date: Signal<Moment>,
    events: Signal<Vec<CalendarEvent>>,
    can_open_day: bool,
    on_day_select: Callback<Moment>,
    on_month_select: Option<Callback<Moment>>,
    on_event_select: Callback<CalendarEvent>,
    on_event_create: Callback<Moment>,
) -> AnyView {
    if can_open_day {
        return view! {
            <div class="hairline-t border-border flex min-h-0 flex-1 flex-col">
                <YearView
                    current_date=current_date
                    events=events
                    on_day_select=on_day_select
                    on_month_select=on_month_select
                />
            </div>
        }
        .into_any();
    }
    view! {
        <div class="hairline-t border-border flex min-h-0 flex-1 flex-col @4xl:grid @4xl:grid-cols-[minmax(0,1fr)_18rem]">
            <YearView
                current_date=current_date
                events=events
                on_day_select=on_day_select
                on_month_select=on_month_select
                selected_day=Some(current_date)
            />
            <DayEventsPanel
                day=current_date
                events=events
                on_event_select=on_event_select
                on_event_create=on_event_create
                class="hairline-t border-border @4xl:hairline-l px-2 py-4 @4xl:border-t-0 @4xl:py-5"
            />
        </div>
    }
    .into_any()
}

/// The way the title moves when Today is picked: towards today, or not at
/// all when today is already in the period on screen.
fn today_direction_of(today: Moment, current_date: Moment, is_same_period: bool) -> i64 {
    if is_same_period {
        return 0;
    }
    direction_towards(today, current_date)
}

/// The day a new event from the header starts on: today when the period
/// on screen holds it, the current date otherwise.
fn anchor_day_of(today: Moment, current_date: Moment, is_today_in_view: bool) -> Moment {
    if is_today_in_view {
        return today;
    }
    current_date
}

fn is_same_period_of(first: Moment, second: Moment, view: CalendarView) -> bool {
    let first_key = period_key_of(first, view);
    let second_key = period_key_of(second, view);
    first_key == second_key
}

fn change_key_of(date: Moment, view: CalendarView) -> String {
    let period_key = period_key_of(date, view);
    format!("{}-{period_key}", view.name())
}

/// The plus button of the header. It keeps its label on a wide calendar only.
#[component]
fn NewEventButton(
    class: &'static str,
    #[prop(into)] on_click: Callback<ev::MouseEvent>,
) -> impl IntoView {
    view! {
        <Button class=cn(&[NEW_EVENT, class]) on_click=on_click>
            <PlusIcon />
            <span class="sr-only @md:not-sr-only">"New event"</span>
        </Button>
    }
}

/// What the views need from the calendar.
#[derive(Clone, Copy)]
struct ViewContext {
    current_date: Signal<Moment>,
    events: Signal<Vec<CalendarEvent>>,
    can_open_day: bool,
    fill_height: bool,
    open_day: Option<Callback<Moment>>,
    open_month: Option<Callback<Moment>>,
    select_day: Callback<Moment>,
    on_event_select: Callback<CalendarEvent>,
    on_event_create: Callback<Moment>,
}

fn view_of(calendar_view: CalendarView, context: ViewContext) -> AnyView {
    let ViewContext {
        current_date,
        events,
        can_open_day,
        fill_height,
        open_day,
        open_month,
        select_day,
        on_event_select,
        on_event_create,
    } = context;
    match calendar_view {
        CalendarView::Month => view! {
            <MonthView
                current_date=current_date
                events=events
                on_event_select=on_event_select
                on_event_create=on_event_create
                on_day_select=open_day
                fill_height=fill_height
            />
        }
        .into_any(),
        CalendarView::Week => view! {
            <WeekView
                current_date=current_date
                events=events
                on_event_select=on_event_select
                on_event_create=on_event_create
                on_day_select=open_day
            />
        }
        .into_any(),
        CalendarView::Day => view! {
            <DayView
                current_date=current_date
                events=events
                on_event_select=on_event_select
                on_event_create=on_event_create
            />
        }
        .into_any(),
        CalendarView::Year => year_pane(
            current_date,
            events,
            can_open_day,
            select_day,
            open_month,
            on_event_select,
            on_event_create,
        ),
        CalendarView::Agenda => view! {
            <AgendaView current_date=current_date events=events on_event_select=on_event_select />
        }
        .into_any(),
    }
}

/// A calendar of events in the views it is given: day, week, month, year
/// and agenda. Today, previous and next move through the periods, keys
/// switch the views, and a click on an event or a free slot opens the
/// dialog that edits it.
#[component]
pub fn EventCalendar(
    list: EventList,
    /// The views people can switch between, in this order. A single view hides the switcher.
    #[prop(default = all_views())]
    views: Vec<CalendarView>,
    /// The day the calendar shows, when the parent drives it, for example from a mini month.
    #[prop(optional, into)]
    date: Option<Signal<Moment>>,
    #[prop(optional, into)] on_date_change: Option<Callback<Moment>>,
    /// Fills the height of its parent, each view scrolling inside, as in an app shell.
    #[prop(optional)]
    fill_height: bool,
    /// An editor from `use_event_editor`, when something outside the calendar also opens the dialog.
    #[prop(optional)]
    editor: Option<EventEditor>,
    /// Named colours for the dialog, such as the calendars of an app.
    #[prop(default = EVENT_COLORS)]
    color_options: &'static [EventColorOption],
    #[prop(default = "Colour")] color_legend: &'static str,
    /// Placed before Today in the header.
    #[prop(optional, into)]
    header_start: Option<ViewFn>,
    #[prop(optional)] new_event_class: &'static str,
) -> impl IntoView {
    let own_editor = use_event_editor(list);
    let active_editor = editor.unwrap_or(own_editor);
    let own_date = RwSignal::new(now());
    let own_shown_date = Signal::from(own_date);
    let current_date = date.unwrap_or(own_shown_date);
    let calendar_view = RwSignal::new(first_view_of(CalendarView::Month, &views));
    let direction = RwSignal::new(0_i64);
    let can_open_day = views.contains(&CalendarView::Day);
    let can_open_month = views.contains(&CalendarView::Month);
    let has_switcher = views.len() > 1;
    let views = StoredValue::new(views);
    let change_date = move |next_date: Moment, next_direction: i64| {
        own_date.set(next_date);
        direction.set(next_direction);
        if let Some(on_date_change) = on_date_change {
            on_date_change.run(next_date);
        }
    };
    let change_view = Callback::new(move |next_view: CalendarView| {
        calendar_view.set(next_view);
        direction.set(0);
    });
    let navigate = move |step: i64| {
        let shown_date = current_date.get_untracked();
        let shown_view = calendar_view.get_untracked();
        let next_date = shift_date(shown_date, shown_view, step);
        change_date(next_date, step);
    };
    let go_to_today = move || {
        let today = now();
        let shown_date = current_date.get_untracked();
        let shown_view = calendar_view.get_untracked();
        let is_same_period = is_same_period_of(today, shown_date, shown_view);
        let next_direction = today_direction_of(today, shown_date, is_same_period);
        change_date(today, next_direction);
    };
    let select_day = Callback::new(move |day: Moment| {
        if can_open_day {
            calendar_view.set(CalendarView::Day);
        }
        change_date(day, 0);
    });
    let select_month = Callback::new(move |month: Moment| {
        calendar_view.set(CalendarView::Month);
        change_date(month, 0);
    });
    let create_from_header = move |_: ev::MouseEvent| {
        let today = now();
        let shown_date = current_date.get_untracked();
        let shown_view = calendar_view.get_untracked();
        let is_today_in_view = is_same_period_of(today, shown_date, shown_view);
        let anchor_day = anchor_day_of(today, shown_date, is_today_in_view);
        active_editor.open_new_event(default_start_of(anchor_day));
    };
    let handle_shortcut = move |key_event: ev::KeyboardEvent| {
        if key_event.default_prevented() {
            return;
        }
        if has_modifier_key(&key_event) {
            return;
        }
        // Keys typed in the dialog belong to the dialog.
        if active_editor.is_open.get_untracked() {
            return;
        }
        let key = key_event.key().to_lowercase();
        if key == TODAY_SHORTCUT {
            key_event.prevent_default();
            go_to_today();
            return;
        }
        let Some(next_view) = shortcut_view_of(&key) else {
            return;
        };
        if !views.with_value(|views| views.contains(&next_view)) {
            return;
        }
        key_event.prevent_default();
        change_view.run(next_view);
    };
    let context = ViewContext {
        current_date,
        events: list.events,
        can_open_day,
        fill_height,
        open_day: can_open_day.then_some(select_day),
        open_month: can_open_month.then_some(select_month),
        select_day,
        on_event_select: Callback::new(move |event: CalendarEvent| active_editor.open_event(event)),
        on_event_create: Callback::new(move |start: Moment| active_editor.open_new_event(start)),
    };
    let change_key =
        Signal::derive(move || change_key_of(current_date.get(), calendar_view.get()));
    let switcher = has_switcher.then(|| {
        view! { <ViewSwitcher views=views.get_value() value=calendar_view on_value_change=change_view /> }
    });
    view! {
        <div
            data-slot="event-calendar"
            on:keydown=handle_shortcut
            class=root_class_of(fill_height)
            style=root_style_of(fill_height)
        >
            <CalendarDndProvider>
                <CalendarHeader
                    view=calendar_view
                    date=current_date
                    direction=direction
                    nostrip:start=header_start
                    on_previous=move |_| navigate(-1)
                    on_next=move |_| navigate(1)
                    on_today=move |_| go_to_today()
                >
                    {switcher}
                    <NewEventButton class=new_event_class on_click=create_from_header />
                </CalendarHeader>
                <ViewFrame fill_height=fill_height change_key=change_key>
                    {move || view_of(calendar_view.get(), context)}
                </ViewFrame>
                <EventDialog
                    editor=active_editor
                    color_options=color_options
                    color_legend=color_legend
                />
            </CalendarDndProvider>
        </div>
    }
    .into_any()
}
