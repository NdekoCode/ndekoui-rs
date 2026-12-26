use super::data::{Record, first_records};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Inbox,
    Customers,
    Reports,
}

pub const AREAS: [Area; 3] = [Area::Inbox, Area::Customers, Area::Reports];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Unassigned,
    Mine,
    Waiting,
    Solved,
    Active,
    Trials,
    Renewals,
    Weekly,
    Monthly,
}

impl Area {
    pub fn label(self) -> &'static str {
        match self {
            Self::Inbox => "Inbox",
            Self::Customers => "Customers",
            Self::Reports => "Reports",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Inbox => "Questions waiting for the team",
            Self::Customers => "Who writes to you, and why",
            Self::Reports => "Sent to the team every week",
        }
    }

    pub fn views(self) -> &'static [View] {
        match self {
            Self::Inbox => &[View::Unassigned, View::Mine, View::Waiting, View::Solved],
            Self::Customers => &[View::Active, View::Trials, View::Renewals],
            Self::Reports => &[View::Weekly, View::Monthly],
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Inbox => 0,
            Self::Customers => 1,
            Self::Reports => 2,
        }
    }
}

impl View {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unassigned => "Unassigned",
            Self::Mine => "Assigned to me",
            Self::Waiting => "Waiting for a reply",
            Self::Solved => "Solved",
            Self::Active => "Active",
            Self::Trials => "On trial",
            Self::Renewals => "Renewing soon",
            Self::Weekly => "Weekly",
            Self::Monthly => "Monthly",
        }
    }

    pub fn step(self) -> Option<Step> {
        match self {
            Self::Unassigned => Some(Step::new("Take it", Self::Mine)),
            Self::Mine => Some(Step::new("Mark solved", Self::Solved)),
            Self::Waiting => Some(Step::new("Mark solved", Self::Solved)),
            Self::Solved => Some(Step::new("Reopen", Self::Mine)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub label: &'static str,
    pub target: View,
}

impl Step {
    fn new(label: &'static str, target: View) -> Self {
        Self { label, target }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Desk {
    pub area: Area,
    open_views: [View; 3],
    pub query: String,
    pub records: Vec<Record>,
    pub spoken: String,
}

impl Desk {
    pub fn new() -> Self {
        Self {
            area: Area::Inbox,
            open_views: [View::Unassigned, View::Active, View::Weekly],
            query: String::new(),
            records: first_records(),
            spoken: String::new(),
        }
    }

    pub fn view(&self) -> View {
        self.open_views[self.area.index()]
    }

    pub fn open_area(&mut self, area: Area) {
        self.area = area;
        self.query.clear();
    }

    pub fn open_view(&mut self, view: View) {
        self.open_views[self.area.index()] = view;
        self.query.clear();
    }

    pub fn count(&self, view: View) -> usize {
        let records = self.records.iter();
        records.filter(|record| record.view == view).count()
    }

    pub fn shown(&self) -> Vec<Record> {
        let view = self.view();
        let wanted = self.query.trim().to_lowercase();
        let records = self.records.iter();
        let shown = records.filter(|record| {
            let is_here = record.view == view;
            is_here && record.matches(&wanted)
        });
        shown.cloned().collect()
    }

    pub fn move_on(&mut self, id: u32) {
        let mut records = self.records.iter_mut();
        let Some(record) = records.find(|record| record.id == id) else {
            return;
        };
        let Some(step) = record.view.step() else {
            return;
        };
        record.view = step.target;
        self.spoken = format!("{} is now in {}", record.title, step.target.label());
    }
}

pub fn count_text_of(count: usize) -> String {
    if count == 1 {
        return "1 item".to_string();
    }
    format!("{count} items")
}
