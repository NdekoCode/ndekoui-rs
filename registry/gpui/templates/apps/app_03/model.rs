use super::data::{HARVEST, Line, PAST_MEETINGS, PastMeeting, Point, SPEAKERS, Talk, WALKTHROUGH};

const WORDS_PER_SECOND: f64 = 2.8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Recording,
    Paused,
    Writing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Transcript,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    pub id: usize,
    pub owner: usize,
    pub text: &'static str,
    pub is_done: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Meeting {
    pub id: u32,
    pub title: String,
    pub when: &'static str,
    pub talk: &'static Talk,
    pub heard: f64,
    pub is_finished: bool,
    pub actions: Vec<Action>,
    pub marks: Vec<u32>,
    pub guests: Vec<String>,
    pub is_link_on: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Spoken {
    pub line: Line,
    pub text: String,
    pub is_marked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    pub speaker: usize,
    pub percent: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Recorder {
    pub meetings: Vec<Meeting>,
    pub open: u32,
    pub live: Option<u32>,
    pub phase: Phase,
    pub tab: Tab,
    pub query: String,
    pub speaker: Option<usize>,
    pub focused: Option<u32>,
    pub is_list_open: bool,
    pub is_sharing: bool,
    pub is_discarding: bool,
    pub message: String,
    next_id: u32,
}

pub fn clock_of(seconds: f64) -> String {
    let whole = seconds.max(0.0) as u32;
    let minutes = whole / 60;
    let rest = whole % 60;
    format!("{minutes:02}:{rest:02}")
}

fn words_heard(line: Line, heard: f64) -> String {
    let spent = heard - f64::from(line.at);
    let count = (spent * WORDS_PER_SECOND) as usize + 1;
    let words: Vec<&str> = line.text.split(' ').take(count).collect();
    words.join(" ")
}

fn actions_of(talk: &'static Talk, done: usize) -> Vec<Action> {
    let actions = talk.actions.iter().enumerate();
    let actions = actions.map(|(id, (owner, text))| Action {
        id,
        owner: *owner,
        text,
        is_done: id < done,
    });
    actions.collect()
}

fn actions_heard(talk: &'static Talk, points: usize) -> Vec<Action> {
    let has_all = points == talk.summary.len();
    let mut actions = actions_of(talk, 0);
    if !has_all {
        actions.truncate(points);
    }
    actions
}

fn past_meeting(past: &PastMeeting, id: u32) -> Meeting {
    Meeting {
        id,
        title: past.talk.title.to_string(),
        when: past.when,
        talk: past.talk,
        heard: f64::from(past.seconds),
        is_finished: true,
        actions: actions_of(past.talk, past.done),
        marks: Vec::new(),
        guests: vec!["maren@ferncourt.example".to_string()],
        is_link_on: false,
    }
}

fn live_meeting(id: u32, talk: &'static Talk) -> Meeting {
    Meeting {
        id,
        title: talk.title.to_string(),
        when: "Now",
        talk,
        heard: 0.0,
        is_finished: false,
        actions: Vec::new(),
        marks: Vec::new(),
        guests: Vec::new(),
        is_link_on: false,
    }
}

pub fn first_recorder() -> Recorder {
    let mut live = live_meeting(1, &HARVEST);
    live.heard = 58.0;
    live.marks.push(39);
    let mut meetings = vec![live];
    for (past, id) in PAST_MEETINGS.iter().zip(2..) {
        meetings.push(past_meeting(past, id));
    }
    Recorder {
        meetings,
        open: 1,
        live: Some(1),
        phase: Phase::Paused,
        tab: Tab::Transcript,
        query: String::new(),
        speaker: None,
        focused: None,
        is_list_open: false,
        is_sharing: false,
        is_discarding: false,
        message: String::new(),
        next_id: 10,
    }
}

pub fn email_problem(email: &str, guests: &[String]) -> Option<&'static str> {
    let email = email.trim().to_lowercase();
    if email.is_empty() {
        return Some("Type an email address");
    }
    let Some((name, domain)) = email.split_once('@') else {
        return Some("An email address needs an @");
    };
    let has_dot = domain.contains('.') && !domain.ends_with('.');
    let is_whole = !name.is_empty() && has_dot;
    if !is_whole {
        return Some("This address looks unfinished");
    }
    let is_there = guests.contains(&email);
    is_there.then_some("This person already has access")
}

impl Meeting {
    fn spoken_line(&self, line: Line) -> Spoken {
        let until = self.next_line_at(line.at);
        let mut marks = self.marks.iter();
        let is_marked = marks.any(|mark| *mark >= line.at && *mark < until);
        Spoken {
            line,
            text: words_heard(line, self.heard),
            is_marked,
        }
    }

    fn next_line_at(&self, at: u32) -> u32 {
        let mut later = self.talk.lines.iter().filter(|line| line.at > at);
        later.next().map_or(u32::MAX, |line| line.at)
    }

    pub fn spoken(&self, speaker: Option<usize>) -> Vec<Spoken> {
        let lines = self.talk.lines.iter().copied();
        let lines = lines.filter(|line| f64::from(line.at) <= self.heard);
        let lines = lines.filter(|line| speaker.is_none_or(|speaker| line.speaker == speaker));
        lines.map(|line| self.spoken_line(line)).collect()
    }

    pub fn shares(&self) -> Vec<Share> {
        let spoken = self.spoken(None);
        let mut totals = vec![0; SPEAKERS.len()];
        for said in &spoken {
            totals[said.line.speaker] += said.text.split(' ').count();
        }
        let all: usize = totals.iter().sum();
        let mut shares = Vec::new();
        for (speaker, words) in totals.iter().enumerate() {
            if *words == 0 {
                continue;
            }
            let part = *words as f64 / all as f64;
            shares.push(Share {
                speaker,
                percent: part * 100.0,
            });
        }
        shares
    }

    pub fn points(&self) -> Vec<Point> {
        let points = self.talk.summary.iter().copied();
        let points = points.filter(|point| f64::from(point.at) <= self.heard);
        points.collect()
    }

    pub fn open_actions(&self) -> usize {
        self.actions.iter().filter(|action| !action.is_done).count()
    }

    pub fn link(&self) -> String {
        format!("https://earshot.example/m/{}", self.id)
    }
}

impl Recorder {
    pub fn meeting(&self) -> Option<&Meeting> {
        self.meetings.iter().find(|meeting| meeting.id == self.open)
    }

    pub fn meeting_of(&self, id: u32) -> Option<&Meeting> {
        self.meetings.iter().find(|meeting| meeting.id == id)
    }

    fn meeting_mut(&mut self, id: u32) -> Option<&mut Meeting> {
        self.meetings.iter_mut().find(|meeting| meeting.id == id)
    }

    fn live_mut(&mut self) -> Option<&mut Meeting> {
        self.meeting_mut(self.live?)
    }

    pub fn live_seconds(&self) -> f64 {
        let live = self.live.and_then(|id| self.meeting_of(id));
        live.map_or(0.0, |meeting| meeting.heard)
    }

    pub fn is_live_open(&self) -> bool {
        self.live == Some(self.open)
    }

    pub fn listed(&self) -> Vec<u32> {
        let query = self.query.trim().to_lowercase();
        let found = self
            .meetings
            .iter()
            .filter(|meeting| meeting.title.to_lowercase().contains(&query));
        found.map(|meeting| meeting.id).collect()
    }

    pub fn show(&mut self, id: u32) {
        self.open = id;
        self.speaker = None;
        self.focused = None;
        self.tab = Tab::Transcript;
        self.is_list_open = false;
    }

    pub fn start(&mut self) {
        let is_busy = self.phase != Phase::Idle;
        if is_busy {
            return;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.meetings.insert(0, live_meeting(id, &WALKTHROUGH));
        self.live = Some(id);
        self.phase = Phase::Recording;
        self.message = "Recording started".to_string();
        self.query = String::new();
        self.show(id);
    }

    pub fn toggle(&mut self) {
        match self.phase {
            Phase::Idle => self.start(),
            Phase::Recording => {
                self.phase = Phase::Paused;
                self.message = "Recording paused".to_string();
            }
            Phase::Paused => {
                self.phase = Phase::Recording;
                self.message = "Recording resumed".to_string();
            }
            Phase::Writing => {}
        }
    }

    pub fn tick(&mut self, seconds: f64) {
        if let Some(meeting) = self.live_mut() {
            meeting.heard += seconds;
        }
    }

    pub fn mark(&mut self) {
        let can_mark = matches!(self.phase, Phase::Recording | Phase::Paused);
        if !can_mark {
            return;
        }
        let Some(meeting) = self.live_mut() else {
            return;
        };
        let at = meeting.heard as u32;
        if !meeting.marks.contains(&at) {
            meeting.marks.push(at);
        }
        let time = clock_of(meeting.heard);
        self.message = format!("Moment marked at {time}");
    }

    pub fn stop(&mut self) {
        let can_stop = matches!(self.phase, Phase::Recording | Phase::Paused);
        if can_stop {
            self.phase = Phase::Writing;
            self.message = "Recording stopped. Writing the summary.".to_string();
        }
    }

    pub fn finish(&mut self) {
        if let Some(meeting) = self.live_mut() {
            let talk = meeting.talk;
            meeting.is_finished = true;
            meeting.when = "Today";
            meeting.actions = actions_heard(talk, meeting.points().len());
        }
        self.live = None;
        self.phase = Phase::Idle;
        self.message = "The summary is ready".to_string();
    }

    pub fn discard(&mut self) {
        self.is_discarding = false;
        let Some(id) = self.live.take() else {
            return;
        };
        self.meetings.retain(|meeting| meeting.id != id);
        self.phase = Phase::Idle;
        self.message = "Recording discarded".to_string();
        if let Some(meeting) = self.meetings.first() {
            self.show(meeting.id);
        }
    }

    pub fn rename(&mut self, title: String) {
        if let Some(meeting) = self.meeting_mut(self.open) {
            meeting.title = title;
        }
    }

    pub fn toggle_speaker(&mut self, speaker: usize) {
        let is_chosen = self.speaker == Some(speaker);
        self.speaker = (!is_chosen).then_some(speaker);
        self.focused = None;
    }

    pub fn focus_moment(&mut self, at: u32) {
        self.speaker = None;
        self.focused = Some(at);
        self.tab = Tab::Transcript;
    }

    pub fn toggle_action(&mut self, id: usize) {
        let Some(meeting) = self.meeting_mut(self.open) else {
            return;
        };
        if let Some(action) = meeting.actions.get_mut(id) {
            action.is_done = !action.is_done;
        }
    }

    pub fn invite(&mut self, email: &str) {
        let email = email.trim().to_lowercase();
        self.message = format!("{email} can now read this meeting");
        if let Some(meeting) = self.meeting_mut(self.open) {
            meeting.guests.push(email);
        }
    }

    pub fn uninvite(&mut self, email: &str) {
        if let Some(meeting) = self.meeting_mut(self.open) {
            meeting.guests.retain(|guest| guest != email);
        }
    }

    pub fn set_link(&mut self, is_on: bool) {
        if let Some(meeting) = self.meeting_mut(self.open) {
            meeting.is_link_on = is_on;
        }
    }
}
