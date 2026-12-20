use std::collections::HashMap;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::hatch::hatch_of;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::letter_tile::{LetterTile, LetterTileSize};

use super::data::{
    CalendarEvent, DAYS, Day, DayId, EVENTS, HOURS, PersonId, TODAY, clock_of, person_of,
    time_range_of,
};
use super::find::{Busy, Slot, Suggestion, busy_bands_of};
use super::layout::{BlockBox, Place, Timed, box_of, box_style_of, places_of};
use super::session::{Booking, Search, SearchStatus, slot_line_of};

/// A block shorter than this only has room for its title.
const TWO_LINES_FROM_MINUTES: i32 = 45;

const BUSY_COLOR: &str = "var(--foreground)";

const BUSY_STRENGTH: f64 = 20.0;

/// The busy time of one day is shaded a little after the day before it.
const SHADE_STAGGER_MS: usize = 70;

/// The times offered land one after the other, the best first.
const LANDING_STAGGER: f64 = 0.08;

const GRID: &str =
    "grid grid-cols-[2.75rem_minmax(0,1fr)] @3xl:grid-cols-[2.75rem_repeat(5,minmax(0,1fr))]";

const BLOCK: &str = "relative flex h-full flex-col overflow-hidden rounded-[5px] py-0.5 ps-2.5 pe-1.5 text-[11px] leading-4";

const SOLID: &str = "bg-[color-mix(in_oklab,var(--person)_16%,var(--card))]";

const GHOST: &str = "hairline-border focus-visible:ring-ring/25 flex h-full w-full cursor-pointer items-start gap-1.5 overflow-hidden rounded-[5px] border-dashed px-1.5 py-0.5 text-start text-[11px] leading-4 font-medium tabular-nums outline-none transition-[background-color,border-color] duration-150 focus-visible:ring-[3px]";

const SETTLE: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

const SLOT_EXIT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

/// Motion's own ease, for a duration given without one.
const EASE_IN_OUT: CubicBezier = CubicBezier::new(0.42, 0.0, 0.58, 1.0);

const SLOT_FADE_EXIT: Transition = Transition::tween(0.12, EASE_IN_OUT);

const SLOT_LANDING: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(1.04),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.96),
        ..Target::NONE
    },
    transition: SETTLE,
    delay: 0.0,
    exit_transition: SLOT_EXIT,
    exit_delay: 0.0,
};

const SLOT_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SETTLE,
    delay: 0.0,
    exit_transition: SLOT_FADE_EXIT,
    exit_delay: 0.0,
};

/// `SLOT_BOOKED_TARGET`: motion's `scale: [1.04, 1]`, played once as a
/// time turns solid.
const SETTLE_KEYFRAMES: &str = r#"[{"transform":"scale(1.04)"},{"transform":"none"}]"#;

const SETTLE_TIMING: &str = r#"{"duration":300,"easing":"cubic-bezier(0.23, 1, 0.32, 1)"}"#;

fn ghost_tone_of(is_hot: bool) -> &'static str {
    if is_hot {
        return "border-primary bg-primary/[0.16] text-primary-ink";
    }
    "border-primary/50 bg-primary/[0.06] text-primary-ink"
}

fn slot_id_of(slot: &Slot) -> String {
    format!("{}-{}-{}", slot.day.value(), slot.start, slot.end)
}

/// What sits on top of the meetings of a day: a time that is offered, or
/// the meeting it became, with the box it takes.
#[derive(Clone, Debug, PartialEq)]
struct SlotItem {
    id: String,
    suggestion: Option<Suggestion>,
    booking: Option<Booking>,
    frame: BlockBox,
}

/// The places of a day's blocks, and the times that sit on its meetings.
#[derive(Clone, Debug, PartialEq)]
struct DayLayout {
    places: HashMap<String, Place>,
    slots: Vec<SlotItem>,
}

fn frame_of(slot: &Slot, id: &str, places: &HashMap<String, Place>) -> BlockBox {
    let place = places.get(id).copied();
    box_of(slot.start, slot.end, place)
}

