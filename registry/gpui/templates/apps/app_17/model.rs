use crate::components::ui::badge::BadgeVariant;

use super::data::{REASONS, first_payments, first_payouts};
use super::money::{cents_of, money_of, plain_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Payments,
    Disputes,
    Payouts,
}

pub const TABS: [Tab; 3] = [Tab::Payments, Tab::Disputes, Tab::Payouts];

impl Tab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Payments => "Payments",
            Self::Disputes => "Disputes",
            Self::Payouts => "Payouts",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Paid,
    Pending,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Open,
    Sent,
    Accepted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dispute {
    pub reason: &'static str,
    pub due: &'static str,
    pub stage: Stage,
    pub sent: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub title: String,
    pub note: String,
    pub time: &'static str,
}

impl Event {
    pub fn new(title: &str, note: &str, time: &'static str) -> Self {
        Self {
            title: title.to_string(),
            note: note.to_string(),
            time,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Payment {
    pub id: u32,
    pub who: &'static str,
    pub what: &'static str,
    pub cents: i64,
    pub refunded: i64,
    pub fee: i64,
    pub state: State,
    pub method: &'static str,
    pub time: &'static str,
    pub dispute: Option<Dispute>,
    pub events: Vec<Event>,
}

impl Payment {
    pub fn left(&self) -> i64 {
        self.cents - self.refunded
    }

    fn has_stage(&self, stage: Stage) -> bool {
        let dispute = self.dispute.as_ref();
        dispute.is_some_and(|dispute| dispute.stage == stage)
    }

    pub fn is_contested(&self) -> bool {
        self.has_stage(Stage::Open) || self.has_stage(Stage::Sent)
    }

    pub fn can_refund(&self) -> bool {
        let is_paid = self.state == State::Paid;
        is_paid && self.left() > 0 && !self.is_contested()
    }

    pub fn status(&self) -> (&'static str, BadgeVariant) {
        if self.has_stage(Stage::Open) {
            return ("Disputed", BadgeVariant::Warning);
        }
        if self.has_stage(Stage::Sent) {
            return ("In review", BadgeVariant::Info);
        }
        if self.left() == 0 {
            return ("Refunded", BadgeVariant::Secondary);
        }
        if self.refunded > 0 {
            return ("Part refunded", BadgeVariant::Secondary);
        }
        match self.state {
            State::Paid => ("Paid", BadgeVariant::Success),
            State::Pending => ("Pending", BadgeVariant::Info),
            State::Failed => ("Failed", BadgeVariant::Destructive),
        }
    }

    pub fn awaited(&self) -> Option<&'static str> {
        if self.state == State::Pending {
            return Some("Waiting for the bank");
        }
        if self.has_stage(Stage::Sent) {
            return Some("Decision of the bank");
        }
        None
    }

    fn matches(&self, wanted: &str) -> bool {
        let who = self.who.to_lowercase();
        let what = self.what.to_lowercase();
        let is_named = who.contains(wanted) || what.contains(wanted);
        is_named || self.id.to_string().contains(wanted)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Payout {
    pub id: u32,
    pub day: &'static str,
    pub cents: i64,
    pub has_arrived: bool,
}

impl Payout {
    pub const fn new(id: u32, day: &'static str, cents: i64, has_arrived: bool) -> Self {
        Self {
            id,
            day,
            cents,
            has_arrived,
        }
    }
}

pub const FILTERS: [&str; 5] = ["All", "Paid", "Pending", "Refunded", "Failed"];

#[derive(Clone, Debug, PartialEq)]
pub struct Console {
    payments: Vec<Payment>,
    pub payouts: Vec<Payout>,
    pub available: i64,
    pub tab: Tab,
    pub selected: Option<u32>,
    pub has_picked: bool,
    proofs: Vec<(u32, &'static str)>,
    pub query: String,
    pub filter: String,
    pub is_refunding: bool,
    pub is_accepting: bool,
    pub is_paying_out: bool,
    pub amount: String,
    pub reason: String,
    pub error: Option<String>,
    pub spoken: String,
}

impl Console {
    pub fn new() -> Self {
        Self {
            payments: first_payments(),
            payouts: first_payouts(),
            available: 136_240,
            tab: Tab::Payments,
            selected: Some(4021),
            has_picked: false,
            proofs: Vec::new(),
            query: String::new(),
            filter: FILTERS[0].to_string(),
            is_refunding: false,
            is_accepting: false,
            is_paying_out: false,
            amount: String::new(),
            reason: REASONS[0].to_string(),
            error: None,
            spoken: String::new(),
        }
    }

    pub fn open_tab(&mut self, label: &str) {
        let mut tabs = TABS.into_iter();
        let found = tabs.find(|tab| tab.label() == label);
        self.tab = found.unwrap_or(Tab::Payments);
        self.query.clear();
        if self.tab == Tab::Payouts {
            self.selected = None;
        }
    }

    fn is_in_filter(&self, payment: &Payment) -> bool {
        let (status, _) = payment.status();
        match self.filter.as_str() {
            "All" => true,
            "Refunded" => payment.refunded > 0,
            filter => status == filter,
        }
    }

    fn is_listed(&self, payment: &Payment) -> bool {
        if self.tab == Tab::Disputes {
            return payment.dispute.is_some();
        }
        self.is_in_filter(payment)
    }

    pub fn shown(&self) -> Vec<Payment> {
        let wanted = self.query.trim().to_lowercase();
        let payments = self.payments.iter();
        let shown = payments.filter(|payment| self.is_listed(payment) && payment.matches(&wanted));
        shown.cloned().collect()
    }

    pub fn pick(&mut self, id: u32) {
        self.selected = Some(id);
        self.has_picked = true;
    }

    pub fn current(&self) -> Option<Payment> {
        let id = self.selected?;
        let mut payments = self.payments.iter();
        payments.find(|payment| payment.id == id).cloned()
    }

    fn change_current(&mut self, change: impl FnOnce(&mut Payment)) {
        let selected = self.selected;
        let mut payments = self.payments.iter_mut();
        if let Some(payment) = payments.find(|payment| Some(payment.id) == selected) {
            change(payment);
        }
    }

    pub fn held(&self) -> i64 {
        let payments = self.payments.iter();
        let contested = payments.filter(|payment| payment.is_contested());
        contested.map(|payment| payment.cents).sum()
    }

    pub fn on_the_way(&self) -> i64 {
        let payouts = self.payouts.iter();
        let moving = payouts.filter(|payout| !payout.has_arrived);
        moving.map(|payout| payout.cents).sum()
    }

    pub fn open_disputes(&self) -> usize {
        let payments = self.payments.iter();
        let open = payments.filter(|payment| payment.has_stage(Stage::Open));
        open.count()
    }

    pub fn move_by(&mut self, step: isize) {
        let shown = self.shown();
        if shown.is_empty() || self.tab == Tab::Payouts {
            return;
        }
        let place = shown
            .iter()
            .position(|payment| Some(payment.id) == self.selected);
        let Some(place) = place else {
            self.selected = Some(shown[0].id);
            return;
        };
        let last = shown.len() - 1;
        let next = place.saturating_add_signed(step).min(last);
        self.selected = Some(shown[next].id);
    }

    pub fn ask_refund(&mut self) {
        let Some(payment) = self.current() else {
            return;
        };
        if !payment.can_refund() {
            return;
        }
        self.amount = plain_of(payment.left());
        self.reason = REASONS[0].to_string();
        self.error = None;
        self.is_refunding = true;
    }

    pub fn change_amount(&mut self, amount: String) {
        self.amount = amount;
        self.error = None;
    }

    fn amount_error(&self, cents: Option<i64>, left: i64) -> Option<String> {
        let Some(cents) = cents else {
            return Some("Write an amount such as 25.00".to_string());
        };
        if cents == 0 {
            return Some("The amount is zero".to_string());
        }
        if cents > left {
            return Some(format!("At most {} can go back", money_of(left)));
        }
        if cents > self.available {
            return Some(format!(
                "The balance only covers {}",
                money_of(self.available)
            ));
        }
        None
    }

    pub fn refund(&mut self) {
        let Some(payment) = self.current() else {
            return;
        };
        let cents = cents_of(&self.amount);
        self.error = self.amount_error(cents, payment.left());
        if self.error.is_some() {
            return;
        }
        let cents = cents.unwrap_or_default();
        let title = format!("{} refunded", money_of(cents));
        let event = Event::new(&title, &self.reason, "Now");
        self.change_current(|payment| {
            payment.refunded += cents;
            payment.events.push(event);
        });
        self.available -= cents;
        self.is_refunding = false;
        self.spoken = format!("{title} to {}", payment.who);
    }

    pub fn toggle_proof(&mut self, proof: &'static str) {
        let Some(id) = self.selected else {
            return;
        };
        if self.has_proof(proof) {
            self.proofs.retain(|kept| *kept != (id, proof));
            return;
        }
        self.proofs.push((id, proof));
    }

    pub fn has_proof(&self, proof: &'static str) -> bool {
        let proofs = self.proofs.iter();
        let mut own = proofs.filter(|(id, _)| Some(*id) == self.selected);
        own.any(|(_, kept)| *kept == proof)
    }

    pub fn proof_count(&self) -> usize {
        let proofs = self.proofs.iter();
        let own = proofs.filter(|(id, _)| Some(*id) == self.selected);
        own.count()
    }

    pub fn send_proofs(&mut self) {
        let count = self.proof_count();
        if count == 0 {
            return;
        }
        self.change_current(|payment| {
            let Some(dispute) = payment.dispute.as_mut() else {
                return;
            };
            dispute.stage = Stage::Sent;
            dispute.sent = count;
            let note = documents_of(count);
            payment.events.push(Event::new("Answer sent", &note, "Now"));
        });
        self.spoken = "Your answer went to the bank".to_string();
    }

    pub fn accept_dispute(&mut self) {
        self.is_accepting = false;
        self.change_current(|payment| {
            let Some(dispute) = payment.dispute.as_mut() else {
                return;
            };
            dispute.stage = Stage::Accepted;
            payment.refunded = payment.cents;
            let note = "The customer gets everything back";
            payment
                .events
                .push(Event::new("Dispute accepted", note, "Now"));
        });
        self.spoken = "Dispute accepted".to_string();
    }

    pub fn pay_out(&mut self) {
        self.is_paying_out = false;
        if self.available == 0 {
            return;
        }
        let highest = self.payouts.iter().map(|payout| payout.id).max();
        let id = highest.unwrap_or_default() + 1;
        let payout = Payout::new(id, "Arrives Thursday", self.available, false);
        self.payouts.insert(0, payout);
        self.spoken = format!("{} is on its way", money_of(self.available));
        self.available = 0;
    }

    pub fn has_dialog(&self) -> bool {
        self.is_refunding || self.is_accepting || self.is_paying_out
    }

    pub fn press_key(&mut self, key: &str) {
        if self.has_dialog() {
            return;
        }
        match key {
            "j" | "J" => self.move_by(1),
            "k" | "K" => self.move_by(-1),
            "r" | "R" => self.ask_refund(),
            _ => {}
        }
    }
}

pub fn documents_of(count: usize) -> String {
    if count == 1 {
        return "1 document".to_string();
    }
    format!("{count} documents")
}
