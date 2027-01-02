use super::data::{CALENDARS, FIRST_EVENTS, FirstEvent, TODAY};
use super::dates::{
    clock_of, long_date_of, minutes_from, next_month_of, previous_month_of, short_date_of,
    week_start_of,
};

pub const HOUR_PX: f64 = 52.0;

pub const FIRST_HOUR: u16 = 7;

pub const LAST_HOUR: u16 = 21;

pub const SNAP: u16 = 15;

const FIRST_MINUTE: u16 = FIRST_HOUR * 60;

const LAST_MINUTE: u16 = LAST_HOUR * 60;

const USUAL_LENGTH: u16 = 60;

const DRAG_SLACK_PX: f64 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Week,
    Day,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub id: u32,
    pub title: String,
    pub calendar: usize,
    pub day: i32,
    pub start: u16,
    pub end: u16,
    pub place: String,
    pub guests: &'static [&'static str],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub id: Option<u32>,
    pub title: String,
    pub calendar: usize,
    pub day: i32,
    pub start: String,
    pub end: String,
    pub place: String,
    pub has_tried: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    Create,
    Move,
    Resize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Drag {
    pub grip: Grip,
    pub from_x: f64,
    pub from_y: f64,
    pub is_moving: bool,
    pub event: Event,
    pub origin: Event,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub event: Event,
    pub column: usize,
    pub columns: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Agenda {
    pub view: View,
    pub day: i32,
    pub month: i32,
    pub events: Vec<Event>,
    pub shown: Vec<bool>,
    pub open: Option<u32>,
    pub drag: Option<Drag>,
    pub draft: Option<Draft>,
    pub is_writing: bool,
    pub is_nav_open: bool,
    pub message: String,
    next_id: u32,
}

pub fn y_of(minute: u16) -> f64 {
    let after = f64::from(minute.clamp(FIRST_MINUTE, LAST_MINUTE) - FIRST_MINUTE);
    after / 60.0 * HOUR_PX
}

pub fn minute_at(y: f64) -> u16 {
    let steps = (y / HOUR_PX * 60.0 / f64::from(SNAP)).floor().max(0.0);
    let minute = FIRST_MINUTE + steps as u16 * SNAP;
    minute.min(LAST_MINUTE - SNAP)
}

fn snapped(pixels: f64) -> i32 {
    let steps = pixels / HOUR_PX * 60.0 / f64::from(SNAP);
    steps.round() as i32 * i32::from(SNAP)
}

fn shifted(minute: u16, by: i32, lowest: u16, highest: u16) -> u16 {
    let moved = i32::from(minute) + by;
    let kept = moved.clamp(i32::from(lowest), i32::from(highest));
    kept as u16
}

pub fn time_span_of(event: &Event) -> String {
    let start = clock_of(event.start);
    let end = clock_of(event.end);
    format!("{start} to {end}")
}

pub fn lay_out(events: &[Event]) -> Vec<Placed> {
    let mut sorted = events.to_vec();
    sorted.sort_by_key(|event| (event.start, u16::MAX - event.end));
    let mut placed: Vec<Placed> = Vec::new();
    let mut cluster_from = 0;
    let mut cluster_end = 0;
    for event in sorted {
        let starts_cluster = event.start >= cluster_end;
        if starts_cluster {
            cluster_from = placed.len();
        }
        let column = free_column(&placed[cluster_from..], event.start);
        cluster_end = cluster_end.max(event.end);
        placed.push(Placed {
            event,
            column,
            columns: 1,
        });
        let cluster = &mut placed[cluster_from..];
        let widest = cluster.iter().map(|placed| placed.column).max();
        let columns = widest.unwrap_or(0) + 1;
        for member in cluster {
            member.columns = columns;
        }
    }
    placed
}

fn free_column(cluster: &[Placed], start: u16) -> usize {
    let mut column = 0;
    loop {
        let mut members = cluster.iter();
        let is_taken = members.any(|placed| placed.column == column && placed.event.end > start);
        if !is_taken {
            return column;
        }
        column += 1;
    }
}

fn first_event(event: &FirstEvent, id: u32) -> Event {
    Event {
        id,
        title: event.title.to_string(),
        calendar: event.calendar,
        day: event.day,
        start: event.start,
        end: event.end,
        place: event.place.to_string(),
        guests: event.guests,
    }
}

pub fn first_agenda() -> Agenda {
    let events = FIRST_EVENTS.iter().zip(1..);
    let events = events.map(|(event, id)| first_event(event, id));
    Agenda {
        view: View::Week,
        day: TODAY,
        month: TODAY,
        events: events.collect(),
        shown: vec![true; CALENDARS.len()],
        open: None,
        drag: None,
        draft: None,
        is_writing: false,
        is_nav_open: false,
        message: String::new(),
        next_id: 100,
    }
}

impl Draft {
    pub fn time_problem(&self) -> Option<&'static str> {
        let start = minutes_from(&self.start);
        let end = minutes_from(&self.end);
        let (Some(start), Some(end)) = (start, end) else {
            return Some("Type both times, such as 09:30");
        };
        let is_outside = start < FIRST_MINUTE || end > LAST_MINUTE;
        if is_outside {
            return Some("This calendar runs from 07:00 to 21:00");
        }
        if end <= start {
            return Some("The end has to come after the start");
        }
        None
    }

    pub fn title_problem(&self) -> Option<&'static str> {
        let is_blank = self.title.trim().is_empty();
        is_blank.then_some("Give the event a title")
    }
}

