use super::data::{
    CUSTOMERS, Customer, PRODUCTS, Product, customer_of, product_of, starting_orders,
};
use super::format::{count_label_of, money_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Orders,
    Products,
    Customers,
}

pub const PAGES: [Page; 3] = [Page::Orders, Page::Products, Page::Customers];

impl Page {
    pub fn label(self) -> &'static str {
        match self {
            Self::Orders => "Orders",
            Self::Products => "Products",
            Self::Customers => "Customers",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    New,
    Packed,
    Shipped,
    Delivered,
    Cancelled,
}

pub const STAGES: [Stage; 5] = [
    Stage::New,
    Stage::Packed,
    Stage::Shipped,
    Stage::Delivered,
    Stage::Cancelled,
];

pub const STEPS: [Stage; 4] = [Stage::New, Stage::Packed, Stage::Shipped, Stage::Delivered];

impl Stage {
    pub fn id(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Packed => "packed",
            Self::Shipped => "shipped",
            Self::Delivered => "delivered",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::New => "To pack",
            Self::Packed => "Packed",
            Self::Shipped => "Shipped",
            Self::Delivered => "Delivered",
            Self::Cancelled => "Cancelled",
        }
    }

    pub fn place(self) -> usize {
        match self {
            Self::New | Self::Cancelled => 0,
            Self::Packed => 1,
            Self::Shipped => 2,
            Self::Delivered => 3,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub product: &'static str,
    pub quantity: u32,
    pub is_picked: bool,
}

impl Line {
    pub fn total(&self) -> i64 {
        let price = product_of(self.product).price;
        price * i64::from(self.quantity)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub number: u32,
    pub customer: &'static str,
    pub placed: &'static str,
    pub stage: Stage,
    pub shipping: i64,
    pub lines: Vec<Line>,
    pub tracking: Option<String>,
}

impl Order {
    pub fn subtotal(&self) -> i64 {
        self.lines.iter().map(Line::total).sum()
    }

    pub fn total(&self) -> i64 {
        self.subtotal() + self.shipping
    }

    pub fn item_count(&self) -> usize {
        let quantities = self.lines.iter().map(|line| line.quantity as usize);
        quantities.sum()
    }

    pub fn is_all_picked(&self) -> bool {
        self.lines.iter().all(|line| line.is_picked)
    }

    fn has_left_shelf(&self) -> bool {
        self.stage != Stage::New && self.stage != Stage::Cancelled
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StockLevel {
    Good,
    Low,
    Out,
}

impl StockLevel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Good => "In stock",
            Self::Low => "Low",
            Self::Out => "Out of stock",
        }
    }
}

fn level_of(count: u32, reorder_at: u32) -> StockLevel {
    if count == 0 {
        return StockLevel::Out;
    }
    if count <= reorder_at {
        return StockLevel::Low;
    }
    StockLevel::Good
}

#[derive(Clone, Debug, PartialEq)]
pub struct OrderRow {
    pub number: u32,
    pub customer: &'static str,
    pub placed: &'static str,
    pub items: String,
    pub total: String,
    pub stage: Stage,
    pub is_open: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LineRow {
    pub index: usize,
    pub product: &'static Product,
    pub quantity: u32,
    pub total: String,
    pub is_picked: bool,
    pub shortage: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProductRow {
    pub product: &'static Product,
    pub price: String,
    pub count: u32,
    pub level: StockLevel,
    pub fill: f64,
    pub waiting: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomerRow {
    pub customer: &'static Customer,
    pub orders: String,
    pub spent: String,
    pub last: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StageCount {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    pub label: &'static str,
    pub value: String,
    pub hint: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shop {
    pub page: Page,
    pub orders: Vec<Order>,
    pub counts: Vec<u32>,
    pub order_query: String,
    pub stage_filter: Option<Stage>,
    pub open_order: Option<u32>,
    pub is_detail_shown: bool,
    pub tracking_draft: String,
    pub tracking_error: Option<String>,
    pub product_query: String,
    pub shows_low_only: bool,
    pub customer_query: String,
    pub spoken: String,
}

impl Shop {
    pub fn new() -> Self {
        let counts = PRODUCTS.iter().map(|product| product.stock).collect();
        Self {
            page: Page::Orders,
            orders: starting_orders(),
            counts,
            order_query: String::new(),
            stage_filter: None,
            open_order: Some(2045),
            is_detail_shown: false,
            tracking_draft: String::new(),
            tracking_error: None,
            product_query: String::new(),
            shows_low_only: false,
            customer_query: String::new(),
            spoken: String::new(),
        }
    }

    pub fn go_to(&mut self, page: Page) {
        self.page = page;
        self.is_detail_shown = false;
    }

    pub fn filter_stage(&mut self, id: &str) {
        self.stage_filter = STAGES.into_iter().find(|stage| stage.id() == id);
    }

    pub fn stage_filter_id(&self) -> String {
        let Some(stage) = self.stage_filter else {
            return "all".to_string();
        };
        stage.id().to_string()
    }

    pub fn clear_order_filters(&mut self) {
        self.order_query.clear();
        self.stage_filter = None;
    }

    pub fn stage_counts(&self) -> Vec<StageCount> {
        let mut counts = vec![StageCount {
            id: "all".to_string(),
            label: format!("All {}", self.orders.len()),
        }];
        for stage in STAGES {
            let with_stage = self.orders.iter().filter(|order| order.stage == stage);
            let count = with_stage.count();
            counts.push(StageCount {
                id: stage.id().to_string(),
                label: format!("{} {count}", stage.label()),
            });
        }
        counts
    }

    fn matches(&self, order: &Order) -> bool {
        let has_stage = match self.stage_filter {
            Some(stage) => order.stage == stage,
            None => true,
        };
        let wanted = self.order_query.trim().to_lowercase();
        let customer = customer_of(order.customer).name.to_lowercase();
        let number = order.number.to_string();
        let digits = wanted.trim_start_matches('#');
        let has_name = customer.contains(&wanted);
        let has_number = number.contains(digits);
        let has_words = wanted.is_empty() || has_name || has_number;
        has_stage && has_words
    }

    pub fn order_rows(&self) -> Vec<OrderRow> {
        let shown = self.orders.iter().filter(|order| self.matches(order));
        let rows = shown.map(|order| OrderRow {
            number: order.number,
            customer: customer_of(order.customer).name,
            placed: order.placed,
            items: count_label_of(order.item_count(), "item", "items"),
            total: money_of(order.total()),
            stage: order.stage,
            is_open: self.open_order == Some(order.number),
        });
        rows.collect()
    }

    pub fn shown_total(&self) -> String {
        let shown = self.orders.iter().filter(|order| self.matches(order));
        let paid = shown.filter(|order| order.stage != Stage::Cancelled);
        let total: i64 = paid.map(Order::total).sum();
        money_of(total)
    }

    pub fn figures(&self) -> Vec<Figure> {
        let to_pack = self.count_in(Stage::New);
        let to_ship = self.count_in(Stage::Packed);
        let on_the_way = self.count_in(Stage::Shipped);
        let low = self.low_count();
        let waiting: i64 = self
            .orders
            .iter()
            .filter(|order| order.stage == Stage::New)
            .map(Order::total)
            .sum();
        vec![
            Figure {
                label: "To pack",
                value: to_pack.to_string(),
                hint: format!("{} waiting", money_of(waiting)),
            },
            Figure {
                label: "Ready to ship",
                value: to_ship.to_string(),
                hint: "Pickup at 16:00".to_string(),
            },
            Figure {
                label: "On the way",
                value: on_the_way.to_string(),
                hint: "With Fenmark Post".to_string(),
            },
            Figure {
                label: "Low or out",
                value: low.to_string(),
                hint: format!(
                    "of {}",
                    count_label_of(PRODUCTS.len(), "product", "products")
                ),
            },
        ]
    }

    pub fn count_in(&self, stage: Stage) -> usize {
        let orders = self.orders.iter();
        orders.filter(|order| order.stage == stage).count()
    }

    pub fn low_count(&self) -> usize {
        let rows = self.all_product_rows();
        let short = rows.iter().filter(|row| row.level != StockLevel::Good);
        short.count()
    }

    pub fn open(&mut self, number: u32) {
        let is_other = self.open_order != Some(number);
        self.open_order = Some(number);
        self.is_detail_shown = true;
        if is_other {
            self.tracking_draft.clear();
            self.tracking_error = None;
        }
    }

    pub fn close_detail(&mut self) {
        self.is_detail_shown = false;
    }

    pub fn step_open(&mut self, step: i64) {
        let rows = self.order_rows();
        let last = rows.len() as i64 - 1;
        if last < 0 {
            return;
        }
        let place = rows.iter().position(|row| row.is_open);
        let from = place.map_or(-1, |place| place as i64);
        let next = (from + step).clamp(0, last);
        let number = rows[next as usize].number;
        let was_shown = self.is_detail_shown;
        self.open(number);
        self.is_detail_shown = was_shown;
    }

    pub fn current(&self) -> Option<&Order> {
        let number = self.open_order?;
        self.orders.iter().find(|order| order.number == number)
    }

    fn current_mut(&mut self) -> Option<&mut Order> {
        let number = self.open_order?;
        self.orders.iter_mut().find(|order| order.number == number)
    }

    pub fn stock_of(&self, id: &str) -> u32 {
        let place = PRODUCTS.iter().position(|product| product.id == id);
        let Some(place) = place else {
            return 0;
        };
        self.counts[place]
    }

    fn move_stock(&mut self, id: &str, change: i64) {
        let place = PRODUCTS.iter().position(|product| product.id == id);
        let Some(place) = place else {
            return;
        };
        let next = i64::from(self.counts[place]) + change;
        self.counts[place] = next.max(0) as u32;
    }

    pub fn line_rows(&self) -> Vec<LineRow> {
        let Some(order) = self.current() else {
            return Vec::new();
        };
        let is_new = order.stage == Stage::New;
        let lines = order.lines.iter().enumerate();
        let rows = lines.map(|(index, line)| {
            let on_shelf = self.stock_of(line.product);
            let is_short = is_new && on_shelf < line.quantity;
            LineRow {
                index,
                product: product_of(line.product),
                quantity: line.quantity,
                total: money_of(line.total()),
                is_picked: line.is_picked,
                shortage: is_short.then(|| format!("{on_shelf} on the shelf")),
            }
        });
        rows.collect()
    }

    pub fn toggle_picked(&mut self, index: usize) {
        let Some(order) = self.current_mut() else {
            return;
        };
        if order.stage != Stage::New {
            return;
        }
        if let Some(line) = order.lines.get_mut(index) {
            line.is_picked = !line.is_picked;
        }
    }

    pub fn has_shortage(&self) -> bool {
        self.line_rows().iter().any(|row| row.shortage.is_some())
    }

    pub fn pack_hint(&self) -> String {
        if self.has_shortage() {
            return "Restock the missing items before packing".to_string();
        }
        let Some(order) = self.current() else {
            return String::new();
        };
        let left = order.lines.iter().filter(|line| !line.is_picked).count();
        if left == 0 {
            return "Everything is picked".to_string();
        }
        let lines = count_label_of(left, "line", "lines");
        format!("Tick {lines} as you pick them")
    }

    pub fn can_pack(&self) -> bool {
        let is_picked = self.current().is_some_and(Order::is_all_picked);
        is_picked && !self.has_shortage()
    }

    pub fn pack(&mut self) {
        if !self.can_pack() {
            return;
        }
        let lines = self.current().map(|order| order.lines.clone());
        for line in lines.unwrap_or_default() {
            self.move_stock(line.product, -i64::from(line.quantity));
        }
        self.set_stage(Stage::Packed);
    }

    pub fn change_tracking(&mut self, text: String) {
        self.tracking_draft = text.to_uppercase();
        self.tracking_error = None;
    }

    pub fn ship(&mut self) {
        let tracking = self.tracking_draft.trim().to_string();
        let problem = tracking_problem_of(&tracking);
        let is_valid = problem.is_none();
        self.tracking_error = problem;
        if !is_valid {
            return;
        }
        if let Some(order) = self.current_mut() {
            order.tracking = Some(tracking);
        }
        self.tracking_draft.clear();
        self.set_stage(Stage::Shipped);
    }

    pub fn deliver(&mut self) {
        self.set_stage(Stage::Delivered);
    }

    pub fn cancel(&mut self) {
        let Some(order) = self.current() else {
            return;
        };
        let goes_back = order.has_left_shelf();
        let lines = order.lines.clone();
        if goes_back {
            for line in &lines {
                self.move_stock(line.product, i64::from(line.quantity));
            }
        }
        if let Some(order) = self.current_mut() {
            for line in &mut order.lines {
                line.is_picked = false;
            }
        }
        self.set_stage(Stage::Cancelled);
    }

    pub fn reopen(&mut self) {
        self.set_stage(Stage::New);
    }

    fn set_stage(&mut self, stage: Stage) {
        let Some(order) = self.current_mut() else {
            return;
        };
        order.stage = stage;
        let number = order.number;
        let label = stage.label().to_lowercase();
        self.spoken = format!("Order {number} is now {label}");
    }

    fn waiting_for(&self, id: &str) -> usize {
        let waiting = self.orders.iter().filter(|order| order.stage == Stage::New);
        let lines = waiting.flat_map(|order| order.lines.iter());
        let wanted = lines.filter(|line| line.product == id);
        wanted.map(|line| line.quantity as usize).sum()
    }

    fn all_product_rows(&self) -> Vec<ProductRow> {
        let products = PRODUCTS.iter().zip(&self.counts);
        let rows = products.map(|(product, count)| {
            let waiting = self.waiting_for(product.id);
            let share = f64::from(*count) / f64::from(product.target);
            ProductRow {
                product,
                price: money_of(product.price),
                count: *count,
                level: level_of(*count, product.reorder_at),
                fill: share.min(1.0) * 100.0,
                waiting: (waiting > 0).then(|| format!("{waiting} in open orders")),
            }
        });
        rows.collect()
    }

    pub fn product_rows(&self) -> Vec<ProductRow> {
        let wanted = self.product_query.trim().to_lowercase();
        let mut rows = self.all_product_rows();
        rows.retain(|row| {
            let name = row.product.name.to_lowercase();
            let sku = row.product.sku.to_lowercase();
            let shelf = row.product.shelf.to_lowercase();
            let has_name = name.contains(&wanted);
            let has_code = sku.contains(&wanted) || shelf.contains(&wanted);
            let is_wanted = has_name || has_code;
            let is_short = row.level != StockLevel::Good;
            let passes_level = is_short || !self.shows_low_only;
            is_wanted && passes_level
        });
        rows
    }

    pub fn clear_product_filters(&mut self) {
        self.product_query.clear();
        self.shows_low_only = false;
    }

    pub fn adjust(&mut self, id: &str, change: i64) {
        self.move_stock(id, change);
        let product = product_of(id);
        let count = self.stock_of(id);
        self.spoken = format!("{}: {count} in stock", product.name);
    }

    pub fn restock(&mut self, id: &str) {
        let target = i64::from(product_of(id).target);
        let count = i64::from(self.stock_of(id));
        self.adjust(id, target - count);
    }

    pub fn customer_rows(&self) -> Vec<CustomerRow> {
        let wanted = self.customer_query.trim().to_lowercase();
        let mut rows = Vec::new();
        for customer in &CUSTOMERS {
            let name = customer.name.to_lowercase();
            let town = customer.town.to_lowercase();
            let is_wanted = name.contains(&wanted) || town.contains(&wanted);
            if !is_wanted {
                continue;
            }
            rows.push(self.customer_row_of(customer));
        }
        rows
    }

    fn customer_row_of(&self, customer: &'static Customer) -> CustomerRow {
        let orders = self.orders.iter();
        let own: Vec<&Order> = orders
            .filter(|order| order.customer == customer.id)
            .collect();
        let paid = own.iter().filter(|order| order.stage != Stage::Cancelled);
        let spent: i64 = paid.map(|order| order.total()).sum();
        let last = own.first().map_or("No order yet", |order| order.placed);
        CustomerRow {
            customer,
            orders: count_label_of(own.len(), "order", "orders"),
            spent: money_of(spent),
            last,
        }
    }

    pub fn show_orders_of(&mut self, name: &str) {
        self.page = Page::Orders;
        self.stage_filter = None;
        self.order_query = name.to_string();
        let first = self.order_rows().first().map(|row| row.number);
        self.open_order = first;
        self.is_detail_shown = false;
    }
}

fn tracking_problem_of(tracking: &str) -> Option<String> {
    if tracking.is_empty() {
        return Some("Enter the number on the parcel label".to_string());
    }
    let is_plain = tracking
        .chars()
        .all(|letter| letter.is_ascii_alphanumeric());
    if !is_plain {
        return Some("Use letters and digits only".to_string());
    }
    if tracking.len() < 8 {
        return Some("A tracking number has at least 8 characters".to_string());
    }
    None
}