fn offer_item_of(suggestion: &Suggestion, places: &HashMap<String, Place>) -> SlotItem {
    let id = slot_id_of(&suggestion.slot);
    let frame = frame_of(&suggestion.slot, &id, places);
    SlotItem {
        id,
        suggestion: Some(suggestion.clone()),
        booking: None,
        frame,
    }
}

fn booking_item_of(booking: &Booking, places: &HashMap<String, Place>) -> SlotItem {
    let id = slot_id_of(&booking.slot);
    let frame = frame_of(&booking.slot, &id, places);
    SlotItem {
        id,
        suggestion: None,
        booking: Some(booking.clone()),
        frame,
    }
}

/// The times are on the calendar only while they are offered.
fn offers_on(search: Option<&Search>, day: DayId) -> Vec<Suggestion> {
    let Some(search) = search else {
        return Vec::new();
    };
    if search.status != SearchStatus::Offering {
        return Vec::new();
    }
    let on_day = search
        .suggestions
        .iter()
        .filter(|suggestion| suggestion.slot.day == day);
    on_day.cloned().collect()
}

fn events_on(day: DayId) -> Vec<&'static CalendarEvent> {
    EVENTS.iter().filter(|event| event.day == day).collect()
}

fn event_timed_of(event: &&'static CalendarEvent) -> Timed {
    Timed {
        id: event.id.to_string(),
        start: event.start,
        end: event.end,
    }
}

fn slot_timed_of(slot: &Slot) -> Timed {
    Timed {
        id: slot_id_of(slot),
        start: slot.start,
        end: slot.end,
    }
}

fn day_layout_of(day: DayId, search: Option<&Search>, bookings: &[Booking]) -> DayLayout {
    let offers = offers_on(search, day);
    let day_bookings: Vec<&Booking> = bookings
        .iter()
        .filter(|booking| booking.slot.day == day)
        .collect();
    let events = events_on(day);
    let mut timed: Vec<Timed> = events.iter().map(event_timed_of).collect();
    timed.extend(
        offers
            .iter()
            .map(|suggestion| slot_timed_of(&suggestion.slot)),
    );
    timed.extend(
        day_bookings
            .iter()
            .map(|booking| slot_timed_of(&booking.slot)),
    );
    let places = places_of(&timed);
    let mut slots: Vec<SlotItem> = offers
        .iter()
        .map(|suggestion| offer_item_of(suggestion, &places))
        .collect();
    slots.extend(
        day_bookings
            .iter()
            .map(|booking| booking_item_of(booking, &places)),
    );
    DayLayout { places, slots }
}

fn is_asked_for(search: Option<&Search>, day: DayId) -> bool {
    let Some(search) = search else {
        return false;
    };
    search.request.days.contains(&day)
}

fn is_searching_in(search: Option<&Search>) -> bool {
    let Some(search) = search else {
        return false;
    };
    search.status != SearchStatus::Booked
}

/// The busy time the open question shades on this day.
fn bands_on(search: Option<&Search>, taken: &[Busy], day: DayId) -> Vec<Slot> {
    let Some(search) = search else {
        return Vec::new();
    };
    if !is_asked_for(Some(search), day) {
        return Vec::new();
    }
    busy_bands_of(taken, &search.request.attendees, day)
}

fn shade_delay_of(search: Option<&Search>, day: DayId) -> String {
    let asked_days = search.map(|current| current.request.days.as_slice());
    let position = asked_days.and_then(|days| days.iter().position(|asked| *asked == day));
    let order = position.unwrap_or_default();
    let delay = order * SHADE_STAGGER_MS;
    format!("{delay}ms")
}

/// While a question is open, the days it does not ask about step back.
fn dim_of(is_set_aside: bool) -> &'static str {
    if is_set_aside {
        return "opacity-40";
    }
    "opacity-100"
}

fn shade_of(is_shaded: bool) -> &'static str {
    if is_shaded {
        return "opacity-100";
    }
    "opacity-0"
}

