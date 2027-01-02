use std::collections::HashMap;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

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

const TWO_LINES_FROM_MINUTES: i32 = 45;

const BUSY_STRENGTH: f64 = 20.0;

const SHADE_STAGGER_MS: u64 = 70;

const LANDING_STAGGER: f64 = 0.08;

fn grid_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Rem(2.75), Track::Fr(1.0)])
        .at_container(px(768.0), |look| {
            look.grid_columns(&[
                Track::Rem(2.75),
                Track::Fr(1.0),
                Track::Fr(1.0),
                Track::Fr(1.0),
                Track::Fr(1.0),
                Track::Fr(1.0),
            ])
        })
}

fn block_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_full()
        .flex_col()
        .overflow_hidden()
        .rounded(px(5.0))
        .py_0p5()
        .pl_2p5()
        .pr_1p5()
        .text_size(px(11.0))
        .line_height(rems(1.0))
}

fn solid_look() -> Look {
    Look::new().using(|look, vars| look.bg(mix(vars.color("person"), theme().card, 0.16)))
}

fn ghost_look() -> Look {
    Look::new()
        .hairline_border()
        .flex()
        .h_full()
        .w_full()
        .cursor_pointer()
        .items_start()
        .gap_1p5()
        .overflow_hidden()
        .rounded(px(5.0))
        .border_dashed()
        .px_1p5()
        .py_0p5()
        .text_left()
        .text_size(px(11.0))
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn band_look() -> Look {
    Look::new()
        .bg(theme().background.opacity(0.45))
        .pointer_events_none()
        .absolute()
        .left_0()
        .right_0()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

const SETTLE: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

const SLOT_EXIT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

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

fn ghost_tone_of(is_hot: bool) -> Look {
    if is_hot {
        return Look::new()
            .border_color(theme().primary)
            .bg(theme().primary.opacity(0.16))
            .text_color(theme().primary_ink);
    }
    Look::new()
        .border_color(theme().primary.opacity(0.5))
        .bg(theme().primary.opacity(0.06))
        .text_color(theme().primary_ink)
}

fn slot_id_of(slot: &Slot) -> String {
    format!("{}-{}-{}", slot.day.value(), slot.start, slot.end)
}

#[derive(Clone, Debug, PartialEq)]
struct SlotItem {
    id: String,
    suggestion: Option<Suggestion>,
    booking: Option<Booking>,
    frame: BlockBox,
}

#[derive(Clone)]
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

fn bands_on(search: Option<&Search>, taken: &[Busy], day: DayId) -> Vec<Slot> {
    let Some(search) = search else {
        return Vec::new();
    };
    if !is_asked_for(Some(search), day) {
        return Vec::new();
    }
    busy_bands_of(taken, &search.request.attendees, day)
}

fn shade_delay_of(search: Option<&Search>, day: DayId) -> u64 {
    let asked_days = search.map(|current| current.request.days.as_slice());
    let position = asked_days.and_then(|days| days.iter().position(|asked| *asked == day));
    let order = position.unwrap_or_default();
    order as u64 * SHADE_STAGGER_MS
}

fn dim_of(is_set_aside: bool) -> Look {
    if is_set_aside {
        return Look::new().opacity(0.4);
    }
    Look::new().opacity(1.0)
}

fn shade_of(is_shaded: bool) -> Look {
    if is_shaded {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn event_visibility_of(is_shown: bool) -> Look {
    if is_shown {
        return Look::new().opacity(1.0);
    }
    Look::new().pointer_events_none().opacity(0.0)
}

fn day_visibility_of(is_picked: bool) -> Look {
    if is_picked {
        return Look::new().block();
    }
    Look::new()
        .hidden()
        .at_container(px(768.0), |look| look.block())
}

fn today_tone_of(is_today: bool) -> Look {
    if is_today {
        return Look::new().text_color(theme().primary_ink);
    }
    Look::new().text_color(theme().foreground)
}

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

fn event_style_of(event: &CalendarEvent, places: &HashMap<String, Place>) -> Look {
    let place = places.get(event.id).copied();
    let frame = box_of(event.start, event.end, place);
    box_style_of(&frame)
}

fn band_style_of(band: Slot, delay: u64) -> Look {
    let frame = box_of(band.start, band.end, None);
    cn([
        Look::new().top(frame.top).h(frame.height),
        Look::new().hatch(hatch_of(theme().foreground, BUSY_STRENGTH)),
        Look::new().transition_delay(delay),
    ])
}

fn is_booking_shown(item: &SlotItem, shown: &[PersonId]) -> bool {
    let Some(booking) = &item.booking else {
        return false;
    };
    booking
        .attendees
        .iter()
        .any(|person| shown.contains(person))
}

/// Whether the slot became a booking while it was on the page.
#[track_caller]
fn use_settles_on_booking(window: &mut Window, cx: &mut App, is_booked: bool) -> bool {
    let began_booked = use_hook(window, cx, || is_booked);
    let is_still = prefers_reduced_motion(cx);
    let has_turned = is_booked && !began_booked;
    has_turned && !is_still
}

fn settle_look_of(settles: bool) -> Look {
    let look = Look::new().h_full();
    if !settles {
        return look;
    }
    look.transition(Moves::MOVE, 300, Curve::OutStrong)
        .starting(|look| look.scale(1.04))
}

struct EventBlock {
    key: Key,
    title: String,
    start: i32,
    end: i32,
    person: PersonId,
}

component!(EventBlock);

impl EventBlock {
    #[track_caller]
    pub fn new(person: PersonId) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            start: 0,
            end: 0,
            person,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn start(mut self, start: i32) -> Self {
        self.start = start;
        self
    }

    pub fn end(mut self, end: i32) -> Self {
        self.end = end;
        self
    }
}

impl RenderOnce for EventBlock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            start,
            end,
            person,
            ..
        } = self;

        let owner = person_of(person);
        let color = series_color_of(owner.series);
        let style = Look::new().var("person", color);
        let has_room_for_time = end - start >= TWO_LINES_FROM_MINUTES;
        let range = time_range_of(start, end);
        div()
            .look(cn([style, cn([block_look(), solid_look()])]))
            .child(
                div()
                    .look(
                        Look::new()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .w(px(3.0))
                            .using(|look, vars| look.bg(vars.color("person"))),
                    )
                    .data("aria-hidden", true),
            )
            .child(
                html::sentence()
                    .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!("{}: ", owner.short_name)),
                    )
                    .child(title),
            )
            .map(|parent| {
                if has_room_for_time {
                    return parent.child(div().look(Look::new().truncate().tabular()).child(range));
                }
                parent.child(div().look(Look::new().sr_only()).child(range))
            })
    }
}

