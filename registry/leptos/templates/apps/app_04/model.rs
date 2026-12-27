use super::data::{
    FIRST_MESSAGES, FIRST_ROOMS, FirstMessage, FirstRoom, ME, PEOPLE, Person, REPLIES,
};

const SHORTEST_VOICE: f64 = 1.0;

pub const VOICE_BARS: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Active,
    Away,
    Busy,
    Offline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reaction {
    Like,
    Love,
    Smile,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body<Text> {
    Text(Text),
    Voice(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub id: u32,
    pub room: u32,
    pub parent: Option<u32>,
    pub author: usize,
    pub time: String,
    pub body: Body<String>,
    pub reactions: Vec<(Reaction, Vec<usize>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Room {
    pub id: u32,
    pub name: String,
    pub topic: &'static str,
    pub person: Option<usize>,
    pub unread: usize,
    pub draft: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Playing {
    pub message: u32,
    pub elapsed: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Awaited {
    pub room: u32,
    pub parent: Option<u32>,
    pub author: usize,
    pub turn: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Room,
    Thread,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chat {
    pub rooms: Vec<Room>,
    pub messages: Vec<Message>,
    pub open: u32,
    pub thread: Option<u32>,
    pub thread_draft: String,
    pub query: String,
    pub presence: Presence,
    pub playing: Option<Playing>,
    pub is_playing: bool,
    pub recording: Option<f64>,
    pub awaited: Option<Awaited>,
    pub new_from: Option<u32>,
    pub found: Option<u32>,
    pub is_chatting: bool,
    pub message: String,
    next_id: u32,
    turn: usize,
}

pub const REACTIONS: [Reaction; 4] = [
    Reaction::Like,
    Reaction::Love,
    Reaction::Smile,
    Reaction::Done,
];

pub const PRESENCES: [Presence; 4] = [
    Presence::Active,
    Presence::Away,
    Presence::Busy,
    Presence::Offline,
];

pub fn reaction_name_of(reaction: Reaction) -> &'static str {
    match reaction {
        Reaction::Like => "Like",
        Reaction::Love => "Love",
        Reaction::Smile => "Smile",
        Reaction::Done => "Done",
    }
}

pub fn presence_name_of(presence: Presence) -> &'static str {
    match presence {
        Presence::Active => "Active",
        Presence::Away => "Away",
        Presence::Busy => "Do not disturb",
        Presence::Offline => "Offline",
    }
}

pub fn clock_of(seconds: f64) -> String {
    let whole = seconds.max(0.0) as u32;
    let minutes = whole / 60;
    let rest = whole % 60;
    format!("{minutes}:{rest:02}")
}

pub fn voice_height_of(message: u32, bar: usize) -> f64 {
    let place = bar as f64 + f64::from(message) * 1.7;
    let slow = (place * 0.55).sin().abs();
    let quick = (place * 1.9).cos().abs();
    0.22 + slow * 0.45 + quick * 0.33
}

pub fn words_of(text: &str) -> Vec<(bool, String)> {
    let mut parts: Vec<(bool, String)> = Vec::new();
    for word in text.split_inclusive(' ') {
        let is_mention = word.starts_with('@') && word.trim().len() > 1;
        let ends_plain = parts.last().is_some_and(|(is_mention, _)| !is_mention);
        let joins = ends_plain && !is_mention;
        if !joins {
            parts.push((is_mention, word.to_string()));
            continue;
        }
        if let Some((_, plain)) = parts.last_mut() {
            plain.push_str(word);
        }
    }
    parts
}

pub fn preview_of(message: &Message) -> String {
    match &message.body {
        Body::Text(text) => text.clone(),
        Body::Voice(seconds) => {
            let length = clock_of(f64::from(*seconds));
            format!("Voice message, {length}")
        }
    }
}

pub fn names_of(people: &[usize]) -> String {
    let names = people.iter().map(|person| match *person {
        ME => "You",
        other => PEOPLE[other].name,
    });
    let names: Vec<&str> = names.collect();
    names.join(", ")
}

fn first_room(room: &FirstRoom) -> Room {
    let name = room.person.map_or(room.name, |person| PEOPLE[person].name);
    Room {
        id: room.id,
        name: name.to_string(),
        topic: room.topic,
        person: room.person,
        unread: room.unread,
        draft: String::new(),
    }
}

fn first_message(message: &FirstMessage) -> Message {
    let body = match message.body {
        Body::Text(text) => Body::Text(text.to_string()),
        Body::Voice(seconds) => Body::Voice(seconds),
    };
    let reactions = message.reactions.iter();
    let reactions = reactions.map(|(reaction, people)| (*reaction, people.to_vec()));
    Message {
        id: message.id,
        room: message.room,
        parent: message.parent,
        author: message.author,
        time: message.time.to_string(),
        body,
        reactions: reactions.collect(),
    }
}

pub fn first_chat() -> Chat {
    Chat {
        rooms: FIRST_ROOMS.iter().map(first_room).collect(),
        messages: FIRST_MESSAGES.iter().map(first_message).collect(),
        open: 1,
        thread: Some(2),
        thread_draft: String::new(),
        query: String::new(),
        presence: Presence::Active,
        playing: None,
        is_playing: false,
        recording: None,
        awaited: None,
        new_from: None,
        found: None,
        is_chatting: false,
        message: String::new(),
        next_id: 100,
        turn: 0,
    }
}

impl Chat {
    fn new_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    pub fn room(&self) -> Option<&Room> {
        self.rooms.iter().find(|room| room.id == self.open)
    }

    fn room_mut(&mut self, id: u32) -> Option<&mut Room> {
        self.rooms.iter_mut().find(|room| room.id == id)
    }

    pub fn message_of(&self, id: u32) -> Option<&Message> {
        self.messages.iter().find(|message| message.id == id)
    }

    pub fn presence_of(&self, person: usize) -> Presence {
        if person == ME {
            return self.presence;
        }
        PEOPLE[person].presence
    }

    pub fn room_messages(&self) -> Vec<u32> {
        let messages = self.messages.iter();
        let messages = messages.filter(|message| message.room == self.open);
        let messages = messages.filter(|message| message.parent.is_none());
        messages.map(|message| message.id).collect()
    }

    pub fn replies_to(&self, parent: u32) -> Vec<u32> {
        let messages = self.messages.iter();
        let messages = messages.filter(|message| message.parent == Some(parent));
        messages.map(|message| message.id).collect()
    }

    pub fn follows_same_author(&self, ids: &[u32], id: u32) -> bool {
        let index = ids.iter().position(|listed| *listed == id);
        let before = index.and_then(|index| index.checked_sub(1));
        let before = before.and_then(|index| self.message_of(ids[index]));
        let Some(before) = before else {
            return false;
        };
        let is_first_new = self.new_from == Some(id);
        let same_author = self
            .message_of(id)
            .is_some_and(|message| message.author == before.author);
        same_author && !is_first_new
    }

    pub fn hits(&self) -> Vec<u32> {
        let query = self.query.trim().to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        let messages = self.messages.iter().rev();
        let messages = messages.filter(|message| {
            let in_text = preview_of(message).to_lowercase().contains(&query);
            let author = PEOPLE[message.author].name.to_lowercase();
            in_text || author.contains(&query)
        });
        messages.map(|message| message.id).collect()
    }

    pub fn room_label(&self, id: u32) -> String {
        let room = self.rooms.iter().find(|room| room.id == id);
        let Some(room) = room else {
            return String::new();
        };
        if room.person.is_some() {
            return room.name.clone();
        }
        format!("#{}", room.name)
    }

    pub fn show(&mut self, id: u32) {
        let unread = self.room_unread(id);
        self.open = id;
        self.thread = None;
        self.found = None;
        self.query = String::new();
        self.is_chatting = true;
        self.recording = None;
        let messages = self.room_messages();
        let read = messages.len().saturating_sub(unread);
        self.new_from = messages.get(read).copied();
        if let Some(room) = self.room_mut(id) {
            room.unread = 0;
        }
    }

    fn room_unread(&self, id: u32) -> usize {
        let room = self.rooms.iter().find(|room| room.id == id);
        room.map_or(0, |room| room.unread)
    }

    pub fn step_room(&mut self, is_down: bool) {
        let found = self.rooms.iter().position(|room| room.id == self.open);
        let index = found.unwrap_or(0);
        let mut target = index.saturating_sub(1);
        if is_down {
            target = index + 1;
        }
        let room = self.rooms.get(target).map(|room| room.id);
        if let Some(id) = room.filter(|id| *id != self.open) {
            self.show(id);
        }
    }

    pub fn go_to_hit(&mut self, id: u32) {
        let Some(message) = self.message_of(id).cloned() else {
            return;
        };
        self.show(message.room);
        self.new_from = None;
        self.thread = message.parent;
        self.found = Some(id);
    }

    pub fn open_thread(&mut self, id: u32) {
        self.thread = Some(id);
        self.thread_draft = String::new();
    }

    pub fn draft(&self, place: Place) -> String {
        if place == Place::Thread {
            return self.thread_draft.clone();
        }
        self.room()
            .map(|room| room.draft.clone())
            .unwrap_or_default()
    }

    pub fn write(&mut self, place: Place, text: String) {
        if place == Place::Thread {
            self.thread_draft = text;
            return;
        }
        if let Some(room) = self.room_mut(self.open) {
            room.draft = text;
        }
    }

    fn post(&mut self, author: usize, room: u32, parent: Option<u32>, body: Body<String>) {
        let id = self.new_id();
        let message = Message {
            id,
            room,
            parent,
            author,
            time: "Now".to_string(),
            body,
            reactions: Vec::new(),
        };
        self.messages.push(message);
    }

    fn answerer(&self, parent: Option<u32>) -> usize {
        let person = self.room().and_then(|room| room.person);
        if let Some(person) = person {
            return person;
        }
        let asked = parent.and_then(|parent| self.message_of(parent));
        let asked = asked.map(|message| message.author);
        let others = [1, 3];
        let fallback = others[self.turn % others.len()];
        asked.filter(|author| *author != ME).unwrap_or(fallback)
    }

    fn await_reply(&mut self, parent: Option<u32>) {
        let author = self.answerer(parent);
        let is_reachable = PEOPLE[author].presence == Presence::Active;
        let is_free = self.awaited.is_none();
        if is_reachable && is_free {
            self.awaited = Some(Awaited {
                room: self.open,
                parent,
                author,
                turn: self.turn,
            });
            self.turn += 1;
        }
    }

    pub fn send(&mut self, place: Place) -> bool {
        let text = self.draft(place).trim().to_string();
        if text.is_empty() {
            return false;
        }
        let parent = self.thread.filter(|_| place == Place::Thread);
        self.write(place, String::new());
        self.post(ME, self.open, parent, Body::Text(text));
        self.new_from = None;
        self.found = None;
        self.await_reply(parent);
        true
    }

    pub fn receive(&mut self) {
        let Some(awaited) = self.awaited.take() else {
            return;
        };
        let text = REPLIES[awaited.turn % REPLIES.len()];
        self.post(
            awaited.author,
            awaited.room,
            awaited.parent,
            Body::Text(text.to_string()),
        );
        let is_elsewhere = awaited.room != self.open;
        if is_elsewhere {
            self.count_unread(awaited.room);
        }
        let name = PEOPLE[awaited.author].name;
        self.message = format!("{name}: {text}");
    }

    fn count_unread(&mut self, id: u32) {
        if let Some(room) = self.room_mut(id) {
            room.unread += 1;
        }
    }

    pub fn is_typing(&self, place: Place) -> Option<&'static Person> {
        let awaited = self.awaited?;
        let is_here = awaited.room == self.open;
        let in_place = match place {
            Place::Room => awaited.parent.is_none(),
            Place::Thread => awaited.parent.is_some() && awaited.parent == self.thread,
        };
        let is_shown = is_here && in_place;
        is_shown.then_some(&PEOPLE[awaited.author])
    }

    pub fn react(&mut self, id: u32, reaction: Reaction) {
        let found = self.messages.iter_mut().find(|message| message.id == id);
        let Some(message) = found else {
            return;
        };
        let mut reactions = message.reactions.iter_mut();
        let given = reactions.find(|(kind, _)| *kind == reaction);
        let Some((_, people)) = given else {
            message.reactions.push((reaction, vec![ME]));
            return;
        };
        if people.contains(&ME) {
            people.retain(|person| *person != ME);
        } else {
            people.push(ME);
        }
        message.reactions.retain(|(_, people)| !people.is_empty());
    }

    pub fn delete(&mut self, id: u32) {
        self.messages
            .retain(|message| message.id != id && message.parent != Some(id));
        if self.thread == Some(id) {
            self.thread = None;
        }
        self.message = "Message deleted".to_string();
    }

    pub fn voice_seconds(&self, id: u32) -> f64 {
        match self.message_of(id).map(|message| &message.body) {
            Some(Body::Voice(seconds)) => f64::from(*seconds),
            _ => 0.0,
        }
    }

    pub fn heard(&self, id: u32) -> f64 {
        let playing = self.playing.filter(|playing| playing.message == id);
        playing.map_or(0.0, |playing| playing.elapsed)
    }

    pub fn is_sounding(&self, id: u32) -> bool {
        let is_this = self.playing.is_some_and(|playing| playing.message == id);
        is_this && self.is_playing
    }

    pub fn toggle_voice(&mut self, id: u32) {
        let is_this = self.playing.is_some_and(|playing| playing.message == id);
        if is_this {
            self.is_playing = !self.is_playing;
            return;
        }
        self.playing = Some(Playing {
            message: id,
            elapsed: 0.0,
        });
        self.is_playing = true;
    }

    pub fn seek_voice(&mut self, id: u32, part: f64) {
        let elapsed = self.voice_seconds(id) * part.clamp(0.0, 1.0);
        self.playing = Some(Playing {
            message: id,
            elapsed,
        });
    }

    pub fn tick(&mut self, seconds: f64) {
        if let Some(recorded) = self.recording.as_mut() {
            *recorded += seconds;
        }
        if !self.is_playing {
            return;
        }
        let Some(playing) = self.playing else {
            return;
        };
        let elapsed = playing.elapsed + seconds;
        let has_ended = elapsed >= self.voice_seconds(playing.message);
        if has_ended {
            self.playing = None;
            self.is_playing = false;
            return;
        }
        self.playing = Some(Playing { elapsed, ..playing });
    }

    pub fn start_voice(&mut self) {
        self.is_playing = false;
        self.recording = Some(0.0);
    }

    pub fn send_voice(&mut self) {
        let Some(seconds) = self.recording.take() else {
            return;
        };
        let is_too_short = seconds < SHORTEST_VOICE;
        if is_too_short {
            self.message = "Too short to send".to_string();
            return;
        }
        self.post(ME, self.open, None, Body::Voice(seconds as u32));
        self.await_reply(None);
    }
}