fn event_visibility_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "opacity-100";
    }
    "pointer-events-none opacity-0"
}

/// A narrow page shows the picked day alone; a wide one shows the week.
fn day_visibility_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "block";
    }
    "hidden @3xl:block"
}

fn today_tone_of(is_today: bool) -> &'static str {
    if is_today {
        return "text-primary-ink";
    }
    "text-foreground"
}

/// The value of `aria-hidden` for a block that shows or not.
fn hidden_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "false";
    }
    "true"
}

fn landing_delay_of(suggestion: Option<&Suggestion>) -> f64 {
    let Some(suggestion) = suggestion else {
        return 0.0;
    };
    let order = suggestion.rank.saturating_sub(1);
    order as f64 * LANDING_STAGGER
}

/// A time lands from a slightly larger size, after the ones ranked above
/// it. Reduced motion keeps the fade only.
fn slot_presence_of(suggestion: Option<&Suggestion>, should_reduce_motion: bool) -> PresenceMotion {
    let delay = landing_delay_of(suggestion);
    if should_reduce_motion {
        return PresenceMotion { delay, ..SLOT_FADE };
    }
    PresenceMotion {
        delay,
        ..SLOT_LANDING
    }
}

fn ghost_label_of(suggestion: &Suggestion) -> String {
    let when = slot_line_of(&suggestion.slot);
    format!(
        "Book suggestion {}: {when}. {}",
        suggestion.rank, suggestion.reason
    )
}

fn event_style_of(event: &CalendarEvent, places: &HashMap<String, Place>) -> String {
    let place = places.get(event.id).copied();
    let frame = box_of(event.start, event.end, place);
    box_style_of(&frame)
}

fn band_style_of(band: Slot, delay: &str) -> String {
    let frame = box_of(band.start, band.end, None);
    let hatch = hatch_of(BUSY_COLOR, BUSY_STRENGTH);
    format!(
        "top:{};height:{};background-image:{hatch};transition-delay:{delay}",
        frame.top, frame.height
    )
}

fn band_at(bands: &[Slot], start: i32) -> Option<Slot> {
    let found = bands.iter().find(|band| band.start == start);
    found.copied()
}

fn kept_band_of(found: Option<Slot>, last: Option<&Slot>, first: Slot) -> Slot {
    if let Some(found) = found {
        return found;
    }
    let kept = last.copied();
    kept.unwrap_or(first)
}

fn item_by_id(items: &[SlotItem], id: &str) -> Option<SlotItem> {
    let found = items.iter().find(|item| item.id == id);
    found.cloned()
}

fn kept_item_of(found: Option<SlotItem>, last: Option<&SlotItem>, first: &SlotItem) -> SlotItem {
    if let Some(found) = found {
        return found;
    }
    let kept = last.unwrap_or(first);
    kept.clone()
}

/// `element.animate(keyframes, options)`, both written as JSON.
fn animate(element: &Element, keyframes: &str, options: &str) {
    let Ok(keyframes) = JSON::parse(keyframes) else {
        return;
    };
    let Ok(options) = JSON::parse(options) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(method) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = method.call2(element, &keyframes, &options);
}

/// Plays the settle on the block that holds the booked meeting.
fn settle(booked: NodeRef<Div>) {
    let Some(inner) = booked.get_untracked() else {
        return;
    };
    let Some(block) = inner.parent_element() else {
        return;
    };
    animate(&block, SETTLE_KEYFRAMES, SETTLE_TIMING);
}

#[component]
fn EventBlock(title: String, start: i32, end: i32, person: PersonId) -> impl IntoView {
    let owner = person_of(person);
    let color = series_color_of(owner.series);
    let style = format!("--person:{color}");
    let has_room_for_time = end - start >= TWO_LINES_FROM_MINUTES;
    let range = time_range_of(start, end);
    let time = move || {
        if has_room_for_time {
            return view! { <p class="truncate tabular-nums">{range.clone()}</p> }.into_any();
        }
        view! { <span class="sr-only">{range.clone()}</span> }.into_any()
    };

    view! {
        <div style=style class=cn(&[BLOCK, SOLID])>
            <span aria-hidden="true" class="absolute inset-y-0 start-0 w-[3px] bg-(--person)"></span>
            <p class="truncate font-medium">
                <span class="sr-only">{owner.short_name} ": "</span>
                {title}
            </p>
            {time}
        </div>
    }
}