impl Agenda {
    fn new_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    pub fn event(&self, id: u32) -> Option<&Event> {
        self.events.iter().find(|event| event.id == id)
    }

    fn event_mut(&mut self, id: u32) -> Option<&mut Event> {
        self.events.iter_mut().find(|event| event.id == id)
    }

    pub fn days(&self) -> Vec<i32> {
        match self.view {
            View::Day => vec![self.day],
            View::Week => self.week(),
        }
    }

    pub fn week(&self) -> Vec<i32> {
        let start = week_start_of(self.day);
        (start..start + 7).collect()
    }

    pub fn events_on(&self, day: i32) -> Vec<Event> {
        let events = self.events.iter();
        let events = events.filter(|event| event.day == day && self.shown[event.calendar]);
        let mut events: Vec<Event> = events.cloned().collect();
        events.sort_by_key(|event| event.start);
        events
    }

    pub fn has_events_on(&self, day: i32) -> bool {
        let mut events = self.events.iter();
        events.any(|event| event.day == day && self.shown[event.calendar])
    }

    pub fn creating_on(&self, day: i32) -> Option<Event> {
        let drag = self.drag.as_ref()?;
        let is_here = drag.grip == Grip::Create && drag.event.day == day;
        let is_shown = is_here && drag.is_moving;
        is_shown.then(|| drag.event.clone())
    }

    pub fn is_dragged(&self, id: u32) -> bool {
        let drag = self.drag.as_ref();
        drag.is_some_and(|drag| drag.is_moving && drag.event.id == id)
    }

    pub fn count_in(&self, calendar: usize) -> usize {
        let week = self.week();
        let events = self.events.iter();
        let events = events.filter(|event| event.calendar == calendar);
        events.filter(|event| week.contains(&event.day)).count()
    }

    pub fn go_to(&mut self, day: i32) {
        self.day = day;
        self.month = day;
        self.open = None;
        self.is_nav_open = false;
    }

    pub fn step(&mut self, is_next: bool) {
        let mut distance = 7;
        if self.view == View::Day {
            distance = 1;
        }
        if !is_next {
            distance = -distance;
        }
        self.go_to(self.day + distance);
    }

    pub fn step_month(&mut self, is_next: bool) {
        self.month = match is_next {
            true => next_month_of(self.month),
            false => previous_month_of(self.month),
        };
    }

    pub fn toggle_calendar(&mut self, calendar: usize) {
        if let Some(is_shown) = self.shown.get_mut(calendar) {
            *is_shown = !*is_shown;
        }
    }

    pub fn press_event(&mut self, id: u32, grip: Grip, x: f64, y: f64) {
        let Some(event) = self.event(id).cloned() else {
            return;
        };
        self.drag = Some(Drag {
            grip,
            from_x: x,
            from_y: y,
            is_moving: false,
            origin: event.clone(),
            event,
        });
    }

    pub fn press_empty(&mut self, day: i32, minute: u16, x: f64, y: f64) {
        self.open = None;
        let event = Event {
            id: 0,
            title: String::new(),
            calendar: 0,
            day,
            start: minute,
            end: minute + SNAP,
            place: String::new(),
            guests: &[],
        };
        self.drag = Some(Drag {
            grip: Grip::Create,
            from_x: x,
            from_y: y,
            is_moving: false,
            origin: event.clone(),
            event,
        });
    }

    pub fn drag_to(&mut self, x: f64, y: f64, day_width: f64) -> bool {
        let days = self.days();
        let Some(drag) = self.drag.as_mut() else {
            return false;
        };
        let across = x - drag.from_x;
        let down = y - drag.from_y;
        let has_left = across.hypot(down) > DRAG_SLACK_PX;
        let begins = has_left && !drag.is_moving;
        if begins {
            drag.is_moving = true;
        }
        if !drag.is_moving {
            return false;
        }
        let minutes = snapped(down);
        let origin = &drag.origin;
        let length = origin.end - origin.start;
        match drag.grip {
            Grip::Create => {
                let reached = shifted(origin.start, minutes, FIRST_MINUTE, LAST_MINUTE);
                drag.event.start = origin.start.min(reached);
                drag.event.end = origin.end.max(reached);
            }
            Grip::Resize => {
                let shortest = origin.start + SNAP;
                drag.event.end = shifted(origin.end, minutes, shortest, LAST_MINUTE);
            }
            Grip::Move => {
                let latest = LAST_MINUTE - length;
                drag.event.start = shifted(origin.start, minutes, FIRST_MINUTE, latest);
                drag.event.end = drag.event.start + length;
                let moved = (across / day_width.max(1.0)).round() as i32;
                let first = days.first().copied().unwrap_or(origin.day);
                let last = days.last().copied().unwrap_or(origin.day);
                drag.event.day = (origin.day + moved).clamp(first, last);
            }
        }
        let event = drag.event.clone();
        self.replace(event);
        begins
    }

