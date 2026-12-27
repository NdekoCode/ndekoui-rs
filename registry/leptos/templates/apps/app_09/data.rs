use super::model::{Move, MoveKind, MoveState};

pub const WALLET_NAME: &str = "Burrow";

pub const NETWORK_NAME: &str = "Veyra network";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub symbol: &'static str,
    pub name: &'static str,
    pub series: &'static str,
    pub cents: i64,
    pub day_change: i64,
    pub starting: i64,
    pub address: &'static str,
}

pub static TOKENS: [Token; 4] = [
    Token {
        symbol: "VYR",
        name: "Veyra",
        series: "var(--series-1)",
        cents: 18_240,
        day_change: 214,
        starting: 142_500,
        address: "vy1q7m4kd02xhn8wtz6pcr5ejul3sfa9g",
    },
    Token {
        symbol: "MRLD",
        name: "Marl Dollar",
        series: "var(--series-2)",
        cents: 100,
        day_change: 0,
        starting: 21_864_000,
        address: "vy1m9t3xk7ehw2dqz5nrc8pjul4sfa0g",
    },
    Token {
        symbol: "TSSL",
        name: "Tessil",
        series: "var(--series-3)",
        cents: 742,
        day_change: -163,
        starting: 1_860_000,
        address: "vy1t6c2wz9rkd4hxm8nqp5ejul7sfa3g",
    },
    Token {
        symbol: "QNDR",
        name: "Quondar",
        series: "var(--series-4)",
        cents: 3_165,
        day_change: 48,
        starting: 236_000,
        address: "vy1d8n5pk3xwt7zhq2mrc6ejul9sfa4g",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Person {
    pub name: &'static str,
    pub address: &'static str,
}

pub static PEOPLE: [Person; 3] = [
    Person {
        name: "Odile Marchetti",
        address: "vy1h4rk8wz2tnx6dqm9pc5ejul3sfa7g",
    },
    Person {
        name: "Bram Okonjo",
        address: "vy1c7xk3np9wtd5zhq2mr8ejul4sfa6g",
    },
    Person {
        name: "Savings vault",
        address: "vy1z2mw6tk8xhd4nqp7rc9ejul5sfa3g",
    },
];

fn settled(
    id: u32,
    kind: MoveKind,
    token: usize,
    amount: i64,
    with: &str,
    when: &'static str,
) -> Move {
    Move {
        id,
        kind,
        token,
        amount,
        received: None,
        with: with.to_string(),
        fee: 12,
        when,
        state: MoveState::Done,
    }
}

pub fn starting_moves() -> Vec<Move> {
    let swap = settled(4, MoveKind::Swapped, 1, 4_000_000, "Swap", "Dec 21");
    let failed = settled(2, MoveKind::Sent, 2, 250_000, "Bram Okonjo", "Dec 14");
    vec![
        settled(
            6,
            MoveKind::Received,
            1,
            6_500_000,
            "Odile Marchetti",
            "Today, 09:12",
        ),
        settled(5, MoveKind::Sent, 0, 3_200, "Savings vault", "Yesterday"),
        Move {
            received: Some((2, 537_400)),
            ..swap
        },
        settled(3, MoveKind::Received, 3, 80_000, "Bram Okonjo", "Dec 17"),
        Move {
            state: MoveState::Failed,
            ..failed
        },
        settled(1, MoveKind::Received, 0, 50_000, "Odile Marchetti", "Dec 9"),
    ]
}
