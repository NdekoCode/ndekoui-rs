const DAYS_IN_MONTH: i64 = 30;

const DAYS_LEFT: i64 = 18;

const FEWEST_SEATS: u32 = 6;

const MOST_SEATS: u32 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Starter,
    Team,
    Studio,
}

pub const PLANS: [Plan; 3] = [Plan::Starter, Plan::Team, Plan::Studio];

impl Plan {
    pub fn label(self) -> &'static str {
        match self {
            Self::Starter => "Starter",
            Self::Team => "Team",
            Self::Studio => "Studio",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Starter => "5 projects, 10 GB",
            Self::Team => "Unlimited projects, 200 GB",
            Self::Studio => "Client access, 1 TB",
        }
    }

    fn cents(self) -> i64 {
        match self {
            Self::Starter => 600,
            Self::Team => 1_200,
            Self::Studio => 2_200,
        }
    }

    pub fn named(label: &str) -> Option<Self> {
        let mut plans = PLANS.into_iter();
        plans.find(|plan| plan.label() == label)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub plan: Plan,
    pub seats: u32,
    pub is_yearly: bool,
}

impl Order {
    pub fn seat_cents(self) -> i64 {
        if self.is_yearly {
            return self.plan.cents() * 8 / 10;
        }
        self.plan.cents()
    }

    pub fn month_cents(self) -> i64 {
        self.seat_cents() * i64::from(self.seats)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Paid,
    Failed,
    Retrying,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invoice {
    pub number: String,
    pub date: &'static str,
    pub cents: i64,
    pub standing: Standing,
}

fn invoice(
    number: impl Into<String>,
    date: &'static str,
    cents: i64,
    standing: Standing,
) -> Invoice {
    Invoice {
        number: number.into(),
        date,
        cents,
        standing,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Billing {
    current: Order,
    pub draft: Order,
    pub invoices: Vec<Invoice>,
    pub is_paying: bool,
    pub spoken: String,
}

impl Billing {
    pub fn new() -> Self {
        let current = Order {
            plan: Plan::Team,
            seats: 8,
            is_yearly: false,
        };
        Self {
            current,
            draft: current,
            invoices: vec![
                invoice("LM-0412", "1 December", 9_600, Standing::Failed),
                invoice("LM-0398", "1 November", 9_600, Standing::Paid),
                invoice("LM-0371", "1 October", 8_400, Standing::Paid),
                invoice("LM-0345", "1 September", 8_400, Standing::Paid),
            ],
            is_paying: false,
            spoken: String::new(),
        }
    }

    pub fn is_changed(&self) -> bool {
        self.current != self.draft
    }

    pub fn is_current(&self, plan: Plan) -> bool {
        self.current.plan == plan
    }

    pub fn can_add_seat(&self) -> bool {
        self.draft.seats < MOST_SEATS
    }

    pub fn can_remove_seat(&self) -> bool {
        self.draft.seats > FEWEST_SEATS
    }

    pub fn add_seat(&mut self) {
        self.draft.seats = (self.draft.seats + 1).min(MOST_SEATS);
    }

    pub fn remove_seat(&mut self) {
        self.draft.seats = self.draft.seats.saturating_sub(1).max(FEWEST_SEATS);
    }

    pub fn credit(&self) -> i64 {
        self.current.month_cents() * DAYS_LEFT / DAYS_IN_MONTH
    }

    fn first_charge(&self) -> i64 {
        if self.draft.is_yearly && !self.current.is_yearly {
            return self.draft.month_cents() * 12;
        }
        self.draft.month_cents() * DAYS_LEFT / DAYS_IN_MONTH
    }

    pub fn lines(&self) -> Vec<(&'static str, i64)> {
        let charge = self.first_charge();
        let credit = self.credit();
        vec![
            (charge_label_of(self.draft.is_yearly), charge),
            ("Credit for the 18 days already paid", -credit),
        ]
    }

    pub fn due(&self) -> i64 {
        let difference = self.first_charge() - self.credit();
        difference.max(0)
    }

    pub fn pay_label(&self) -> String {
        if self.is_paying {
            return "Paying".to_string();
        }
        let due = self.due();
        if due == 0 {
            return "Change my plan".to_string();
        }
        format!("Pay {}", money_of(due))
    }

    pub fn pay(&mut self) {
        self.is_paying = true;
    }

    pub fn settle(&mut self) {
        if !self.is_paying {
            return;
        }
        let due = self.due();
        self.is_paying = false;
        self.current = self.draft;
        if due > 0 {
            let number = 412 + self.invoices.len();
            let paid = invoice(format!("LM-0{number}"), "Today", due, Standing::Paid);
            self.invoices.insert(0, paid);
        }
        self.spoken = format!(
            "{} plan, {} seats",
            self.current.plan.label(),
            self.current.seats
        );
    }

    pub fn discard(&mut self) {
        self.draft = self.current;
    }

    pub fn failed(&self) -> Option<Invoice> {
        let mut invoices = self.invoices.iter();
        let found = invoices.find(|invoice| invoice.standing != Standing::Paid);
        found.cloned()
    }

    pub fn is_retrying(&self) -> bool {
        let mut invoices = self.invoices.iter();
        invoices.any(|invoice| invoice.standing == Standing::Retrying)
    }

    fn move_standing(&mut self, from: Standing, to: Standing) {
        let mut invoices = self.invoices.iter_mut();
        if let Some(invoice) = invoices.find(|invoice| invoice.standing == from) {
            invoice.standing = to;
        }
    }

    pub fn retry(&mut self) {
        self.move_standing(Standing::Failed, Standing::Retrying);
    }

    pub fn finish_retry(&mut self) {
        self.move_standing(Standing::Retrying, Standing::Paid);
        self.spoken = "The December invoice is paid".to_string();
    }
}

fn charge_label_of(is_yearly: bool) -> &'static str {
    if is_yearly {
        return "New plan, from today";
    }
    "New plan, until 1 January"
}

pub fn money_of(cents: i64) -> String {
    let size = cents.abs();
    let dollars = size / 100;
    let rest = size % 100;
    let sign = sign_of(cents);
    format!("{sign}${dollars}.{rest:02}")
}

fn sign_of(cents: i64) -> &'static str {
    if cents < 0 {
        return "-";
    }
    ""
}
