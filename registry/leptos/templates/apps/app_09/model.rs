use super::data::{PEOPLE, TOKENS, Token, starting_moves};
use super::format::{UNIT, amount_of, change_of, money_of, short_address_of, units_of, worth_of};
use super::geometry::{Curve, curve_of, values_of};

const SWAP_FEE_POINTS: i64 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Send,
    Swap,
    Receive,
    Activity,
    Settings,
}

pub const PAGES: [Page; 6] = [
    Page::Home,
    Page::Send,
    Page::Swap,
    Page::Receive,
    Page::Activity,
    Page::Settings,
];

impl Page {
    pub fn label(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Send => "Send",
            Self::Swap => "Swap",
            Self::Receive => "Receive",
            Self::Activity => "Activity",
            Self::Settings => "Settings",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    Sent,
    Received,
    Swapped,
}

impl MoveKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sent => "Sent",
            Self::Received => "Received",
            Self::Swapped => "Swapped",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveState {
    Pending,
    Done,
    Failed,
}

impl MoveState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Confirming",
            Self::Done => "Done",
            Self::Failed => "Failed, money returned",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    pub id: u32,
    pub kind: MoveKind,
    pub token: usize,
    pub amount: i64,
    pub received: Option<(usize, i64)>,
    pub with: String,
    pub fee: i64,
    pub when: &'static str,
    pub state: MoveState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speed {
    Slow,
    Normal,
    Fast,
}

pub const SPEEDS: [Speed; 3] = [Speed::Slow, Speed::Normal, Speed::Fast];

impl Speed {
    pub fn id(self) -> &'static str {
        match self {
            Self::Slow => "slow",
            Self::Normal => "normal",
            Self::Fast => "fast",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Slow => "Slow",
            Self::Normal => "Normal",
            Self::Fast => "Fast",
        }
    }

    pub fn fee(self) -> i64 {
        match self {
            Self::Slow => 4,
            Self::Normal => 12,
            Self::Fast => 35,
        }
    }