/// A meeting booked here sits on the calendar of everyone in it: it shows
/// while one of them does.
#[component]
fn BookedBlock(
    booking: Booking,
    shown: Signal<Vec<PersonId>>,
    block_ref: NodeRef<Div>,
) -> impl IntoView {
    let attendees = booking.attendees.clone();
    let is_shown = Memo::new(move |_| {
        shown.with(|current| attendees.iter().any(|person| current.contains(person)))
    });
    let hidden = move || hidden_of(is_shown.get());
    let class = move || {
        let visibility = event_visibility_of(is_shown.get());
        cn(&["h-full transition-opacity duration-200", visibility])
    };

    view! {
        <div node_ref=block_ref aria-hidden=hidden class=class>
            <EventBlock
                title=booking.title
                start=booking.slot.start
                end=booking.slot.end
                person=PersonId::You
            />
        </div>
    }
}

#[component]
fn GhostButton(
    suggestion: Suggestion,
    hot: Signal<Option<usize>>,
    on_hover: Callback<Option<usize>>,
    on_book: Callback<usize>,
) -> impl IntoView {
    let rank = suggestion.rank;
    let label = ghost_label_of(&suggestion);
    let range = time_range_of(suggestion.slot.start, suggestion.slot.end);
    let class = move || {
        let is_hot = hot.get() == Some(rank);
        cn(&[GHOST, ghost_tone_of(is_hot)])
    };

    view! {
        <button
            type="button"
            data-ghost=rank.to_string()
            aria-label=label
            on:click=move |_| on_book.run(rank)
            on:pointerenter=move |_| on_hover.run(Some(rank))
            on:pointerleave=move |_| on_hover.run(None)
            on:focus=move |_: ev::FocusEvent| on_hover.run(Some(rank))
            on:blur=move |_: ev::FocusEvent| on_hover.run(None)
            class=class
        >
            <LetterTile initial=rank.to_string() size=LetterTileSize::Sm />
            <span class="min-w-0 truncate">{range}</span>
        </button>
    }
}

/// One element from the dashed offer to the solid meeting: only its look
/// changes when it is booked. It never gets shorter than its number,
/// however short the meeting asked for.
#[component]
fn SlotBlock(
    id: String,
    first: SlotItem,
    presence: PresenceRow,
    slots: Signal<Vec<SlotItem>>,
    shown: Signal<Vec<PersonId>>,
    hot: Signal<Option<usize>>,
    on_hover: Callback<Option<usize>>,
    on_book: Callback<usize>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    // A row keeps its first item: read it anew, and keep the last one, with
    // its box, once the time leaves.
    let item = Memo::new(move |last: Option<&SlotItem>| {
        let found = slots.with(|current| item_by_id(current, &id));
        kept_item_of(found, last, &first)
    });
    let suggestion = Memo::new(move |_| item.with(|current| current.suggestion.clone()));
    let booking = Memo::new(move |_| item.with(|current| current.booking.clone()));
    let is_booked = Memo::new(move |_| booking.with(Option::is_some));
    let motion = Signal::derive(move || {
        let reduce = should_reduce_motion.get();
        suggestion.with(|current| slot_presence_of(current.as_ref(), reduce))
    });
    let presence = use_row_presence(presence, motion);
    let booked_ref = NodeRef::<Div>::new();
    // Effects run after mount, and never on the server. A time that is
    // booked settles again from a slightly larger size as it turns solid,
    // once the page shows the meeting.
    Effect::new(move |was_booked: Option<bool>| {
        let is_now_booked = is_booked.get();
        let has_turned = was_booked == Some(false) && is_now_booked;
        let is_still = should_reduce_motion.get_untracked();
        if has_turned && !is_still {
            request_animation_frame(move || settle(booked_ref));
        }
        is_now_booked
    });
    let style = move || {
        let frame = item.with(|current| box_style_of(&current.frame));
        let look = presence.style();
        format!("{frame};{look}")
    };
    let ghost = move || {
        let current = suggestion.get()?;
        let button = view! {
            <GhostButton suggestion=current hot=hot on_hover=on_hover on_book=on_book />
        };
        Some(button)
    };
    let booked = move || {
        let current = booking.get()?;
        let block = view! { <BookedBlock booking=current shown=shown block_ref=booked_ref /> };
        Some(block)
    };

    view! {
        <div style=style class="absolute z-10 min-h-5 p-px" node_ref=presence.node()>
            {ghost}
            {booked}
        </div>
    }
}

