use crate::components::lib::words::count_of;
use crate::components::ui::badge::BadgeVariant;

pub const TRANSACTION_ID: &str = "tx8bzwfatm6grq0a397s3bw3w455r4tg60755nfn";

pub const RECEIVER: &str = "trn1qykym3pysd2jh6nmektvmtezmspf20xj33a4z6";

pub const RECEIVER_NAME: &str = "Ines Varga";

pub const NEEDED: u32 = 12;

pub const STARTING_CONFIRMATIONS: u32 = 7;

pub const AMOUNT: f64 = 12.5;

pub const FEE_USED: f64 = 0.0214;

pub const FEE_LIMIT: f64 = 0.0258;

#[derive(Clone)]
pub struct Fact {
    pub label: &'static str,
    pub value: &'static str,
}

pub static FACTS: [Fact; 4] = [
    Fact {
        label: "Block",
        value: "8,204,117",
    },
    Fact {
        label: "Position in the block",
        value: "42",
    },
    Fact {
        label: "Order in your account",
        value: "118",
    },
    Fact {
        label: "Note",
        value: "Studio deposit",
    },
];

pub const RAW: &str =
    "transfer\n  from: trn18mse…qmjusj\n  to: trn1qyky…33a4z6\n  token: TRN\n  amount: 12500000";

pub fn state_label_of(confirmations: u32) -> &'static str {
    if confirmations >= NEEDED {
        return "Final";
    }
    "Confirming"
}

pub fn state_variant_of(confirmations: u32) -> BadgeVariant {
    if confirmations >= NEEDED {
        return BadgeVariant::Success;
    }
    BadgeVariant::Info
}

pub fn state_words_of(confirmations: u32) -> String {
    if confirmations >= NEEDED {
        return "Nobody can change or undo this transfer now.".to_string();
    }
    let left = usize::try_from(NEEDED - confirmations).unwrap_or(0);
    let more = count_of(left, "confirmation", None);
    format!("{more} to go before it is final.")
}

pub fn progress_of(confirmations: u32) -> f64 {
    f64::from(confirmations) / f64::from(NEEDED) * 100.0
}

pub fn fee_share() -> f64 {
    FEE_USED / FEE_LIMIT * 100.0
}