struct BookedBlock {
    key: Key,
    booking: Booking,
    is_shown: bool,
}

component!(BookedBlock);

impl BookedBlock {
    #[track_caller]
    pub fn new(booking: Booking) -> Self {
        Self {
            key: Key::here(),
            booking,
            is_shown: false,
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }
}

impl RenderOnce for BookedBlock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            booking, is_shown, ..
        } = self;

        let look = cn([
            Look::new()
                .h_full()
                .transition(Moves::OPACITY, 200, Curve::Default),
            event_visibility_of(is_shown),
        ]);
        let title = booking.title;
        let start = booking.slot.start;
        let end = booking.slot.end;
        div()
            .look(look)
            .data("aria-hidden", hidden_of(is_shown) == "true")
            .child(
                EventBlock::new(PersonId::You)
                    .title(title)
                    .start(start)
                    .end(end),
            )
    }
}

struct GhostButton {
    key: Key,
    suggestion: Suggestion,
    is_hot: bool,
    on_hover: EventHandler<Option<usize>>,
    on_book: EventHandler<usize>,
}

component!(GhostButton);

impl GhostButton {
    #[track_caller]
    pub fn new(suggestion: Suggestion) -> Self {
        Self {
            key: Key::here(),
            suggestion,
            is_hot: false,
            on_hover: Callback::new(|_| {}),
            on_book: Callback::new(|_| {}),
        }
    }

    pub fn is_hot(mut self, is_hot: bool) -> Self {
        self.is_hot = is_hot;
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(Option<usize>) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_book(mut self, on_book: impl Fn(usize) + 'static) -> Self {
        self.on_book = Callback::new(on_book);
        self
    }
}

impl RenderOnce for GhostButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            suggestion,
            is_hot,
            on_hover,
            on_book,
            ..
        } = self;

        let rank = suggestion.rank;
        let label = ghost_label_of(&suggestion);
        let range = time_range_of(suggestion.slot.start, suggestion.slot.end);
        let look = cn([ghost_look(), ghost_tone_of(is_hot)]);
        html::button()
            .look(look)
            .aria_label(label)
            .on_click({
                let rank = rank.clone();
                move |_| on_book.call(rank)
            })
            .on_pointer_enter({
                let on_hover = on_hover.clone();
                let rank = rank.clone();
                move |_| on_hover.call(Some(rank))
            })
            .on_pointer_leave({
                let on_hover = on_hover.clone();
                move |_| on_hover.call(None)
            })
            .on_focus({
                let on_hover = on_hover.clone();
                let rank = rank.clone();
                move |_| on_hover.call(Some(rank))
            })
            .on_blur(move |_| on_hover.call(None))
            .child(
                LetterTile::new()
                    .initial(rank.to_string())
                    .size(LetterTileSize::Sm),
            )
            .child(div().look(Look::new().min_w_0().truncate()).child(range))
    }
}

