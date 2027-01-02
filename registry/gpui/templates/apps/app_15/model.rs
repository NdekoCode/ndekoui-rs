use ndekoui_gpui::prelude::*;

use super::data::{MOVES, PEOPLE, ROOMS, first_talks};

const LOOP_TICKS: u32 = 60;

const KNOCK_TICKS: u32 = 3;

const REPLY_TICKS: u32 = 2;

pub const ME: &str = "Sana Whitlock";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomId {
    Studio,
    Library,
    Focus,
    Kitchen,
    Atlas,
    Harbor,
    Garden,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub id: RoomId,
    pub name: &'static str,
    pub hint: &'static str,
    pub place: [f64; 4],
    pub seats: usize,
}

impl Room {
    pub fn style(&self) -> Look {
        let [left, top, width, height] = self.place;
        Look::new()
            .var("x", relative(left as f32 / 100.0))
            .var("y", relative(top as f32 / 100.0))
            .var("w", relative(width as f32 / 100.0))
            .var("h", relative(height as f32 / 100.0))
    }

    pub fn is_quiet(&self) -> bool {
        self.id == RoomId::Library
    }

    fn needs_knock(&self) -> bool {
        self.id == RoomId::Focus
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Free,
    Busy,
    Focus,
    Away,
}

pub const STATUSES: [Status; 4] = [Status::Free, Status::Busy, Status::Focus, Status::Away];

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Free => "Free to talk",
            Self::Busy => "Busy",
            Self::Focus => "Do not disturb",
            Self::Away => "Away",
        }
    }

    pub fn dot(self) -> Look {
        match self {
            Self::Free => Look::new().bg(theme().success),
            Self::Busy => Look::new().bg(theme().warning),
            Self::Focus => Look::new().bg(theme().destructive),
            Self::Away => Look::new().bg(theme().muted_foreground),
        }
    }

    fn named(label: &str) -> Self {
        let mut statuses = STATUSES.into_iter();
        let found = statuses.find(|status| status.label() == label);
        found.unwrap_or(Self::Free)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: u32,
    pub name: &'static str,
    pub role: &'static str,
    pub room: RoomId,
    pub status: Status,
    pub doing: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    tick: u32,
    person: u32,
    room: RoomId,
}

