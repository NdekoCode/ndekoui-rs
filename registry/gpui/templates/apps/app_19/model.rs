use ndekoui_gpui::prelude::*;

use super::data::{ANYTHING, first_runs};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Approval {
    pub title: &'static str,
    pub details: &'static [&'static str],
    pub yes: &'static str,
    pub refused: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Output {
    pub name: &'static str,
    pub lines: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub title: &'static str,
    pub lines: &'static [&'static str],
    pub approval: Option<Approval>,
    pub output: Option<Output>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub steps: &'static [Step],
    pub result: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    Ready,
    Running,
    Waiting,
    Paused,
    Stopped,
    Done,
}

impl RunState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ready => "Not started",
            Self::Running => "Working",
            Self::Waiting => "Needs you",
            Self::Paused => "Paused",
            Self::Stopped => "Stopped",
            Self::Done => "Done",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    Ahead,
    Active,
    Waiting,
    Done,
    Skipped,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepView {
    pub title: &'static str,
    pub state: StepState,
    pub lines: Vec<&'static str>,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub id: u32,
    pub title: String,
    plan: Plan,
    pub state: RunState,
    step: usize,
    line: usize,
    is_allowed: bool,
    skipped: Vec<usize>,
    notes: Vec<(usize, String)>,
}

impl Run {
    pub fn new(id: u32, title: &str, plan: Plan) -> Self {
        Self {
            id,
            title: title.to_string(),
            plan,
            state: RunState::Ready,
            step: 0,
            line: 0,
            is_allowed: false,
            skipped: Vec::new(),
            notes: Vec::new(),
        }
    }

    pub fn at(self, step: usize, state: RunState) -> Self {
        Self {
            step,
            state,
            ..self
        }
    }

    pub fn step_count(&self) -> usize {
        self.plan.steps.len()
    }

    pub fn progress_text(&self) -> String {
        format!("{} of {} steps", self.step, self.step_count())
    }

    pub fn share_style(&self) -> Look {
        let share = self.step as f64 / self.step_count() as f64;
        Look::new().scale_x(share as f32)
    }

    pub fn approval(&self) -> Option<Approval> {
        if self.state != RunState::Waiting {
            return None;
        }
        let step = self.plan.steps.get(self.step)?;
        step.approval
    }

    pub fn result(&self) -> Option<&'static str> {
        if self.state != RunState::Done {
            return None;
        }
        let refused = self.refused_result();
        Some(refused.unwrap_or(self.plan.result))
    }

    fn refused_result(&self) -> Option<&'static str> {
        let index = *self.skipped.first()?;
        let step = self.plan.steps.get(index)?;
        let approval = step.approval?;
        Some(approval.refused)
    }

    pub fn outputs(&self) -> Vec<Output> {
        let steps = self.plan.steps.iter().take(self.step);
        steps.filter_map(|step| step.output).collect()
    }

    fn step_state(&self, index: usize) -> StepState {
        if self.skipped.contains(&index) {
            return StepState::Skipped;
        }
        if index < self.step {
            return StepState::Done;
        }
        if index > self.step {
            return StepState::Ahead;
        }
        match self.state {
            RunState::Waiting => StepState::Waiting,
            RunState::Ready => StepState::Ahead,
            _ => StepState::Active,
        }
    }

    pub fn step_view(&self, index: usize) -> Option<StepView> {
        let step = self.plan.steps.get(index)?;
        let state = self.step_state(index);
        let shown = match state {
            StepState::Done => step.lines.len(),
            StepState::Active => self.line,
            _ => 0,
        };
        let notes = self.notes.iter();
        let own = notes.filter(|(at, _)| *at == index);
        Some(StepView {
            title: step.title,
            state,
            lines: step.lines.iter().take(shown).copied().collect(),
            notes: own.map(|(_, note)| note.clone()).collect(),
        })
    }

    fn tick(&mut self) -> bool {
        if self.state != RunState::Running {
            return false;
        }
        let Some(step) = self.plan.steps.get(self.step) else {
            self.state = RunState::Done;
            return true;
        };
        if step.approval.is_some() && !self.is_allowed {
            self.state = RunState::Waiting;
            return true;
        }
        if self.line < step.lines.len() {
            self.line += 1;
            return false;
        }
        self.advance();
        self.state == RunState::Done
    }

    fn advance(&mut self) {
        self.step += 1;
        self.line = 0;
        self.is_allowed = false;
        if self.step == self.step_count() {
            self.state = RunState::Done;
        }
    }

    fn allow(&mut self) {
        self.is_allowed = true;
        self.state = RunState::Running;
    }

    fn refuse(&mut self) {
        self.skipped.push(self.step);
        self.state = RunState::Running;
        self.advance();
    }

    fn restart(&mut self) {
        *self = Self::new(self.id, &self.title, self.plan).at(0, RunState::Running);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Tasks,
    Run,
    Files,
}

