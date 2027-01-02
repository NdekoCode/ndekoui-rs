#[derive(Clone)]
pub struct Pool {
    pub first: &'static str,
    pub second: &'static str,
    pub depth_usd: f64,
    pub traded_usd: f64,
}

pub static POOLS: [Pool; 4] = [
    Pool {
        first: "TRN",
        second: "OXD",
        depth_usd: 250_000.0,
        traded_usd: 61_400.0,
    },
    Pool {
        first: "VELD",
        second: "OXD",
        depth_usd: 250_000.0,
        traded_usd: 38_900.0,
    },
    Pool {
        first: "FRNL",
        second: "OXD",
        depth_usd: 9_000.0,
        traded_usd: 1_150.0,
    },
    Pool {
        first: "QORI",
        second: "OXD",
        depth_usd: 9_000.0,
        traded_usd: 420.0,
    },
];

#[derive(Clone)]
pub struct Question {
    pub title: &'static str,
    pub answer: &'static str,
}

pub static QUESTIONS: [Question; 3] = [
    Question {
        title: "Why is the amount an estimate?",
        answer: "The price can move between the moment you confirm and the moment the network records the swap. Your slippage limit says how much of that you accept.",
    },
    Question {
        title: "What is the price impact?",
        answer: "A large order moves the price of a small pool against you. Split it, or pick a deeper pool, to lose less.",
    },
    Question {
        title: "Can a swap be cancelled?",
        answer: "Only before you confirm it in your wallet. Once the network has it, nobody can undo it.",
    },
];

pub fn depth_words_of(pool: &Pool) -> &'static str {
    if pool.depth_usd < 50_000.0 {
        return "Shallow";
    }
    "Deep"
}
