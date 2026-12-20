use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, Presence, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::hatch::hatch_of;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::letter_tile::{LetterTile, LetterTileSize};

use super::data::{
    CalendarEvent, DAYS, DayId, EVENTS, HOURS, PersonId, TODAY, clock_of, day_of, person_of,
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

const BAND: &str = "bg-background/45 pointer-events-none absolute inset-x-0 transition-opacity duration-300 starting:opacity-0";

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

/// Where `SETTLE_SCRIPT` takes the presence mark of the block.
const MARK_SLOT: &str = "__MARK__";

/// `SLOT_BOOKED_TARGET`: motion's `scale: [1.04, 1]`, played once on the
/// block as its time turns solid.
const SETTLE_SCRIPT: &str = r#"
const mark = __MARK__;
document.querySelector(`[data-ndekoui-presence="${mark}"]`)?.animate(
  [{ transform: "scale(1.04)" }, { transform: "none" }],
  { duration: 300, easing: "cubic-bezier(0.23, 1, 0.32, 1)" },
);
"#;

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

/// A meeting booked here sits on the calendar of everyone in it: it shows
/// while one of them does.
fn is_booking_shown(item: &SlotItem, shown: &[PersonId]) -> bool {
    let Some(booking) = &item.booking else {
        return false;
    };
    booking
        .attendees
        .iter()
        .any(|person| shown.contains(person))
}

/// A time that is booked settles again from a slightly larger size as it
/// turns solid, once the page shows the meeting.
fn use_settle_on_booking(is_booked: bool, presence: Presence) {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut was_booked = use_hook(|| CopyValue::new(is_booked));
    // Effects run once the page has the render, and never on the server.
    let settle = use_reactive((&is_booked,), move |(booked,)| {
        let had_booking = *was_booked.peek();
        was_booked.set(booked);
        let has_turned = booked && !had_booking;
        let is_still = should_reduce_motion();
        if !has_turned || is_still {
            return;
        }
        let Some(mark) = presence.mark() else {
            return;
        };
        let quoted = format!("{mark:?}");
        let source = SETTLE_SCRIPT.replace(MARK_SLOT, &quoted);
        let _ = document::eval(&source);
    });
    use_effect(settle);
}

#[component]
fn EventBlock(#[props(into)] title: String, start: i32, end: i32, person: PersonId) -> Element {
    let owner = person_of(person);
    let color = series_color_of(owner.series);
    let style = format!("--person:{color}");
    let has_room_for_time = end - start >= TWO_LINES_FROM_MINUTES;
    let range = time_range_of(start, end);
    rsx! {
        div { style, class: cn(&[BLOCK, SOLID]),
            span {
                aria_hidden: "true",
                class: "absolute inset-y-0 start-0 w-[3px] bg-(--person)",
            }
            p { class: "truncate font-medium",
                span { class: "sr-only", "{owner.short_name}: " }
                "{title}"
            }
            if has_room_for_time {
                p { class: "truncate tabular-nums", "{range}" }
            } else {
                span { class: "sr-only", "{range}" }
            }
        }
    }
}

#[component]
fn BookedBlock(booking: Booking, is_shown: bool) -> Element {
    let class = cn(&[
        "h-full transition-opacity duration-200",
        event_visibility_of(is_shown),
    ]);
    let title = booking.title;
    let start = booking.slot.start;
    let end = booking.slot.end;
    rsx! {
        div { aria_hidden: hidden_of(is_shown), class,
            EventBlock {
                title,
                start,
                end,
                person: PersonId::You,
            }
        }
    }
}

#[component]
fn GhostButton(
    suggestion: Suggestion,
    is_hot: bool,
    on_hover: EventHandler<Option<usize>>,
    on_book: EventHandler<usize>,
) -> Element {
    let rank = suggestion.rank;
    let label = ghost_label_of(&suggestion);
    let range = time_range_of(suggestion.slot.start, suggestion.slot.end);
    let class = cn(&[GHOST, ghost_tone_of(is_hot)]);
    rsx! {
        button {
            r#type: "button",
            "data-ghost": "{rank}",
            aria_label: label,
            onclick: move |_| on_book.call(rank),
            onpointerenter: move |_| on_hover.call(Some(rank)),
            onpointerleave: move |_| on_hover.call(None),
            onfocus: move |_| on_hover.call(Some(rank)),
            onblur: move |_| on_hover.call(None),
            class,
            LetterTile { initial: rank.to_string(), size: LetterTileSize::Sm }
            span { class: "min-w-0 truncate", "{range}" }
        }
    }
}

/// One element from the dashed offer to the solid meeting: only its look
/// changes when it is booked. It never gets shorter than its number,
/// however short the meeting asked for.
#[component]
fn SlotBlock(
    item: SlotItem,
    presence: PresenceRow,
    is_booking_shown: bool,
    is_hot: bool,
    on_hover: EventHandler<Option<usize>>,
    on_book: EventHandler<usize>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = slot_presence_of(item.suggestion.as_ref(), should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let is_booked = item.booking.is_some();
    use_settle_on_booking(is_booked, presence);
    let frame = box_style_of(&item.frame);
    let look = presence.style();
    let style = format!("{frame};{look}");
    rsx! {
        div {
            style,
            class: "absolute z-10 min-h-5 p-px",
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if let Some(suggestion) = item.suggestion {
                GhostButton {
                    suggestion,
                    is_hot,
                    on_hover,
                    on_book,
                }
            }
            if let Some(booking) = item.booking {
                BookedBlock { booking, is_shown: is_booking_shown }
            }
        }
    }
}

fn is_hot_slot(item: &SlotItem, hot: Option<usize>) -> bool {
    let Some(suggestion) = &item.suggestion else {
        return false;
    };
    hot == Some(suggestion.rank)
}

#[component]
fn DayColumn(
    day: DayId,
    is_picked: bool,
    shown: Vec<PersonId>,
    #[props(!optional)] search: Option<Search>,
    #[props(!optional)] hot: Option<usize>,
    bookings: Vec<Booking>,
    taken: Vec<Busy>,
    on_hover: EventHandler<Option<usize>>,
    on_book: EventHandler<usize>,
) -> Element {
    let details = day_of(day);
    let layout = day_layout_of(day, search.as_ref(), &bookings);
    let list = use_presence_list(
        &layout.slots,
        |item: &SlotItem| item.id.clone(),
        PresenceMode::Sync,
    );
    let slot_rows: Vec<(String, SlotItem, PresenceRow, bool, bool)> = list
        .rows()
        .into_iter()
        .map(|row| {
            let is_shown = is_booking_shown(&row.item, &shown);
            let is_hot = is_hot_slot(&row.item, hot);
            (row.key, row.item, row.presence, is_shown, is_hot)
        })
        .collect();
    let event_rows: Vec<(&'static CalendarEvent, bool, String)> = events_on(day)
        .into_iter()
        .map(|event| {
            let is_shown = shown.contains(&event.person);
            let style = event_style_of(event, &layout.places);
            (event, is_shown, style)
        })
        .collect();
    let is_searching = is_searching_in(search.as_ref());
    let is_asked = is_asked_for(search.as_ref(), day);
    let is_set_aside = is_searching && !is_asked;
    let is_shaded = is_searching && is_asked;
    let bands = bands_on(search.as_ref(), &taken, day);
    let shade_delay = shade_delay_of(search.as_ref(), day);
    let band_class = cn(&[BAND, shade_of(is_shaded)]);
    let section_class = cn(&[
        "hairline-l border-foreground/[0.07] relative h-[27rem] min-w-0",
        day_visibility_of(is_picked),
    ]);
    let dim_class = cn(&[
        "absolute inset-0 transition-opacity duration-300",
        dim_of(is_set_aside),
    ]);
    rsx! {
        section { aria_label: "{details.name} {details.date}", class: section_class,
            div { aria_hidden: "true", class: "absolute inset-0 flex flex-col",
                for hour in HOURS {
                    span {
                        key: "{hour}",
                        class: "hairline-t border-foreground/[0.07] flex-1",
                    }
                }
            }
            div { class: dim_class,
                ul { class: "absolute inset-0",
                    for (event, is_shown, style) in event_rows {
                        li {
                            key: "{event.id}",
                            aria_hidden: hidden_of(is_shown),
                            style,
                            class: cn(
                                &["absolute p-px transition-opacity duration-200", event_visibility_of(is_shown)],
                            ),
                            EventBlock {
                                title: event.title,
                                start: event.start,
                                end: event.end,
                                person: event.person,
                            }
                        }
                    }
                }
                for band in bands {
                    span {
                        key: "{band.start}",
                        aria_hidden: "true",
                        style: band_style_of(band, &shade_delay),
                        class: band_class.clone(),
                    }
                }
                for (key, item, presence, is_shown, is_hot) in slot_rows {
                    SlotBlock {
                        key: "{key}",
                        item,
                        presence,
                        is_booking_shown: is_shown,
                        is_hot,
                        on_hover,
                        on_book,
                    }
                }
            }
        }
    }
}

/// The week of the three calendars, with the busy time the open question
/// shades and the times it offers. A key typed in the question box does
/// not lay the week out again: its props stay the same.
#[component]
pub fn WeekCalendar(
    shown: Vec<PersonId>,
    /// The day a narrow page shows.
    day: DayId,
    #[props(!optional)] search: Option<Search>,
    #[props(!optional)] hot: Option<usize>,
    bookings: Vec<Booking>,
    /// The busy time of every person, which the open question shades for
    /// those it asks about.
    taken: Vec<Busy>,
    on_hover: EventHandler<Option<usize>>,
    on_book: EventHandler<usize>,
) -> Element {
    let header_class = cn(&[GRID, "hidden pb-2 @3xl:grid"]);
    rsx! {
        div { class: "bg-card hairline-ring ring-border flex min-w-0 flex-col rounded-xl p-3 pt-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { aria_hidden: "true", class: header_class,
                span {}
                for heading in DAYS.iter() {
                    p {
                        key: "{heading.label}",
                        class: "flex items-baseline gap-1.5 px-2 text-xs",
                        span { class: "text-muted-foreground", "{heading.label}" }
                        span { class: cn(&["font-medium tabular-nums", today_tone_of(heading.id == TODAY)]),
                            "{heading.date}"
                        }
                    }
                }
            }
            div { class: GRID,
                div { aria_hidden: "true", class: "flex h-[27rem] flex-col",
                    for hour in HOURS {
                        span {
                            key: "{hour}",
                            class: "text-muted-foreground flex-1 pe-2 pt-1 text-end text-[11px] leading-none tabular-nums",
                            {clock_of(hour * 60)}
                        }
                    }
                }
                for column in DAYS.iter() {
                    DayColumn {
                        key: "{column.label}",
                        day: column.id,
                        is_picked: column.id == day,
                        shown: shown.clone(),
                        search: search.clone(),
                        hot,
                        bookings: bookings.clone(),
                        taken: taken.clone(),
                        on_hover,
                        on_book,
                    }
                }
            }
        }
    }
}