    fn replace(&mut self, event: Event) {
        if let Some(kept) = self.event_mut(event.id) {
            *kept = event;
        }
    }

    pub fn is_creating(&self) -> bool {
        let drag = self.drag.as_ref();
        drag.is_some_and(|drag| drag.grip == Grip::Create)
    }

    pub fn cancel_drag(&mut self) {
        if let Some(drag) = self.drag.take() {
            self.replace(drag.origin);
        }
    }

    pub fn release(&mut self) -> Option<Event> {
        let drag = self.drag.take()?;
        if drag.grip == Grip::Create {
            self.start_from(&drag);
            return None;
        }
        let has_changed = drag.event != drag.origin;
        if !has_changed {
            return None;
        }
        self.message = moved_words(&drag.event);
        Some(drag.origin)
    }

    fn start_from(&mut self, drag: &Drag) {
        let mut end = drag.event.end;
        if !drag.is_moving {
            end = (drag.event.start + USUAL_LENGTH).min(LAST_MINUTE);
        }
        self.start_draft(drag.event.day, drag.event.start, end);
    }

    pub fn restore(&mut self, event: Event) {
        let is_here = self.event(event.id).is_some();
        if is_here {
            self.replace(event);
            return;
        }
        self.events.push(event);
    }

    pub fn set_open(&mut self, id: u32, is_open: bool) {
        if is_open {
            self.open = Some(id);
            return;
        }
        if self.open == Some(id) {
            self.open = None;
        }
    }

    pub fn nudge(&mut self, id: u32, minutes: i32, days: i32) {
        let Some(event) = self.event_mut(id) else {
            return;
        };
        let length = event.end - event.start;
        event.start = shifted(event.start, minutes, FIRST_MINUTE, LAST_MINUTE - length);
        event.end = event.start + length;
        event.day += days;
        let event = event.clone();
        self.message = moved_words(&event);
        let is_visible = self.days().contains(&event.day);
        if !is_visible {
            self.go_to(event.day);
        }
    }

    pub fn start_draft(&mut self, day: i32, start: u16, end: u16) {
        let calendar = self.shown.iter().position(|is_shown| *is_shown);
        self.open = None;
        self.is_nav_open = false;
        self.draft = Some(Draft {
            id: None,
            title: String::new(),
            calendar: calendar.unwrap_or(0),
            day,
            start: clock_of(start),
            end: clock_of(end),
            place: String::new(),
            has_tried: false,
        });
        self.is_writing = true;
    }

    pub fn start_new(&mut self) {
        self.start_draft(self.day, 14 * 60, 15 * 60);
    }

    pub fn edit(&mut self, id: u32) {
        let Some(event) = self.event(id).cloned() else {
            return;
        };
        self.open = None;
        self.draft = Some(Draft {
            id: Some(id),
            title: event.title,
            calendar: event.calendar,
            day: event.day,
            start: clock_of(event.start),
            end: clock_of(event.end),
            place: event.place,
            has_tried: false,
        });
        self.is_writing = true;
    }

    pub fn change_draft(&mut self, change: impl FnOnce(&mut Draft)) {
        if let Some(draft) = self.draft.as_mut() {
            change(draft);
        }
    }

    pub fn save(&mut self) -> bool {
        let Some(draft) = self.draft.clone() else {
            return false;
        };
        let has_problem = draft.time_problem().is_some() || draft.title_problem().is_some();
        let start = minutes_from(&draft.start);
        let end = minutes_from(&draft.end);
        let (Some(start), Some(end), false) = (start, end, has_problem) else {
            self.change_draft(|draft| draft.has_tried = true);
            return false;
        };
        let known = draft.id.and_then(|id| self.event(id));
        let guests = known.map_or(&[][..], |event| event.guests);
        let id = match draft.id {
            Some(id) => id,
            None => self.new_id(),
        };
        let event = Event {
            id,
            title: draft.title.trim().to_string(),
            calendar: draft.calendar,
            day: draft.day,
            start,
            end,
            place: draft.place.trim().to_string(),
            guests,
        };
        self.message = format!("{} saved for {}", event.title, long_date_of(event.day));
        self.shown[event.calendar] = true;
        self.go_to(event.day);
        self.restore(event);
        self.is_writing = false;
        true
    }

    pub fn delete(&mut self, id: u32) -> Option<Event> {
        let index = self.events.iter().position(|event| event.id == id)?;
        self.open = None;
        let event = self.events.remove(index);
        self.message = format!("{} deleted", event.title);
        Some(event)
    }
}

fn moved_words(event: &Event) -> String {
    let day = short_date_of(event.day);
    let start = clock_of(event.start);
    format!("{} is now on {day} at {start}", event.title)
}