#[component]
fn EventItem(
    event: &'static CalendarEvent,
    layout: Memo<DayLayout>,
    shown: Signal<Vec<PersonId>>,
) -> impl IntoView {
    let is_shown = Memo::new(move |_| shown.with(|current| current.contains(&event.person)));
    let hidden = move || hidden_of(is_shown.get());
    let style = move || layout.with(|current| event_style_of(event, &current.places));
    let class = move || {
        let visibility = event_visibility_of(is_shown.get());
        cn(&["absolute p-px transition-opacity duration-200", visibility])
    };

    view! {
        <li aria-hidden=hidden style=style class=class>
            <EventBlock
                title=event.title.to_string()
                start=event.start
                end=event.end
                person=event.person
            />
        </li>
    }
}

/// The busy time of one band, keyed by its start: it reads its end anew
/// while it stays.
#[component]
fn BandShade(
    first: Slot,
    bands: Memo<Vec<Slot>>,
    is_shaded: Signal<bool>,
    delay: Signal<String>,
) -> impl IntoView {
    let start = first.start;
    let band = Memo::new(move |last: Option<&Slot>| {
        let found = bands.with(|current| band_at(current, start));
        kept_band_of(found, last, first)
    });
    let style = move || {
        let current_delay = delay.get();
        band_style_of(band.get(), &current_delay)
    };
    let class = move || {
        let shade = shade_of(is_shaded.get());
        cn(&[
            "bg-background/45 pointer-events-none absolute inset-x-0 transition-opacity duration-300 starting:opacity-0",
            shade,
        ])
    };

    view! { <span aria-hidden="true" style=style class=class></span> }
}

