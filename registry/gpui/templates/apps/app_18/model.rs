use ndekoui_gpui::prelude::*;

use super::data::{LESSONS, first_notes};

pub const COUNT: usize = 6;

pub const QUESTIONS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneKind {
    Fold,
    Pierce,
    Stitch,
    Press,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Question {
    pub text: &'static str,
    pub choices: [&'static str; 3],
    pub right: usize,
    pub why: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lesson {
    pub title: &'static str,
    pub about: &'static str,
    pub scene: SceneKind,
    pub duration: f64,
    pub lines: [&'static str; 4],
    pub questions: [Question; QUESTIONS],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Fresh,
    Watched,
    Done,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub id: u32,
    pub lesson: usize,
    pub at: f64,
    pub text: String,
}

impl Note {
    pub fn new(id: u32, lesson: usize, at: f64, text: &str) -> Self {
        Self {
            id,
            lesson,
            at,
            text: text.to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Progress {
    position: f64,
    is_watched: bool,
    answers: [Option<usize>; QUESTIONS],
    is_checked: bool,
}

impl Progress {
    fn finished(answers: [usize; QUESTIONS]) -> Self {
        Self {
            position: 0.0,
            is_watched: true,
            answers: answers.map(Some),
            is_checked: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Course {
    pub current: usize,
    progress: [Progress; COUNT],
    notes: Vec<Note>,
    next_note: u32,
    pub draft: String,
    pub side: String,
    pub has_captions: bool,
    pub spoken: String,
}

impl Course {
    pub fn new() -> Self {
        let mut progress = [Progress::default(); COUNT];
        progress[0] = Progress::finished([1, 0]);
        progress[1] = Progress::finished([2, 0]);
        progress[2].position = 16_000.0;
        Self {
            current: 2,
            progress,
            notes: first_notes(),
            next_note: 4,
            draft: String::new(),
            side: "lessons".to_string(),
            has_captions: true,
            spoken: String::new(),
        }
    }

    pub fn lesson(&self) -> Lesson {
        LESSONS[self.current]
    }

    pub fn position(&self) -> f64 {
        self.progress[self.current].position
    }

    pub fn open(&mut self, lesson: usize, left_at: f64) {
        self.progress[self.current].position = left_at;
        self.current = lesson;
        self.draft.clear();
        self.spoken = format!("Lesson {}, {}", lesson + 1, LESSONS[lesson].title);
        if self.progress[lesson].is_watched {
            self.progress[lesson].position = 0.0;
        }
    }

    pub fn next(&self) -> Option<usize> {
        let next = self.current + 1;
        (next < COUNT).then_some(next)
    }

    pub fn mark_watched(&mut self) {
        let progress = &mut self.progress[self.current];
        if progress.is_watched {
            return;
        }
        progress.is_watched = true;
        self.spoken = "Lesson watched, the quiz is next".to_string();
    }

    pub fn answer_of(&self, question: usize) -> Option<usize> {
        self.progress[self.current].answers[question]
    }

    pub fn answer(&mut self, question: usize, label: &str) {
        let choices = LESSONS[self.current].questions[question].choices;
        let place = choices.iter().position(|choice| *choice == label);
        self.progress[self.current].answers[question] = place;
    }

    pub fn is_checked(&self) -> bool {
        self.progress[self.current].is_checked
    }

    pub fn can_check(&self) -> bool {
        let answers = self.progress[self.current].answers;
        answers.iter().all(Option::is_some)
    }

    fn score_at(&self, lesson: usize) -> usize {
        let answers = self.progress[lesson].answers.iter();
        let pairs = answers.zip(LESSONS[lesson].questions);
        let right = pairs.filter(|(answer, question)| **answer == Some(question.right));
        right.count()
    }

    pub fn score(&self) -> usize {
        self.score_at(self.current)
    }

    pub fn check(&mut self) {
        if !self.can_check() {
            return;
        }
        self.progress[self.current].is_checked = true;
        self.spoken = result_of(self.score()).to_string();
    }

    pub fn retry(&mut self) {
        let progress = &mut self.progress[self.current];
        progress.is_checked = false;
        progress.answers = [None; QUESTIONS];
        self.spoken = "The quiz is empty again".to_string();
    }

    pub fn standing(&self, lesson: usize) -> Standing {
        let progress = self.progress[lesson];
        let has_passed = progress.is_checked && self.score_at(lesson) == QUESTIONS;
        if progress.is_watched && has_passed {
            return Standing::Done;
        }
        if progress.is_watched {
            return Standing::Watched;
        }
        Standing::Fresh
    }

    pub fn done_count(&self) -> usize {
        let lessons = 0..COUNT;
        let done = lessons.filter(|lesson| self.standing(*lesson) == Standing::Done);
        done.count()
    }

    pub fn shown_notes(&self) -> Vec<Note> {
        let notes = self.notes.iter();
        let own = notes.filter(|note| note.lesson == self.current);
        let mut own = own.cloned().collect::<Vec<_>>();
        own.sort_by(|first, second| first.at.total_cmp(&second.at));
        own
    }

    pub fn add_note(&mut self, at: f64) {
        let text = self.draft.trim().to_string();
        if text.is_empty() {
            return;
        }
        self.notes
            .push(Note::new(self.next_note, self.current, at, &text));
        self.next_note += 1;
        self.draft.clear();
        self.spoken = format!("Note kept at {}", clock_of(at));
    }

    pub fn drop_note(&mut self, id: u32) {
        self.notes.retain(|note| note.id != id);
        self.spoken = "Note deleted".to_string();
    }
}

pub fn clock_of(position: f64) -> String {
    let seconds = (position / 1_000.0) as u32;
    let minutes = seconds / 60;
    let rest = seconds % 60;
    format!("{minutes}:{rest:02}")
}

pub fn result_of(score: usize) -> &'static str {
    match score {
        0 => "None right yet, watch it once more",
        1 => "1 of 2 right, one more try",
        _ => "Both right, lesson done",
    }
}

pub fn standing_text_of(standing: Standing) -> &'static str {
    match standing {
        Standing::Fresh => "Not watched",
        Standing::Watched => "Quiz left",
        Standing::Done => "Done",
    }
}

pub fn share_of(done: usize) -> Look {
    let share = done as f64 / COUNT as f64;
    Look::new().scale_x(share as f32)
}