pub const PANES: [Pane; 3] = [Pane::Tasks, Pane::Run, Pane::Files];

impl Pane {
    pub fn label(self) -> &'static str {
        match self {
            Self::Tasks => "Tasks",
            Self::Run => "Run",
            Self::Files => "Files",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Desk {
    pub runs: Vec<Run>,
    pub selected: u32,
    pub pane: Pane,
    pub open_file: Option<&'static str>,
    pub request: String,
    pub note: String,
    pub spoken: String,
}

impl Desk {
    pub fn new() -> Self {
        Self {
            runs: first_runs(),
            selected: 1,
            pane: Pane::Run,
            open_file: None,
            request: String::new(),
            note: String::new(),
            spoken: String::new(),
        }
    }

    pub fn current(&self) -> Run {
        let mut runs = self.runs.iter();
        let found = runs.find(|run| run.id == self.selected);
        found.unwrap_or(&self.runs[0]).clone()
    }

    fn change_current(&mut self, change: impl FnOnce(&mut Run)) {
        let selected = self.selected;
        let mut runs = self.runs.iter_mut();
        if let Some(run) = runs.find(|run| run.id == selected) {
            change(run);
        }
    }

    pub fn select(&mut self, id: u32) {
        self.selected = id;
        self.pane = Pane::Run;
        self.open_file = None;
        self.note.clear();
    }

    pub fn move_by(&mut self, step: isize) {
        let place = self.runs.iter().position(|run| run.id == self.selected);
        let last = self.runs.len() - 1;
        let next = place.unwrap_or(0).saturating_add_signed(step).min(last);
        self.select(self.runs[next].id);
    }

    pub fn is_working(&self) -> bool {
        let mut runs = self.runs.iter();
        runs.any(|run| run.state == RunState::Running)
    }

    pub fn waiting_count(&self) -> usize {
        let runs = self.runs.iter();
        let waiting = runs.filter(|run| run.state == RunState::Waiting);
        waiting.count()
    }

    pub fn tick(&mut self) {
        for run in &mut self.runs {
            let has_news = run.tick();
            if has_news {
                self.spoken = format!("{}: {}", run.title, run.state.label());
            }
        }
    }

    pub fn allow(&mut self) {
        if self.current().approval().is_none() {
            return;
        }
        self.change_current(Run::allow);
        self.spoken = "Allowed, the run goes on".to_string();
    }

    pub fn refuse(&mut self) {
        if self.current().approval().is_none() {
            return;
        }
        self.change_current(Run::refuse);
        self.spoken = "Step skipped, the run goes on".to_string();
    }

    pub fn toggle_pause(&mut self) {
        let next = match self.current().state {
            RunState::Running => RunState::Paused,
            RunState::Paused | RunState::Ready => RunState::Running,
            _ => return,
        };
        self.change_current(|run| run.state = next);
        self.spoken = next.label().to_string();
    }

    pub fn stop(&mut self) {
        self.change_current(|run| run.state = RunState::Stopped);
        self.spoken = "Run stopped, its files stay".to_string();
    }

    pub fn restart(&mut self) {
        self.open_file = None;
        self.change_current(Run::restart);
        self.spoken = "Run started again".to_string();
    }

    pub fn ask(&mut self) {
        let title = self.request.trim().to_string();
        if title.is_empty() {
            return;
        }
        let highest = self.runs.iter().map(|run| run.id).max();
        let id = highest.unwrap_or_default() + 1;
        let run = Run::new(id, &title, ANYTHING).at(0, RunState::Running);
        self.runs.insert(0, run);
        self.request.clear();
        self.select(id);
    }

    pub fn can_note(&self) -> bool {
        let state = self.current().state;
        !matches!(state, RunState::Done | RunState::Stopped)
    }

    pub fn send_note(&mut self) {
        let note = self.note.trim().to_string();
        if note.is_empty() || !self.can_note() {
            return;
        }
        self.change_current(|run| run.notes.push((run.step, note)));
        self.note.clear();
        self.spoken = "Instruction added to this step".to_string();
    }

    pub fn shown_file(&self) -> Option<Output> {
        let outputs = self.current().outputs();
        let wanted = self.open_file;
        let mut files = outputs.iter();
        let found = files.find(|output| Some(output.name) == wanted);
        found.or(outputs.last()).copied()
    }

    pub fn press_key(&mut self, key: &str) {
        match key {
            "j" | "J" => self.move_by(1),
            "k" | "K" => self.move_by(-1),
            "p" | "P" => self.toggle_pause(),
            "a" | "A" => self.allow(),
            "s" | "S" => self.refuse(),
            _ => {}
        }
    }
}

pub fn waiting_text_of(count: usize) -> String {
    if count == 0 {
        return "Nothing needs you".to_string();
    }
    if count == 1 {
        return "1 task needs you".to_string();
    }
    format!("{count} tasks need you")
}