#[component]
fn DayColumn(
    day: &'static Day,
    picked_day: Signal<DayId>,
    shown: Signal<Vec<PersonId>>,
    search: Signal<Option<Search>>,
    hot: Signal<Option<usize>>,
    bookings: Signal<Vec<Booking>>,
    taken: Signal<Vec<Busy>>,
    on_hover: Callback<Option<usize>>,
    on_book: Callback<usize>,
) -> impl IntoView {
    let day_id = day.id;
    let layout = Memo::new(move |_| {
        search
            .with(|current| bookings.with(|booked| day_layout_of(day_id, current.as_ref(), booked)))
    });
    let slots = Signal::derive(move || layout.with(|current| current.slots.clone()));
    let list = use_presence_list(slots, |item: &SlotItem| item.id.clone(), PresenceMode::Sync);
    let is_searching = Memo::new(move |_| search.with(|current| is_searching_in(current.as_ref())));
    let is_asked =
        Memo::new(move |_| search.with(|current| is_asked_for(current.as_ref(), day_id)));
    let is_shaded = Signal::derive(move || {
        let searching = is_searching.get();
        searching && is_asked.get()
    });
    let bands = Memo::new(move |_| {
        search.with(|current| taken.with(|busy| bands_on(current.as_ref(), busy, day_id)))
    });
    let shade_delay =
        Signal::derive(move || search.with(|current| shade_delay_of(current.as_ref(), day_id)));
    let section_label = format!("{} {}", day.name, day.date);
    let section_class = move || {
        let is_picked = picked_day.get() == day_id;
        cn(&[
            "hairline-l border-foreground/[0.07] relative h-[27rem] min-w-0",
            day_visibility_of(is_picked),
        ])
    };
    let dim_class = move || {
        let searching = is_searching.get();
        let is_set_aside = searching && !is_asked.get();
        cn(&[
            "absolute inset-0 transition-opacity duration-300",
            dim_of(is_set_aside),
        ])
    };
    let event_item = move |event: &'static CalendarEvent| {
        view! { <EventItem event=event layout=layout shown=shown /> }
    };

    view! {
        <section aria-label=section_label class=section_class>
            <div aria-hidden="true" class="absolute inset-0 flex flex-col">
                {HOURS
                    .iter()
                    .map(|_| view! { <span class="hairline-t border-foreground/[0.07] flex-1"></span> })
                    .collect_view()}
            </div>
            <div class=dim_class>
                <ul class="absolute inset-0">
                    {events_on(day_id).into_iter().map(event_item).collect_view()}
                </ul>
                <For each=move || bands.get() key=|band| band.start let:band>
                    <BandShade first=band bands=bands is_shaded=is_shaded delay=shade_delay />
                </For>
                <For each=move || list.rows() key=|row| row.key.clone() let:row>
                    <SlotBlock
                        id=row.key
                        first=row.item
                        presence=row.presence
                        slots=slots
                        shown=shown
                        hot=hot
                        on_hover=on_hover
                        on_book=on_book
                    />
                </For>
            </div>
        </section>
    }
}

fn day_heading(day: &'static Day) -> impl IntoView {
    let is_today = day.id == TODAY;
    let date_class = cn(&["font-medium tabular-nums", today_tone_of(is_today)]);
    view! {
        <p class="flex items-baseline gap-1.5 px-2 text-xs">
            <span class="text-muted-foreground">{day.label}</span>
            <span class=date_class>{day.date}</span>
        </p>
    }
}

fn hour_label(hour: &i32) -> impl IntoView {
    let minutes = hour * 60;
    view! {
        <span class="text-muted-foreground flex-1 pe-2 pt-1 text-end text-[11px] leading-none tabular-nums">
            {clock_of(minutes)}
        </span>
    }
}

/// The week of the three calendars, with the busy time the open question
/// shades and the times it offers. A key typed in the question box does
/// not lay the week out again: each day reads only what it shows.
#[component]
pub fn WeekCalendar(
    #[prop(into)] shown: Signal<Vec<PersonId>>,
    /// The day a narrow page shows.
    #[prop(into)]
    day: Signal<DayId>,
    #[prop(into)] search: Signal<Option<Search>>,
    #[prop(into)] hot: Signal<Option<usize>>,
    #[prop(into)] bookings: Signal<Vec<Booking>>,
    /// The busy time of every person, which the open question shades for
    /// those it asks about.
    #[prop(into)]
    taken: Signal<Vec<Busy>>,
    on_hover: Callback<Option<usize>>,
    on_book: Callback<usize>,
) -> impl IntoView {
    let header_class = cn(&[GRID, "hidden pb-2 @3xl:grid"]);
    let day_column = move |column_day: &'static Day| {
        view! {
            <DayColumn
                day=column_day
                picked_day=day
                shown=shown
                search=search
                hot=hot
                bookings=bookings
                taken=taken
                on_hover=on_hover
                on_book=on_book
            />
        }
    };

    view! {
        <div class="bg-card hairline-ring ring-border flex min-w-0 flex-col rounded-xl p-3 pt-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div aria-hidden="true" class=header_class>
                <span></span>
                {DAYS.iter().map(day_heading).collect_view()}
            </div>
            <div class=GRID>
                <div aria-hidden="true" class="flex h-[27rem] flex-col">
                    {HOURS.iter().map(hour_label).collect_view()}
                </div>
                {DAYS.iter().map(day_column).collect_view()}
            </div>
        </div>
    }
}
