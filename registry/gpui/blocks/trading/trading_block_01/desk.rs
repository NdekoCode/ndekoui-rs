use super::live::Board;
use super::ticket::{Order, OrderKind, Side};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Holding {
    pub symbol: &'static str,
    pub quantity: u32,
    pub cost: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Working {
    pub id: u32,
    pub order: Order,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Desk {
    pub cash: f64,
    pub holdings: Vec<Holding>,
    pub orders: Vec<Working>,
    next_id: u32,
}

fn is_touched(order: &Order, last: f64) -> bool {
    match (order.kind, order.side) {
        (OrderKind::Market, _) => true,
        (OrderKind::Limit, Side::Buy) | (OrderKind::Stop, Side::Sell) => last <= order.price,
        (OrderKind::Limit, Side::Sell) | (OrderKind::Stop, Side::Buy) => last >= order.price,
    }
}

impl Desk {
    pub fn new() -> Self {
        let first_order = Order {
            symbol: "HLDN",
            side: Side::Buy,
            kind: OrderKind::Limit,
            quantity: 20,
            price: 181.4,
        };
        Self {
            cash: 18_450.0,
            holdings: vec![
                Holding {
                    symbol: "HLDN",
                    quantity: 40,
                    cost: 172.4,
                },
                Holding {
                    symbol: "NVRA",
                    quantity: 110,
                    cost: 60.2,
                },
            ],
            orders: vec![Working {
                id: 1,
                order: first_order,
            }],
            next_id: 2,
        }
    }

    pub fn holding(&self, symbol: &str) -> Option<Holding> {
        let found = self
            .holdings
            .iter()
            .find(|holding| holding.symbol == symbol);
        found.copied()
    }

    pub fn available_cash(&self) -> f64 {
        let mut cash = self.cash;
        for working in &self.orders {
            if working.order.side == Side::Buy {
                cash -= working.order.total();
            }
        }
        cash.max(0.0)
    }

    pub fn sellable(&self, symbol: &str) -> u32 {
        let mut quantity = self.holding(symbol).map_or(0, |holding| holding.quantity);
        for working in &self.orders {
            let is_same = working.order.symbol == symbol;
            let is_sale = working.order.side == Side::Sell;
            if is_same && is_sale {
                quantity = quantity.saturating_sub(working.order.quantity);
            }
        }
        quantity
    }

    pub fn place(&mut self, order: Order, last: f64) -> bool {
        if is_touched(&order, last) {
            self.fill(order, last);
            return true;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.orders.push(Working { id, order });
        false
    }

    pub fn cancel(&mut self, id: u32) {
        self.orders.retain(|working| working.id != id);
    }

    pub fn reprice(&mut self, id: u32, price: f64) {
        for working in &mut self.orders {
            if working.id == id {
                working.order.price = price;
            }
        }
    }

    pub fn has_touched(&self, board: &Board) -> bool {
        self.orders
            .iter()
            .any(|working| is_touched(&working.order, board.price(working.order.symbol)))
    }

    pub fn settle(&mut self, board: &Board) -> Vec<Order> {
        let orders = std::mem::take(&mut self.orders);
        let mut filled = Vec::new();
        for working in orders {
            let last = board.price(working.order.symbol);
            if is_touched(&working.order, last) {
                self.fill(working.order, last);
                filled.push(working.order);
            } else {
                self.orders.push(working);
            }
        }
        filled
    }

    fn fill(&mut self, order: Order, price: f64) {
        let done = Order { price, ..order };
        match done.side {
            Side::Buy => self.buy(done),
            Side::Sell => self.sell(done),
        }
    }

    fn buy(&mut self, order: Order) {
        self.cash -= order.total();
        let known = self
            .holdings
            .iter_mut()
            .find(|holding| holding.symbol == order.symbol);
        let Some(holding) = known else {
            self.holdings.push(Holding {
                symbol: order.symbol,
                quantity: order.quantity,
                cost: order.price,
            });
            return;
        };
        let paid = f64::from(holding.quantity) * holding.cost + order.value();
        holding.quantity += order.quantity;
        holding.cost = paid / f64::from(holding.quantity);
    }

    fn sell(&mut self, order: Order) {
        self.cash += order.total();
        for holding in &mut self.holdings {
            if holding.symbol == order.symbol {
                holding.quantity = holding.quantity.saturating_sub(order.quantity);
            }
        }
        self.holdings.retain(|holding| holding.quantity > 0);
    }
}