struct SlotBlock {
    key: Key,
    item: SlotItem,
    presence: PresenceRow,
    is_booking_shown: bool,
    is_hot: bool,
    on_hover: EventHandler<Option<usize>>,
    on_book: EventHandler<usize>,
}

component!(SlotBlock);

impl SlotBlock {
    #[track_caller]
    pub fn new(item: SlotItem, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            is_booking_shown: false,
            is_hot: false,
            on_hover: Callback::new(|_| {}),
            on_book: Callback::new(|_| {}),
        }
    }

    pub fn is_booking_shown(mut self, is_booking_shown: bool) -> Self {
        self.is_booking_shown = is_booking_shown;
        self
    }

    pub fn is_hot(mut self, is_hot: bool) -> Self {
        self.is_hot = is_hot;
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(Option<usize>) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_book(mut self, on_book: impl Fn(usize) + 'static) -> Self {
        self.on_book = Callback::new(on_book);
        self
    }
}

impl RenderOnce for SlotBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            is_booking_shown,
            is_hot,
            on_hover,
            on_book,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = slot_presence_of(item.suggestion.as_ref(), should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let is_booked = item.booking.is_some();
        let settles = use_settles_on_booking(window, cx, is_booked);
        let frame = box_style_of(&item.frame);
        let look = presence.look();
        let style = cn([frame, look]);
        div()
            .look(cn([style, Look::new().absolute().z(10).min_h_5().p_px()]))
            .when_some(item.suggestion, |parent, suggestion| {
                parent.child(
                    GhostButton::new(suggestion)
                        .is_hot(is_hot)
                        .on_hover(move |event| on_hover.call(event))
                        .on_book(move |event| on_book.call(event)),
                )
            })
            .when_some(item.booking, |parent, booking| {
                parent.child(
                    div()
                        .look(settle_look_of(settles))
                        .child(BookedBlock::new(booking).is_shown(is_booking_shown)),
                )
            })
            .carried(presence)
    }
}

fn is_hot_slot(item: &SlotItem, hot: Option<usize>) -> bool {
    let Some(suggestion) = &item.suggestion else {
        return false;
    };
    hot == Some(suggestion.rank)
}

struct DayColumn {
    key: Key,
    day: DayId,
    is_picked: bool,
    shown: Vec<PersonId>,
    search: Option<Search>,
    hot: Option<usize>,
    bookings: Vec<Booking>,
    taken: Vec<Busy>,
    on_hover: EventHandler<Option<usize>>,
    on_book: EventHandler<usize>,
}

component!(DayColumn);

impl DayColumn {
    #[track_caller]
    pub fn new(day: DayId, shown: Vec<PersonId>, bookings: Vec<Booking>, taken: Vec<Busy>) -> Self {
        Self {
            key: Key::here(),
            day,
            is_picked: false,
            shown,
            search: None,
            hot: None,
            bookings,
            taken,
            on_hover: Callback::new(|_| {}),
            on_book: Callback::new(|_| {}),
        }
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn search(mut self, search: Option<Search>) -> Self {
        self.search = search;
        self
    }

    pub fn hot(mut self, hot: Option<usize>) -> Self {
        self.hot = hot;
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(Option<usize>) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_book(mut self, on_book: impl Fn(usize) + 'static) -> Self {
        self.on_book = Callback::new(on_book);
        self
    }
}

impl RenderOnce for DayColumn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            day,
            is_picked,
            shown,
            search,
            hot,
            bookings,
            taken,
            on_hover,
            on_book,
            ..
        } = self;

