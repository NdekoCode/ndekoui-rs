use crate::components::lib::agent_run::SeriesSlot;

/// The offer the section announces.
pub struct Offer {
    pub product: &'static str,
    pub label: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
}

pub const OFFER: Offer = Offer {
    product: "Lumo",
    label: "Launch offer",
    title: "Founding members get three perks",
    lead: "The offer closes when the clock runs out or the spots are claimed, whichever comes first.",
};

const HOUR_MS: f64 = 3_600_000.0;

const MINUTE_MS: f64 = 60_000.0;

const SECOND_MS: f64 = 1000.0;

const OFFER_HOURS_MS: f64 = 54.0 * HOUR_MS;

const OFFER_MINUTES_MS: f64 = 41.0 * MINUTE_MS;

const OFFER_SECONDS_MS: f64 = 12.0 * SECOND_MS;

pub const OFFER_LENGTH_MS: f64 = OFFER_HOURS_MS + OFFER_MINUTES_MS + OFFER_SECONDS_MS;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PerkId {
    Price,
    Call,
    Credits,
}

impl PerkId {
    /// The perk's place in a `Claimed` count.
    pub const fn index(self) -> usize {
        match self {
            Self::Price => 0,
            Self::Call => 1,
            Self::Credits => 2,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Perk {
    pub id: PerkId,
    pub title: &'static str,
    pub detail: &'static str,
    pub cap: u32,
    pub claimed_at_load: u32,
    pub series: SeriesSlot,
}

pub const PERKS: [Perk; 3] = [
    Perk {
        id: PerkId::Price,
        title: "Founding price",
        detail: "Keep $12 a month for as long as you stay, instead of $24",
        cap: 500,
        claimed_at_load: 396,
        series: SeriesSlot::One,
    },
    Perk {
        id: PerkId::Call,
        title: "Setup call",
        detail: "A 30 minute call with the team to wire your first agent",
        cap: 60,
        claimed_at_load: 34,
        series: SeriesSlot::Two,
    },
    Perk {
        id: PerkId::Credits,
        title: "Bonus credits",
        detail: "5,000 credits added to your first month",
        cap: 400,
        claimed_at_load: 255,
        series: SeriesSlot::Three,
    },
];

/// Spots taken in one perk at a time of the demonstration.
pub struct Join {
    pub id: PerkId,
    pub count: u32,
}

pub const JOINS: [Join; 7] = [
    Join {
        id: PerkId::Price,
        count: 9,
    },
    Join {
        id: PerkId::Credits,
        count: 14,
    },
    Join {
        id: PerkId::Call,
        count: 2,
    },
    Join {
        id: PerkId::Price,
        count: 11,
    },
    Join {
        id: PerkId::Credits,
        count: 8,
    },
    Join {
        id: PerkId::Call,
        count: 3,
    },
    Join {
        id: PerkId::Price,
        count: 7,
    },
];

pub const DEMO_CLAIM: PerkId = PerkId::Call;

/// The spots claimed in each perk, at the perk's `PerkId::index`.
pub type Claimed = [u32; 3];

const fn claimed_at_load_of() -> Claimed {
    let mut claimed = [0; 3];
    let mut position = 0;
    while position < PERKS.len() {
        let perk = PERKS[position];
        let index = perk.id.index();
        claimed[index] = perk.claimed_at_load;
        position += 1;
    }
    claimed
}

pub const CLAIMED_AT_LOAD: Claimed = claimed_at_load_of();

pub fn perk_of(id: PerkId) -> Perk {
    let found = PERKS.iter().find(|candidate| candidate.id == id);
    let Some(perk) = found else {
        return PERKS[0];
    };
    *perk
}

pub fn share_of(claimed: u32, cap: u32) -> f64 {
    if cap == 0 {
        return 0.0;
    }
    let claimed_count = f64::from(claimed);
    let cap_count = f64::from(cap);
    let share = claimed_count / cap_count;
    share.min(1.0)
}
