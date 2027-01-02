use super::data::{
    ACCOUNTS, EVERYDAY, LAST_MONTH, MONTHS, Month, SAVINGS, STARTING_LIMITS, TODAY,
    account_name_of, starting_goals, starting_subscriptions, starting_transactions,
};
use super::format::{cents_of, count_label_of, money_of, signed_money_of};

const LIMIT_STEP: i64 = 2_500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Overview,
    Transactions,
    Budget,
    Subscriptions,
    Goals,
}

pub const PAGES: [Page; 5] = [
    Page::Overview,
    Page::Transactions,
    Page::Budget,
    Page::Subscriptions,
    Page::Goals,
];

impl Page {
    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Transactions => "Transactions",
            Self::Budget => "Budget",
            Self::Subscriptions => "Subscriptions",
            Self::Goals => "Goals",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Groceries,
    Home,
    Eating,
    Transport,
    Health,
    Fun,
    Subscriptions,
    Income,
    Transfer,
}

pub const SPENDING: [Category; 7] = [
    Category::Groceries,
    Category::Home,
    Category::Eating,
    Category::Transport,
    Category::Health,
    Category::Fun,
    Category::Subscriptions,
];

pub const CATEGORIES: [Category; 9] = [
    Category::Groceries,
    Category::Home,
    Category::Eating,
    Category::Transport,
    Category::Health,
    Category::Fun,
    Category::Subscriptions,
    Category::Income,
    Category::Transfer,
];

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Self::Groceries => "Groceries",
            Self::Home => "Home and bills",
            Self::Eating => "Eating out",
            Self::Transport => "Transport",
            Self::Health => "Health",
            Self::Fun => "Fun and gifts",
            Self::Subscriptions => "Subscriptions",
            Self::Income => "Income",
            Self::Transfer => "Transfer",
        }
    }

    pub fn from_label(label: &str) -> Option<Self> {
        let mut categories = CATEGORIES.into_iter();
        categories.find(|category| category.label() == label)
    }

    fn is_spending(self) -> bool {
        SPENDING.contains(&self)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transaction {
    pub id: u32,
    pub month: usize,
    pub day: u32,
    pub payee: String,
    pub category: Category,
    pub account: &'static str,
    pub amount: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subscription {
    pub id: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub day: u32,
    pub amount: i64,
    pub is_active: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Goal {
    pub id: &'static str,
    pub name: &'static str,
    pub due: &'static str,
    pub saved: i64,
    pub target: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub payee: String,
    pub amount: String,
    pub is_income: bool,
    pub category: Category,
    pub account: &'static str,
    pub payee_error: Option<String>,
    pub amount_error: Option<String>,
}

impl Draft {
    fn new() -> Self {
        Self {
            payee: String::new(),
            amount: String::new(),
            is_income: false,
            category: Category::Groceries,
            account: EVERYDAY,
            payee_error: None,
            amount_error: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountRow {
    pub name: &'static str,
    pub note: &'static str,
    pub balance: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DayBar {
    pub day: u32,
    pub height: f64,
    pub is_ahead: bool,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BudgetRow {
    pub index: usize,
    pub category: Category,
    pub spent: String,
    pub limit: String,
    pub left: String,
    pub share: f64,
    pub is_over: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionRow {
    pub id: u32,
    pub payee: String,
    pub category: Category,
    pub account: &'static str,
    pub amount: String,
    pub is_income: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayGroup {
    pub day: u32,
    pub label: String,
    pub total: String,
    pub rows: Vec<TransactionRow>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GoalRow {
    pub id: &'static str,
    pub name: &'static str,
    pub due: &'static str,
    pub saved: String,
    pub left: String,
    pub share: f64,
    pub is_reached: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ledger {
    pub page: Page,
    pub month: usize,
    pub transactions: Vec<Transaction>,
    pub limits: Vec<i64>,
    pub subscriptions: Vec<Subscription>,
    pub goals: Vec<Goal>,
    pub query: String,
    pub category_filter: Option<Category>,
    pub pointed_day: Option<u32>,
    pub is_adding: bool,
    pub draft: Draft,
    pub open_goal: Option<&'static str>,
    pub goal_amount: String,
    pub goal_error: Option<String>,
    pub spoken: String,
}

impl Ledger {
    pub fn new() -> Self {
        Self {
            page: Page::Overview,
            month: LAST_MONTH,
            transactions: starting_transactions(),
            limits: STARTING_LIMITS.to_vec(),
            subscriptions: starting_subscriptions(),
            goals: starting_goals(),
            query: String::new(),
            category_filter: None,
            pointed_day: None,
            is_adding: false,
            draft: Draft::new(),
            open_goal: None,
            goal_amount: String::new(),
            goal_error: None,
            spoken: String::new(),
        }
    }

    pub fn go_to(&mut self, page: Page) {
        self.page = page;
    }

    pub fn month(&self) -> &'static Month {
        &MONTHS[self.month]
    }

    pub fn has_earlier(&self) -> bool {
        self.month > 0
    }

    pub fn has_later(&self) -> bool {
        self.month < LAST_MONTH
    }

    pub fn show_earlier(&mut self) {
        self.month = self.month.saturating_sub(1);
        self.pointed_day = None;
    }

    pub fn show_later(&mut self) {
        let next = self.month + 1;
        self.month = next.min(LAST_MONTH);
        self.pointed_day = None;
    }

    fn in_month(&self) -> impl Iterator<Item = &Transaction> {
        let month = self.month;
        let transactions = self.transactions.iter();
        transactions.filter(move |transaction| transaction.month == month)
    }

    fn balance_of(&self, account: &str) -> i64 {
        let found = ACCOUNTS.iter().find(|candidate| candidate.id == account);
        let opening = found.map_or(0, |account| account.opening);
        let until = self.month;
        let own = self.transactions.iter().filter(|transaction| {
            let is_own = transaction.account == account;
            is_own && transaction.month <= until
        });
        let moved: i64 = own.map(|transaction| transaction.amount).sum();
        opening + moved
    }

    pub fn account_rows(&self) -> Vec<AccountRow> {
        let accounts = ACCOUNTS.iter();
        let rows = accounts.map(|account| AccountRow {
            name: account.name,
            note: account.note,
            balance: money_of(self.balance_of(account.id)),
        });
        rows.collect()
    }

    pub fn net_worth(&self) -> i64 {
        let accounts = ACCOUNTS.iter();
        accounts.map(|account| self.balance_of(account.id)).sum()
    }

    pub fn income(&self) -> i64 {
        let received = self
            .in_month()
            .filter(|transaction| transaction.category == Category::Income);
        received.map(|transaction| transaction.amount).sum()
    }

    pub fn spent(&self) -> i64 {
        SPENDING
            .into_iter()
            .map(|category| self.spent_on(category))
            .sum()
    }

    fn spent_on(&self, category: Category) -> i64 {
        let own = self
            .in_month()
            .filter(|transaction| transaction.category == category);
        let moved: i64 = own.map(|transaction| transaction.amount).sum();
        -moved
    }

    pub fn is_current_month(&self) -> bool {
        self.month == LAST_MONTH
    }

    pub fn upcoming(&self) -> Vec<Subscription> {
        if !self.is_current_month() {
            return Vec::new();
        }
        let subscriptions = self.subscriptions.iter();
        let ahead = subscriptions.filter(|item| item.is_active && item.day > TODAY);
        ahead.cloned().collect()
    }

    pub fn upcoming_total(&self) -> i64 {
        let upcoming = self.upcoming();
        upcoming.iter().map(|item| item.amount).sum()
    }

    pub fn left_to_spend(&self) -> i64 {
        self.income() - self.spent() - self.upcoming_total()
    }

    fn spent_by_day(&self, day: u32) -> i64 {
        let own = self.in_month().filter(|transaction| {
            let is_that_day = transaction.day == day;
            is_that_day && transaction.category.is_spending()
        });
        let moved: i64 = own.map(|transaction| transaction.amount).sum();
        -moved
    }

    pub fn day_bars(&self) -> Vec<DayBar> {
        let month = self.month();
        let is_current = self.is_current_month();
        let amounts: Vec<i64> = (1..=month.days).map(|day| self.spent_by_day(day)).collect();
        let highest = amounts.iter().copied().max().unwrap_or(0).max(1);
        let peak = (highest as f64).sqrt();
        let days = (1..=month.days).zip(amounts);
        let bars = days.map(|(day, amount)| {
            let root = (amount.max(0) as f64).sqrt();
            DayBar {
                day,
                height: root / peak * 100.0,
                is_ahead: is_current && day > TODAY,
                label: format!("{} {day}, {}", month.short, money_of(amount)),
            }
        });
        bars.collect()
    }

    pub fn point_at(&mut self, day: Option<u32>) {
        self.pointed_day = day;
    }

    pub fn step_day(&mut self, step: i64) {
        let last = i64::from(self.month().days);
        let from = self.pointed_day.map_or(0, i64::from);
        let next = (from + step).clamp(1, last);
        self.pointed_day = Some(next as u32);
    }

    pub fn day_reading(&self) -> String {
        let Some(day) = self.pointed_day else {
            return format!("{} spent in {}", money_of(self.spent()), self.month().short);
        };
        let spent = money_of(self.spent_by_day(day));
        format!("{spent} on {} {day}", self.month().short)
    }

    pub fn budget_rows(&self) -> Vec<BudgetRow> {
        let limits = SPENDING.into_iter().zip(&self.limits);
        let rows = limits.enumerate().map(|(index, (category, limit))| {
            let spent = self.spent_on(category);
            let left = limit - spent;
            let share = spent as f64 / (*limit).max(1) as f64;
            BudgetRow {
                index,
                category,
                spent: money_of(spent),
                limit: money_of(*limit),
                left: left_label_of(left),
                share: share.clamp(0.0, 1.0),
                is_over: left < 0,
            }
        });
        rows.collect()
    }

    pub fn change_limit(&mut self, index: usize, step: i64) {
        let Some(limit) = self.limits.get_mut(index) else {
            return;
        };
        let next = *limit + step * LIMIT_STEP;
        *limit = next.max(0);
        let label = SPENDING[index].label();
        let amount = money_of(self.limits[index]);
        self.spoken = format!("{label}, limit {amount}");
    }

    pub fn planned(&self) -> i64 {
        self.limits.iter().sum()
    }

    pub fn unplanned(&self) -> i64 {
        self.income() - self.planned()
    }

    pub fn filter_by(&mut self, label: &str) {
        self.category_filter = Category::from_label(label);
    }

    pub fn show_category(&mut self, category: Category) {
        self.page = Page::Transactions;
        self.query.clear();
        self.category_filter = Some(category);
    }

    pub fn clear_filters(&mut self) {
        self.query.clear();
        self.category_filter = None;
    }

    fn is_shown(&self, transaction: &Transaction) -> bool {
        let has_category = match self.category_filter {
            Some(category) => transaction.category == category,
            None => true,
        };
        let wanted = self.query.trim().to_lowercase();
        let payee = transaction.payee.to_lowercase();
        has_category && payee.contains(&wanted)
    }

    pub fn day_groups(&self) -> Vec<DayGroup> {
        let month = self.month();
        let mut groups = Vec::new();
        for day in (1..=month.days).rev() {
            let own: Vec<&Transaction> = self
                .in_month()
                .filter(|transaction| transaction.day == day && self.is_shown(transaction))
                .collect();
            if own.is_empty() {
                continue;
            }
            let total: i64 = own.iter().map(|transaction| transaction.amount).sum();
            let newest_first = own.into_iter().rev();
            groups.push(DayGroup {
                day,
                label: day_label_of(self.is_current_month(), month.short, day),
                total: signed_money_of(total),
                rows: newest_first.map(transaction_row_of).collect(),
            });
        }
        groups
    }

    pub fn shown_label(&self) -> String {
        let shown = self.in_month().filter(|item| self.is_shown(item)).count();
        count_label_of(shown, "transaction", "transactions")
    }

    pub fn move_to_category(&mut self, id: u32, label: &str) {
        let Some(category) = Category::from_label(label) else {
            return;
        };
        let mut transactions = self.transactions.iter_mut();
        let Some(transaction) = transactions.find(|item| item.id == id) else {
            return;
        };
        transaction.category = category;
        self.spoken = format!("{} moved to {label}", transaction.payee);
    }

    pub fn start_adding(&mut self) {
        self.draft = Draft::new();
        self.is_adding = true;
    }

    pub fn stop_adding(&mut self) {
        self.is_adding = false;
    }

    pub fn change_kind(&mut self, id: &str) {
        self.draft.is_income = id == "in";
        self.draft.category = first_category_of(self.draft.is_income);
    }

    pub fn change_payee(&mut self, text: String) {
        self.draft.payee = text;
        self.draft.payee_error = None;
    }

    pub fn change_amount(&mut self, text: String) {
        self.draft.amount = text;
        self.draft.amount_error = None;
    }

    pub fn change_draft_category(&mut self, label: &str) {
        if let Some(category) = Category::from_label(label) {
            self.draft.category = category;
        }
    }

    pub fn change_draft_account(&mut self, id: &str) {
        let found = ACCOUNTS.iter().find(|account| account.id == id);
        if let Some(account) = found {
            self.draft.account = account.id;
        }
    }

    pub fn save_draft(&mut self) {
        let payee = self.draft.payee.trim().to_string();
        let amount = amount_of(&self.draft.amount);
        if payee.is_empty() {
            self.draft.payee_error = Some("Say who it was with".to_string());
        }
        if amount.is_none() {
            self.draft.amount_error = Some("Enter an amount such as 24.50".to_string());
        }
        let Some(cents) = amount else {
            return;
        };
        if payee.is_empty() {
            return;
        }
        let amount = signed_of(cents, self.draft.is_income);
        self.spoken = format!("{payee} added, {}", signed_money_of(amount));
        self.month = LAST_MONTH;
        self.push(payee, self.draft.category, self.draft.account, amount);
        self.clear_filters();
        self.is_adding = false;
        self.page = Page::Transactions;
    }

    fn push(&mut self, payee: String, category: Category, account: &'static str, amount: i64) {
        let ids = self.transactions.iter().map(|transaction| transaction.id);
        let id = ids.max().unwrap_or(0) + 1;
        self.transactions.push(Transaction {
            id,
            month: LAST_MONTH,
            day: TODAY,
            payee,
            category,
            account,
            amount,
        });
    }

    pub fn remove(&mut self, id: u32) {
        self.transactions.retain(|transaction| transaction.id != id);
        self.spoken = "Transaction removed".to_string();
    }

    pub fn toggle_subscription(&mut self, id: &str) {
        let mut subscriptions = self.subscriptions.iter_mut();
        let Some(item) = subscriptions.find(|item| item.id == id) else {
            return;
        };
        item.is_active = !item.is_active;
    }

    pub fn subscription_total(&self) -> i64 {
        let active = self.subscriptions.iter().filter(|item| item.is_active);
        active.map(|item| item.amount).sum()
    }

    pub fn paused_total(&self) -> i64 {
        let paused = self.subscriptions.iter().filter(|item| !item.is_active);
        paused.map(|item| item.amount).sum()
    }

    pub fn goal_rows(&self) -> Vec<GoalRow> {
        let goals = self.goals.iter();
        let rows = goals.map(|goal| {
            let left = (goal.target - goal.saved).max(0);
            let share = goal.saved as f64 / goal.target.max(1) as f64;
            GoalRow {
                id: goal.id,
                name: goal.name,
                due: goal.due,
                saved: format!("{} of {}", money_of(goal.saved), money_of(goal.target)),
                left: goal_left_label_of(left),
                share: share.clamp(0.0, 1.0),
                is_reached: left == 0,
            }
        });
        rows.collect()
    }

    pub fn open_goal(&mut self, id: &'static str) {
        self.open_goal = Some(id);
        self.goal_amount.clear();
        self.goal_error = None;
    }

    pub fn close_goal(&mut self) {
        self.open_goal = None;
    }

    pub fn change_goal_amount(&mut self, text: String) {
        self.goal_amount = text;
        self.goal_error = None;
    }

    pub fn free_money(&self) -> i64 {
        let transactions = self.transactions.iter();
        let own = transactions.filter(|transaction| transaction.account == EVERYDAY);
        let moved: i64 = own.map(|transaction| transaction.amount).sum();
        let account = ACCOUNTS.iter().find(|account| account.id == EVERYDAY);
        account.map_or(0, |account| account.opening) + moved
    }

    pub fn add_to_goal(&mut self) {
        let Some(id) = self.open_goal else {
            return;
        };
        let Some(cents) = amount_of(&self.goal_amount) else {
            self.goal_error = Some("Enter an amount such as 50".to_string());
            return;
        };
        let free = self.free_money();
        if cents > free {
            let text = money_of(free);
            self.goal_error = Some(format!("Everyday holds {text} right now"));
            return;
        }
        let mut goals = self.goals.iter_mut();
        let Some(goal) = goals.find(|goal| goal.id == id) else {
            return;
        };
        goal.saved += cents;
        let name = goal.name;
        let payee = format!("Goal, {name}");
        self.push(payee.clone(), Category::Transfer, EVERYDAY, -cents);
        self.push(payee, Category::Transfer, SAVINGS, cents);
        self.spoken = format!("{} set aside for {name}", money_of(cents));
        self.open_goal = None;
    }
}

fn amount_of(text: &str) -> Option<i64> {
    let cents = cents_of(text)?;
    if cents == 0 {
        return None;
    }
    Some(cents)
}

fn signed_of(cents: i64, is_income: bool) -> i64 {
    if is_income {
        return cents;
    }
    -cents
}

fn first_category_of(is_income: bool) -> Category {
    if is_income {
        return Category::Income;
    }
    Category::Groceries
}

fn left_label_of(left: i64) -> String {
    let amount = money_of(left.abs());
    if left < 0 {
        return format!("{amount} over");
    }
    format!("{amount} left")
}

fn goal_left_label_of(left: i64) -> String {
    if left == 0 {
        return "Reached".to_string();
    }
    format!("{} to go", money_of(left))
}

fn day_label_of(is_current: bool, month: &str, day: u32) -> String {
    let is_today = is_current && day == TODAY;
    if is_today {
        return "Today".to_string();
    }
    format!("{month} {day}")
}

fn transaction_row_of(transaction: &Transaction) -> TransactionRow {
    TransactionRow {
        id: transaction.id,
        payee: transaction.payee.clone(),
        category: transaction.category,
        account: account_name_of(transaction.account),
        amount: signed_money_of(transaction.amount),
        is_income: transaction.amount > 0,
    }
}