impl Move {
    pub const fn new(tick: u32, person: u32, room: RoomId) -> Self {
        Self { tick, person, room }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Talk {
    pub id: u32,
    pub room: RoomId,
    pub who: &'static str,
    pub text: String,
}

impl Talk {
    pub fn new(id: u32, room: RoomId, who: &'static str, text: &str) -> Self {
        Self {
            id,
            room,
            who,
            text: text.to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Office {
    people: Vec<Person>,
    talks: Vec<Talk>,
    tick: u32,
    pub my_room: RoomId,
    pub selected: Option<RoomId>,
    pub has_picked: bool,
    pub status: Status,
    pub has_mic: bool,
    pub has_camera: bool,
    pub call: Option<u32>,
    pub knock: Option<u32>,
    pub query: String,
    pub draft: String,
    reply: Option<(u32, RoomId)>,
    next_talk: u32,
    pub spoken: String,
}

pub fn room_of(id: RoomId) -> Room {
    let mut rooms = ROOMS.into_iter();
    let found = rooms.find(|room| room.id == id);
    found.unwrap_or(ROOMS[0])
}

impl Office {
    pub fn new() -> Self {
        Self {
            people: PEOPLE.to_vec(),
            talks: first_talks(),
            tick: 0,
            my_room: RoomId::Studio,
            selected: Some(RoomId::Studio),
            has_picked: false,
            status: Status::Free,
            has_mic: false,
            has_camera: false,
            call: None,
            knock: None,
            query: String::new(),
            draft: String::new(),
            reply: None,
            next_talk: 5,
            spoken: String::new(),
        }
    }

    pub fn people_in(&self, room: RoomId) -> Vec<Person> {
        let people = self.people.iter().copied();
        people.filter(|person| person.room == room).collect()
    }

    pub fn found_people(&self) -> Vec<Person> {
        let wanted = self.query.trim().to_lowercase();
        let people = self.people.iter().copied();
        let found = people.filter(|person| {
            let name = person.name.to_lowercase();
            let role = person.role.to_lowercase();
            name.contains(&wanted) || role.contains(&wanted)
        });
        found.collect()
    }

    pub fn head_count(&self, room: RoomId) -> usize {
        let others = self.people_in(room).len();
        if self.my_room == room {
            return others + 1;
        }
        others
    }

    pub fn present_text(&self) -> String {
        let people = self.people.iter();
        let present = people.filter(|person| person.status != Status::Away);
        format!("{} here now", present.count() + 1)
    }

    pub fn is_full(&self, room: &Room) -> bool {
        let is_mine = self.my_room == room.id;
        !is_mine && self.head_count(room.id) >= room.seats
    }

    pub fn select(&mut self, room: RoomId) {
        self.selected = Some(room);
        self.has_picked = true;
        self.draft.clear();
    }

    pub fn close(&mut self) {
        self.selected = None;
    }

    pub fn enter(&mut self, id: RoomId) {
        let room = room_of(id);
        if self.is_full(&room) {
            self.spoken = format!("{} is full", room.name);
            return;
        }
        if room.needs_knock() {
            self.knock = Some(KNOCK_TICKS);
            self.spoken = format!("You knock at the {}", room.name);
            return;
        }
        self.arrive(id);
    }

    fn arrive(&mut self, id: RoomId) {
        self.leave_call();
        self.knock = None;
        self.my_room = id;
        self.selected = Some(id);
        self.spoken = format!("You are in {}", room_of(id).name);
    }

    pub fn stop_knocking(&mut self) {
        self.knock = None;
        self.spoken = "You did not enter".to_string();
    }

    pub fn can_call(&self) -> bool {
        !room_of(self.my_room).is_quiet()
    }

    pub fn join_call(&mut self) {
        if !self.can_call() {
            return;
        }
        self.call = Some(0);
        self.has_mic = true;
        self.spoken = format!("You joined the call in {}", room_of(self.my_room).name);
    }

    pub fn leave_call(&mut self) {
        if self.call.is_none() {
            return;
        }
        self.call = None;
        self.has_mic = false;
        self.has_camera = false;
        self.spoken = "You left the call".to_string();
    }

    pub fn toggle_mic(&mut self) {
        if self.call.is_some() {
            self.has_mic = !self.has_mic;
        }
    }

    pub fn toggle_camera(&mut self) {
        if self.call.is_some() {
            self.has_camera = !self.has_camera;
        }
    }

    pub fn change_status(&mut self, label: &str) {
        self.status = Status::named(label);
        self.spoken = format!("Your status is {}", self.status.label().to_lowercase());
    }

    pub fn talks_in(&self, room: RoomId) -> Vec<Talk> {
        let talks = self.talks.iter();
        talks.filter(|talk| talk.room == room).cloned().collect()
    }

    fn say(&mut self, room: RoomId, who: &'static str, text: &str) {
        self.talks.push(Talk::new(self.next_talk, room, who, text));
        self.next_talk += 1;
    }

    pub fn send(&mut self) {
        let text = self.draft.trim().to_string();
        let room = self.my_room;
        if text.is_empty() {
            return;
        }
        self.say(room, ME, &text);
        self.draft.clear();
        self.reply = Some((REPLY_TICKS, room));
    }

    pub fn has_company_typing(&self) -> bool {
        let Some((_, room)) = self.reply else {
            return false;
        };
        let has_company = !self.people_in(room).is_empty();
        has_company && room == self.my_room
    }

    pub fn tick(&mut self) {
        self.tick = (self.tick + 1) % LOOP_TICKS;
        self.walk();
        self.answer_knock();
        self.answer_talk();
        self.call = self.call.map(|seconds| seconds + 1);
    }

    fn walk(&mut self) {
        let tick = self.tick;
        for step in MOVES.iter().filter(|step| step.tick == tick) {
            let mut people = self.people.iter_mut();
            if let Some(person) = people.find(|person| person.id == step.person) {
                person.room = step.room;
            }
        }
    }

    fn answer_knock(&mut self) {
        let Some(left) = self.knock else {
            return;
        };
        if left > 1 {
            self.knock = Some(left - 1);
            return;
        }
        self.arrive(RoomId::Focus);
    }

    fn answer_talk(&mut self) {
        let Some((left, room)) = self.reply else {
            return;
        };
        if left > 1 {
            self.reply = Some((left - 1, room));
            return;
        }
        self.reply = None;
        let company = self.people_in(room);
        if let Some(person) = company.first() {
            self.say(room, person.name, "Good point, let me look at it");
        }
    }
}

pub fn clock_of(seconds: u32) -> String {
    let minutes = seconds / 60;
    let rest = seconds % 60;
    format!("{minutes}:{rest:02}")
}

pub fn people_text_of(count: usize) -> String {
    if count == 0 {
        return "Empty".to_string();
    }
    if count == 1 {
        return "1 person".to_string();
    }
    format!("{count} people")
}
