use ndekoui_gpui::prelude::*;

use super::data::{HABITS, first_days};

pub const WEEK: usize = 7;

const HIGHEST_STEPS: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HabitKind {
    Water,
    Walk,
    Read,
    Stretch,
    Screens,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Habit {
    pub kind: HabitKind,
    pub name: &'static str,
    pub unit: &'static str,
    pub step: u32,
    pub target: u32,
    pub weekly: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Bright,
    Good,
    Calm,
    Low,
    Tired,
}

pub const MOODS: [Mood; 5] = [Mood::Bright, Mood::Good, Mood::Calm, Mood::Low, Mood::Tired];

impl Mood {
    pub fn label(self) -> &'static str {
        match self {
            Self::Bright => "Bright",
            Self::Good => "Good",
            Self::Calm => "Calm",
            Self::Low => "Low",
            Self::Tired => "Tired",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Energy {
    Low,
    Fair,
    High,
}

pub const ENERGIES: [Energy; 3] = [Energy::Low, Energy::Fair, Energy::High];

impl Energy {
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Fair => "Fair",
            Self::High => "High",
        }
    }

    pub fn named(label: &str) -> Self {
        let mut energies = ENERGIES.into_iter();
        let found = energies.find(|energy| energy.label() == label);
        found.unwrap_or(Self::Fair)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Day {
    pub name: &'static str,
    pub date: u32,
    pub amounts: [u32; 5],
    pub sleep: f64,
    pub mood: Option<Mood>,
    pub energy: Energy,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub mood: Option<Mood>,
    pub sleep: f64,
    pub energy: Energy,
    pub note: String,
}

impl Entry {
    fn of(day: &Day) -> Self {
        Self {
            mood: day.mood,
            sleep: day.sleep,
            energy: day.energy,
            note: day.note.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Today,
    Trends,
    Goals,
}

pub const VIEWS: [View; 3] = [View::Today, View::Trends, View::Goals];

impl View {
    pub fn label(self) -> &'static str {
        match self {
            Self::Today => "Day",
            Self::Trends => "Trends",
            Self::Goals => "Goals",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TrendBar {
    pub day: usize,
    pub name: &'static str,
    pub value: String,
    pub share: f64,
    pub is_met: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Journal {
    days: Vec<Day>,
    pub habits: [Habit; 5],
    pub selected: usize,
    pub view: View,
    pub metric: Option<usize>,
    pub draft: Entry,
    pub is_editing: bool,
    pub error: Option<String>,
    pub spoken: String,
}

fn unit_of(value: f64, unit: &'static str) -> &'static str {
    let is_one = value == 1.0;
    if !is_one {
        return unit;
    }
    match unit {
        "glasses" => "glass",
        "minutes" => "minute",
        "pages" => "page",
        "hours" => "hour",
        _ => unit,
    }
}

impl Habit {
    pub fn amount_text(&self, amount: u32) -> String {
        let unit = unit_of(f64::from(amount), self.unit);
        format!("{amount} {unit}")
    }

    fn highest(&self) -> u32 {
        self.step * HIGHEST_STEPS
    }

    pub fn is_highest(&self) -> bool {
        self.target == self.highest()
    }
}

impl Journal {
    pub fn new() -> Self {
        let days = first_days();
        let selected = days.len() - 1;
        let draft = Entry::of(&days[selected]);
        Self {
            days,
            habits: HABITS,
            selected,
            view: View::Today,
            metric: None,
            draft,
            is_editing: true,
            error: None,
            spoken: String::new(),
        }
    }

    pub fn day(&self) -> Day {
        self.days[self.selected].clone()
    }

    pub fn is_today(&self) -> bool {
        self.selected == self.days.len() - 1
    }

    pub fn day_title(&self) -> String {
        if self.is_today() {
            return "Today".to_string();
        }
        let day = &self.days[self.selected];
        format!("{} {} March", day.name, day.date)
    }

    fn first_shown(&self) -> usize {
        self.days.len() - WEEK
    }

    pub fn week(&self) -> Vec<(usize, Day)> {
        let days = self.days.iter().cloned().enumerate();
        days.skip(self.first_shown()).collect()
    }

    pub fn select(&mut self, day: usize) {
        if day != self.selected {
            self.open(day);
        }
    }

    fn open(&mut self, day: usize) {
        self.selected = day;
        self.draft = Entry::of(&self.days[day]);
        self.is_editing = self.draft.mood.is_none();
        self.error = None;
        self.spoken = self.day_title();
    }

    pub fn move_by(&mut self, step: isize) {
        let last = self.days.len() - 1;
        let first = self.first_shown();
        let next = self.selected.saturating_add_signed(step);
        self.select(next.clamp(first, last));
    }

    fn is_met(&self, day: usize, habit: usize) -> bool {
        self.days[day].amounts[habit] >= self.habits[habit].target
    }

    pub fn met_count(&self, day: usize) -> usize {
        let habits = 0..self.habits.len();
        habits.filter(|habit| self.is_met(day, *habit)).count()
    }

    pub fn amount(&self, habit: usize) -> u32 {
        self.days[self.selected].amounts[habit]
    }

    pub fn share(&self, habit: usize) -> f64 {
        let target = f64::from(self.habits[habit].target);
        let share = f64::from(self.amount(habit)) / target;
        share.min(1.0)
    }

    pub fn has_met(&self, habit: usize) -> bool {
        self.is_met(self.selected, habit)
    }

    pub fn add(&mut self, habit: usize) {
        let was_met = self.has_met(habit);
        let step = self.habits[habit].step;
        self.days[self.selected].amounts[habit] += step;
        if !was_met && self.has_met(habit) {
            self.spoken = format!("{} reached", self.habits[habit].name);
        }
    }

    pub fn remove(&mut self, habit: usize) {
        let step = self.habits[habit].step;
        let amount = self.amount(habit);
        self.days[self.selected].amounts[habit] = amount.saturating_sub(step);
    }

    pub fn streak(&self, habit: usize) -> usize {
        let last = self.days.len() - 1;
        let before = (0..last).rev();
        let run = before.take_while(|day| self.is_met(*day, habit)).count();
        if self.is_met(last, habit) {
            return run + 1;
        }
        run
    }

    pub fn week_count(&self, habit: usize) -> usize {
        let days = self.first_shown()..self.days.len();
        days.filter(|day| self.is_met(*day, habit)).count()
    }

    pub fn week_marks(&self, habit: usize) -> Vec<bool> {
        let days = self.first_shown()..self.days.len();
        days.map(|day| self.is_met(day, habit)).collect()
    }

    pub fn change_target(&mut self, habit: usize, is_more: bool) {
        let habit = &mut self.habits[habit];
        let lower = habit.target.saturating_sub(habit.step).max(habit.step);
        let higher = (habit.target + habit.step).min(habit.highest());
        habit.target = lower;
        if is_more {
            habit.target = higher;
        }
        self.spoken = format!("{}: {} a day", habit.name, habit.amount_text(habit.target));
    }

    pub fn change_weekly(&mut self, habit: usize, label: &str) {
        let habit = &mut self.habits[habit];
        habit.weekly = label.parse().unwrap_or(habit.weekly);
    }

    pub fn save(&mut self) {
        if self.draft.mood.is_none() {
            self.error = Some("Pick the word that fits best".to_string());
            return;
        }
        let day = &mut self.days[self.selected];
        day.mood = self.draft.mood;
        day.sleep = self.draft.sleep;
        day.energy = self.draft.energy;
        day.note = self.draft.note.trim().to_string();
        self.error = None;
        self.is_editing = false;
        self.spoken = "Entry saved".to_string();
    }

    pub fn pick_mood(&mut self, label: &str) {
        let mut moods = MOODS.into_iter();
        self.draft.mood = moods.find(|mood| mood.label() == label);
        self.error = None;
    }

    pub fn cancel(&mut self) {
        self.open(self.selected);
    }

    fn metric_value(&self, day: usize) -> f64 {
        let day = &self.days[day];
        self.metric
            .map_or(day.sleep, |habit| f64::from(day.amounts[habit]))
    }

    pub fn metric_target(&self) -> Option<u32> {
        let habit = self.metric?;
        Some(self.habits[habit].target)
    }

    fn metric_unit(&self) -> &'static str {
        self.metric.map_or("hours", |habit| self.habits[habit].unit)
    }

    fn ceiling(&self) -> f64 {
        let values = (0..self.days.len()).map(|day| self.metric_value(day));
        let highest = values.fold(1.0, f64::max);
        let target = self.metric_target().map_or(0.0, f64::from);
        highest.max(target)
    }

    pub fn bars(&self) -> Vec<TrendBar> {
        let ceiling = self.ceiling();
        let days = self.days.iter().enumerate();
        let bars = days.map(|(index, day)| {
            let value = self.metric_value(index);
            let unit = unit_of(value, self.metric_unit());
            let is_met = self.metric.is_none_or(|habit| self.is_met(index, habit));
            TrendBar {
                day: index,
                name: day.name,
                value: format!("{value} {unit}"),
                share: value / ceiling,
                is_met,
            }
        });
        bars.collect()
    }

    pub fn target_share(&self) -> Option<f64> {
        let target = f64::from(self.metric_target()?);
        Some(target / self.ceiling())
    }

    fn average(&self, from: usize, to: usize) -> f64 {
        let total = (from..to).map(|day| self.metric_value(day)).sum::<f64>();
        total / (to - from) as f64
    }

    pub fn average_text(&self) -> String {
        let average = self.average(self.first_shown(), self.days.len());
        format!("{average:.1} {}", self.metric_unit())
    }

    pub fn change_text(&self) -> String {
        let first = self.first_shown();
        let now = self.average(first, self.days.len());
        let before = self.average(first - WEEK, first);
        let change = now - before;
        if change.abs() < 0.05 {
            return "Same as the 7 days before".to_string();
        }
        if change > 0.0 {
            return format!("{change:.1} more than the 7 days before");
        }
        format!("{:.1} less than the 7 days before", change.abs())
    }

    pub fn press_key(&mut self, key: &str) {
        match key {
            "[" => self.move_by(-1),
            "]" => self.move_by(1),
            "1" => self.add(0),
            "2" => self.add(1),
            "3" => self.add(2),
            "4" => self.add(3),
            "5" => self.add(4),
            _ => {}
        }
    }
}

pub fn streak_text_of(count: usize) -> String {
    if count == 0 {
        return "Starts again today".to_string();
    }
    if count == 1 {
        return "1 day in a row".to_string();
    }
    format!("{count} days in a row")
}

pub fn height_of(share: f64) -> Look {
    let percent = share * 100.0;
    Look::new().bottom(relative(percent as f32 / 100.0))
}

pub fn fill_of(share: f64) -> Look {
    Look::new().scale_x(share as f32)
}

pub fn column_of(share: f64) -> Look {
    Look::new().scale_y(share as f32)
}