    pub fn wait(self) -> &'static str {
        match self {
            Self::Slow => "about 10 minutes",
            Self::Normal => "about 2 minutes",
            Self::Fast => "about 15 seconds",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendStep {
    Form,
    Review,
    Sent,
}

pub static PERIODS: [(&str, u32); 4] = [("1W", 7), ("1M", 30), ("3M", 90), ("1Y", 365)];

pub static MOVE_FILTERS: [(&str, &str); 4] = [
    ("all", "All"),
    ("in", "Received"),
    ("out", "Sent"),
    ("swap", "Swaps"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenRow {
    pub index: usize,
    pub token: &'static Token,
    pub amount: String,
    pub worth: String,
    pub change: String,
    pub is_up: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveRow {
    pub id: u32,
    pub kind: MoveKind,
    pub title: String,
    pub line: String,
    pub amount: String,
    pub worth: String,
    pub state: MoveState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwapQuote {
    pub gets: i64,
    pub gets_text: String,
    pub rate: String,
    pub fee: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wallet {
    pub page: Page,
    pub balances: Vec<i64>,
    pub moves: Vec<Move>,
    pub days: u32,
    pub is_hidden: bool,
    pub asks_first: bool,
    pub speed: Speed,
    pub token: usize,
    pub address: String,
    pub amount: String,
    pub address_error: Option<String>,
    pub amount_error: Option<String>,
    pub send_step: SendStep,
    pub swap_from: usize,
    pub swap_to: usize,
    pub swap_amount: String,
    pub swap_error: Option<String>,
    pub receive_token: usize,
    pub move_filter: &'static str,
    pub spoken: String,
}

impl Wallet {
    pub fn new() -> Self {
        let balances = TOKENS.iter().map(|token| token.starting).collect();
        Self {
            page: Page::Home,
            balances,
            moves: starting_moves(),
            days: 30,
            is_hidden: false,
            asks_first: true,
            speed: Speed::Normal,
            token: 0,
            address: String::new(),
            amount: String::new(),
            address_error: None,
            amount_error: None,
            send_step: SendStep::Form,
            swap_from: 1,
            swap_to: 0,
            swap_amount: "250".to_string(),
            swap_error: None,
            receive_token: 0,
            move_filter: "all",
            spoken: String::new(),
        }
    }

    pub fn go_to(&mut self, page: Page) {
        self.page = page;
        if self.send_step == SendStep::Sent {
            self.start_sending();
        }
    }

    fn worth_at(&self, index: usize) -> i64 {
        worth_of(self.balances[index], TOKENS[index].cents)
    }

    pub fn total(&self) -> i64 {
        let places = 0..TOKENS.len();
        places.map(|index| self.worth_at(index)).sum()
    }

    pub fn masked(&self, text: String) -> String {
        if self.is_hidden {
            return "••••".to_string();
        }
        text
    }

    pub fn toggle_hidden(&mut self) {
        self.is_hidden = !self.is_hidden;
    }

    pub fn change_days(&mut self, label: &str) {
        let found = PERIODS.iter().find(|period| period.0 == label);
        if let Some(period) = found {
            self.days = period.1;
        }
    }

    pub fn period_label(&self) -> String {
        let found = PERIODS.iter().find(|period| period.1 == self.days);
        found.map_or_else(String::new, |period| period.0.to_string())
    }

    fn values(&self) -> Vec<f64> {
        values_of(self.days, self.total() as f64)
    }

    pub fn curve(&self) -> Curve {
        curve_of(&self.values())
    }

    pub fn period_change(&self) -> i64 {
        let values = self.values();
        let first = values.first().copied().unwrap_or(0.0);
        self.total() - first.round() as i64
    }

    pub fn period_text(&self) -> String {
        let change = self.period_change();
        let amount = money_of(change.abs());
        let word = direction_of(change);
        self.masked(format!("{word} {amount} over {} days", self.days))
    }

    pub fn token_rows(&self) -> Vec<TokenRow> {
        let mut rows = Vec::new();
        for (index, token) in TOKENS.iter().enumerate() {
            let amount = amount_of(self.balances[index]);
            rows.push(TokenRow {
                index,
                token,
                amount: self.masked(format!("{amount} {}", token.symbol)),
                worth: self.masked(money_of(self.worth_at(index))),
                change: change_of(token.day_change),
                is_up: token.day_change >= 0,
            });
        }
        rows
    }

    pub fn holding_label(&self, index: usize) -> String {
        let amount = amount_of(self.balances[index]);
        self.masked(format!("{amount} {}", TOKENS[index].symbol))
    }

    pub fn start_sending(&mut self) {
        self.send_step = SendStep::Form;
        self.address.clear();
        self.amount.clear();
        self.address_error = None;
        self.amount_error = None;
    }

    pub fn send_token(&mut self, index: usize) {
        self.token = index;
        self.page = Page::Send;
        self.start_sending();
    }

    pub fn pick_token(&mut self, symbol: &str) {
        self.token = place_of(symbol).unwrap_or(self.token);
        self.amount_error = None;
    }

    pub fn change_address(&mut self, text: String) {
        self.address = text;
        self.address_error = None;
    }

    pub fn change_amount(&mut self, text: String) {
        self.amount = text;
        self.amount_error = None;
    }

    pub fn change_speed(&mut self, id: &str) {
        let found = SPEEDS.into_iter().find(|speed| speed.id() == id);
        self.speed = found.unwrap_or(self.speed);
    }

    pub fn use_all(&mut self) {
        let most = self.most_to_send();
        self.amount = amount_of(most).replace(',', "");
        self.amount_error = None;
    }

    fn fee_units(&self, index: usize) -> i64 {
        let cents = TOKENS[index].cents.max(1);
        let units = self.speed.fee() * UNIT;
        (units + cents - 1) / cents
    }

    fn most_to_send(&self) -> i64 {
        let fee = self.fee_units(self.token);
        (self.balances[self.token] - fee).max(0)
    }

    pub fn amount_worth(&self) -> String {
        let units = units_of(&self.amount).unwrap_or(0);
        money_of(worth_of(units, TOKENS[self.token].cents))
    }

    pub fn recipient(&self) -> String {
        let address = self.address.trim();
        let known = PEOPLE.iter().find(|person| person.address == address);
        known.map_or_else(
            || short_address_of(address),
            |person| person.name.to_string(),
        )
    }

    pub fn review(&mut self) {
        self.address_error = self.address_problem();
        self.amount_error = self.amount_problem();
        let has_problem = self.address_error.is_some() || self.amount_error.is_some();
        if has_problem {
            return;
        }
        if self.asks_first {
            self.send_step = SendStep::Review;
            return;
        }
        self.send();
    }

    fn address_problem(&self) -> Option<String> {
        let address = self.address.trim();
        if address.is_empty() {
            return Some("Paste an address or pick someone".to_string());
        }
        let has_start = address.starts_with("vy1");
        let is_plain = address.chars().all(|letter| letter.is_ascii_alphanumeric());
        let is_long = address.len() >= 24;
        let is_address = has_start && is_plain && is_long;
        if !is_address {
            return Some("A Veyra address starts with vy1 and is longer".to_string());
        }
        let is_own = TOKENS.iter().any(|token| token.address == address);
        is_own.then(|| "This is your own address".to_string())
    }

    fn amount_problem(&self) -> Option<String> {
        let units = units_of(&self.amount).unwrap_or(0);
        if units == 0 {
            return Some("Enter an amount such as 1.5".to_string());
        }
        if units > self.most_to_send() {
            return Some("This is more than you hold after the fee".to_string());
        }
        None
    }

    pub fn back_to_form(&mut self) {
        self.send_step = SendStep::Form;
    }

    pub fn send(&mut self) {
        let units = units_of(&self.amount).unwrap_or(0);
        let fee = self.fee_units(self.token);
        self.balances[self.token] -= units + fee;
        let recipient = self.recipient();
        self.record(MoveKind::Sent, self.token, units, None, recipient);
        self.send_step = SendStep::Sent;
        self.spoken = "Transfer sent, waiting for the network".to_string();
    }

    fn record(
        &mut self,
        kind: MoveKind,
        token: usize,
        amount: i64,
        received: Option<(usize, i64)>,
        with: String,
    ) {
        let ids = self.moves.iter().map(|item| item.id);
        let id = ids.max().unwrap_or(0) + 1;
        let item = Move {
            id,
            kind,
            token,
            amount,
            received,
            with,
            fee: self.speed.fee(),
            when: "Just now",
            state: MoveState::Pending,
        };
        self.moves.insert(0, item);
    }

    pub fn pending_count(&self) -> usize {
        let moves = self.moves.iter();
        moves
            .filter(|item| item.state == MoveState::Pending)
            .count()
    }

    pub fn settle(&mut self) {
        let mut moves = self.moves.iter_mut().rev();
        let Some(item) = moves.find(|item| item.state == MoveState::Pending) else {
            return;
        };
        item.state = MoveState::Done;
        if let Some((token, units)) = item.received {
            self.balances[token] += units;
        }
        self.spoken = format!("{} confirmed", item.kind.label());
    }

    pub fn pick_from(&mut self, symbol: &str) {
        let next = place_of(symbol).unwrap_or(self.swap_from);
        if next == self.swap_to {
            self.swap_to = self.swap_from;
        }
        self.swap_from = next;
        self.swap_error = None;
    }

    pub fn pick_to(&mut self, symbol: &str) {
        let next = place_of(symbol).unwrap_or(self.swap_to);
        if next == self.swap_from {
            self.swap_from = self.swap_to;
        }
        self.swap_to = next;
        self.swap_error = None;
    }

    pub fn flip(&mut self) {
        let gets = self.swap_quote().gets;
        std::mem::swap(&mut self.swap_from, &mut self.swap_to);
        self.swap_amount = amount_of(gets).replace(',', "");
        self.swap_error = None;
    }

    pub fn change_swap_amount(&mut self, text: String) {
        self.swap_amount = text;
        self.swap_error = None;
    }

    pub fn swap_quote(&self) -> SwapQuote {
        let units = units_of(&self.swap_amount).unwrap_or(0);
        let from = &TOKENS[self.swap_from];
        let to = &TOKENS[self.swap_to];
        let cost = worth_of(units, from.cents);
        let fee = cost * SWAP_FEE_POINTS / 10_000 + self.speed.fee();
        let left = (cost - fee).max(0);
        let gets = left * UNIT / to.cents.max(1);
        let one = from.cents * UNIT / to.cents.max(1);
        SwapQuote {
            gets,
            gets_text: amount_of(gets),
            rate: format!("1 {} = {} {}", from.symbol, amount_of(one), to.symbol),
            fee: money_of(fee),
        }
    }

    pub fn swap(&mut self) {
        let units = units_of(&self.swap_amount).unwrap_or(0);
        if units == 0 {
            self.swap_error = Some("Enter an amount to swap".to_string());
            return;
        }
        if units > self.balances[self.swap_from] {
            let held = amount_of(self.balances[self.swap_from]);
            self.swap_error = Some(format!("You hold {held} {}", TOKENS[self.swap_from].symbol));
            return;
        }
        let gets = self.swap_quote().gets;
        if gets == 0 {
            self.swap_error = Some("Too small to cover the fee".to_string());
            return;
        }
        self.balances[self.swap_from] -= units;
        let received = Some((self.swap_to, gets));
        self.record(
            MoveKind::Swapped,
            self.swap_from,
            units,
            received,
            "Swap".to_string(),
        );
        self.swap_amount.clear();
        self.page = Page::Activity;
        self.move_filter = "all";
        self.spoken = "Swap started, waiting for the network".to_string();
    }

    pub fn pick_receive(&mut self, symbol: &str) {
        self.receive_token = place_of(symbol).unwrap_or(self.receive_token);
    }

    pub fn change_filter(&mut self, id: &str) {
        let found = MOVE_FILTERS.iter().find(|filter| filter.0 == id);
        self.move_filter = found.map_or("all", |filter| filter.0);
    }

    pub fn move_rows(&self, most: usize) -> Vec<MoveRow> {
        let moves = self.moves.iter().take(most);
        moves.map(|item| self.move_row_of(item)).collect()
    }

    pub fn filtered_rows(&self) -> Vec<MoveRow> {
        let filter = self.move_filter;
        let shown = self.moves.iter().filter(|item| is_in_filter(item, filter));
        shown.map(|item| self.move_row_of(item)).collect()
    }

    fn move_row_of(&self, item: &Move) -> MoveRow {
        let token = &TOKENS[item.token];
        let sign = sign_of(item.kind);
        let amount = amount_of(item.amount);
        MoveRow {
            id: item.id,
            kind: item.kind,
            title: title_of(item),
            line: format!("{}, {}", item.when, item.state.label()),
            amount: self.masked(format!("{sign}{amount} {}", token.symbol)),
            worth: self.masked(money_of(worth_of(item.amount, token.cents))),
            state: item.state,
        }
    }
}

fn is_in_filter(item: &Move, filter: &str) -> bool {
    match filter {
        "in" => item.kind == MoveKind::Received,
        "out" => item.kind == MoveKind::Sent,
        "swap" => item.kind == MoveKind::Swapped,
        _ => true,
    }
}

fn sign_of(kind: MoveKind) -> &'static str {
    match kind {
        MoveKind::Received => "+",
        MoveKind::Sent | MoveKind::Swapped => "-",
    }
}

fn title_of(item: &Move) -> String {
    if let Some((token, units)) = item.received {
        let amount = amount_of(units);
        return format!("Swapped for {amount} {}", TOKENS[token].symbol);
    }
    match item.kind {
        MoveKind::Received => format!("From {}", item.with),
        MoveKind::Sent | MoveKind::Swapped => format!("To {}", item.with),
    }
}

fn direction_of(change: i64) -> &'static str {
    if change < 0 {
        return "Down";
    }
    "Up"
}

fn place_of(symbol: &str) -> Option<usize> {
    TOKENS.iter().position(|token| token.symbol == symbol)
}