        let details = day_of(day);
        let layout = day_layout_of(day, search.as_ref(), &bookings);
        let list = use_presence_list(
            window,
            cx,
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
        let event_rows: Vec<(&'static CalendarEvent, bool, Look)> = events_on(day)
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
        let own_band_look = cn([band_look(), shade_of(is_shaded)]);
        let section_look = cn([
            Look::new()
                .hairline_l()
                .border_color(theme().foreground.opacity(0.07))
                .relative()
                .h(rems(27.0))
                .min_w_0(),
            day_visibility_of(is_picked),
        ]);
        let dim_look = cn([
            Look::new()
                .absolute()
                .inset_0()
                .transition(Moves::OPACITY, 300, Curve::Default),
            dim_of(is_set_aside),
        ]);
        div()
            .look(section_look)
            .role(Role::Region)
            .aria_label(format!("{} {}", details.name, details.date))
            .child(
                div()
                    .look(Look::new().absolute().inset_0().flex().flex_col())
                    .data("aria-hidden", true)
                    .children(HOURS.into_iter().map(|hour| {
                        div().id(hour).look(
                            Look::new()
                                .hairline_t()
                                .border_color(theme().foreground.opacity(0.07))
                                .flex_1(),
                        )
                    })),
            )
            .child(
                div()
                    .look(dim_look)
                    .child(
                        div()
                            .look(Look::new().absolute().inset_0())
                            .role(Role::List)
                            .children(event_rows.into_iter().map(|(event, is_shown, style)| {
                                div()
                                    .id(event.id)
                                    .look(cn([
                                        style,
                                        cn([
                                            Look::new().absolute().p_px().transition(
                                                Moves::OPACITY,
                                                200,
                                                Curve::Default,
                                            ),
                                            event_visibility_of(is_shown),
                                        ]),
                                    ]))
                                    .data("aria-hidden", hidden_of(is_shown) == "true")
                                    .child(
                                        EventBlock::new(event.person)
                                            .title(event.title)
                                            .start(event.start)
                                            .end(event.end),
                                    )
                            })),
                    )
                    .children(bands.into_iter().map(|band| {
                        div()
                            .id(band.start)
                            .look(cn([
                                band_style_of(band, shade_delay),
                                own_band_look.clone(),
                            ]))
                            .data("aria-hidden", true)
                    }))
                    .children(slot_rows.into_iter().map(
                        |(key, item, presence, is_shown, is_hot)| {
                            SlotBlock::new(item, presence)
                                .key(key)
                                .is_booking_shown(is_shown)
                                .is_hot(is_hot)
                                .on_hover({
                                    let on_hover = on_hover.clone();
                                    move |event| on_hover.call(event)
                                })
                                .on_book({
                                    let on_book = on_book.clone();
                                    move |event| on_book.call(event)
                                })
                        },
                    )),
            )
    }
}

pub struct WeekCalendar {
    key: Key,
    shown: Vec<PersonId>,
    day: DayId,
    search: Option<Search>,
    hot: Option<usize>,
    bookings: Vec<Booking>,
    taken: Vec<Busy>,
    on_hover: EventHandler<Option<usize>>,
    on_book: EventHandler<usize>,
}

component!(WeekCalendar);

#[allow(dead_code)]
impl WeekCalendar {
    #[track_caller]
    pub fn new(shown: Vec<PersonId>, day: DayId, bookings: Vec<Booking>, taken: Vec<Busy>) -> Self {
        Self {
            key: Key::here(),
            shown,
            day,
            search: None,
            hot: None,
            bookings,
            taken,
            on_hover: Callback::new(|_| {}),
            on_book: Callback::new(|_| {}),
        }
    }

    pub fn search(mut self, search: Option<Search>) -> Self {
        self.search = search;
        self
    }

    pub fn hot(mut self, hot: Option<usize>) -> Self {
        self.hot = hot;
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(Option<usize>) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_book(mut self, on_book: impl Fn(usize) + 'static) -> Self {
        self.on_book = Callback::new(on_book);
        self
    }
}

impl RenderOnce for WeekCalendar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            shown,
            day,
            search,
            hot,
            bookings,
            taken,
            on_hover,
            on_book,
            ..
        } = self;

        let header_look = cn([
            grid_look(),
            Look::new()
                .hidden()
                .pb_2()
                .at_container(px(768.0), |look| look.grid()),
        ]);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .rounded(theme().radius_xl)
                    .p_3()
                    .pt_2p5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(header_look)
                    .data("aria-hidden", true)
                    .child(div())
                    .children(DAYS.iter().map(|heading| {
                        div()
                            .id(heading.label)
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .gap_1p5()
                                    .px_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(heading.label),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().font_weight(FontWeight::MEDIUM).tabular(),
                                        today_tone_of(heading.id == TODAY),
                                    ]))
                                    .child(heading.date.to_string()),
                            )
                    })),
            )
            .child(
                div()
                    .look(grid_look())
                    .child(
                        div()
                            .look(Look::new().flex().h(rems(27.0)).flex_col())
                            .data("aria-hidden", true)
                            .children(HOURS.into_iter().map(|hour| {
                                div()
                                    .id(hour)
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex_1()
                                            .pr_2()
                                            .pt_1()
                                            .text_right()
                                            .text_size(px(11.0))
                                            .line_height(relative(1.0))
                                            .tabular(),
                                    )
                                    .child(clock_of(hour * 60))
                            })),
                    )
                    .children(DAYS.iter().map(|column| {
                        DayColumn::new(column.id, shown.clone(), bookings.clone(), taken.clone())
                            .key(column.label)
                            .is_picked(column.id == day)
                            .search(search.clone())
                            .hot(hot)
                            .on_hover({
                                let on_hover = on_hover.clone();
                                move |event| on_hover.call(event)
                            })
                            .on_book({
                                let on_book = on_book.clone();
                                move |event| on_book.call(event)
                            })
                    })),
            )
    }
}
