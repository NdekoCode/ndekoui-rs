use super::model::{Dispute, Event, Payment, Payout, Stage, State};

fn payment(id: u32, who: &'static str, what: &'static str, cents: i64) -> Payment {
    Payment {
        id,
        who,
        what,
        cents,
        refunded: 0,
        fee: cents * 29 / 1_000 + 30,
        state: State::Paid,
        method: "Card ending 4417",
        time: "Today, 09:12",
        dispute: None,
        events: vec![
            Event::new("Checkout started", "From the order page", "09:10"),
            Event::new("Payment accepted", "Confirmed by the bank", "09:12"),
        ],
    }
}

fn dispute(reason: &'static str, due: &'static str) -> Option<Dispute> {
    Some(Dispute {
        reason,
        due,
        stage: Stage::Open,
        sent: 0,
    })
}

fn opened(reason: &'static str) -> Event {
    Event::new("Dispute opened", reason, "Yesterday")
}

pub const PROOFS: [&str; 4] = [
    "Receipt sent to the customer",
    "Proof of delivery",
    "Messages with the customer",
    "Refund policy they accepted",
];

pub const REASONS: [&str; 3] = ["Customer asked", "Paid twice", "Item missing"];

pub const TAKINGS: [f64; 14] = [
    412.0, 380.0, 505.0, 468.0, 610.0, 724.0, 690.0, 455.0, 520.0, 588.0, 640.0, 702.0, 815.0,
    768.0,
];

pub fn first_payments() -> Vec<Payment> {
    vec![
        payment(4021, "Ilse Vandermeer", "Oak stool, 2 pieces", 18_400),
        Payment {
            method: "Bank debit",
            time: "Today, 08:47",
            state: State::Pending,
            events: vec![Event::new(
                "Debit requested",
                "Banks take up to 3 days",
                "08:47",
            )],
            ..payment(4020, "Studio Kestrel", "Meeting table", 124_000)
        },
        Payment {
            time: "Today, 08:15",
            ..payment(4019, "Dario Feld", "Linen lamp", 8_900)
        },
        Payment {
            method: "Card ending 0932",
            time: "Yesterday, 17:30",
            dispute: dispute("Says the parcel never arrived", "Answer before Friday"),
            events: vec![
                Event::new("Payment accepted", "Confirmed by the bank", "2 Nov"),
                Event::new("Parcel handed over", "Signed at the door", "5 Nov"),
                opened("Says the parcel never arrived"),
            ],
            ..payment(4018, "Greta Osei", "Wall shelf, walnut", 21_600)
        },
        Payment {
            method: "Card ending 7710",
            time: "Yesterday, 15:02",
            state: State::Failed,
            events: vec![
                Event::new("Checkout started", "From the order page", "15:01"),
                Event::new("Card declined", "Not enough funds", "15:02"),
            ],
            ..payment(4017, "Marlon Reyes", "Reading chair", 64_500)
        },
        Payment {
            time: "Yesterday, 11:26",
            refunded: 4_000,
            events: vec![
                Event::new("Payment accepted", "Confirmed by the bank", "11:26"),
                Event::new("$40.00 refunded", "Item missing", "14:08"),
            ],
            ..payment(4016, "Petra Lindholm", "Desk set, 5 pieces", 15_200)
        },
        Payment {
            method: "Card ending 2284",
            time: "Monday, 18:44",
            dispute: dispute("Does not recognise the payment", "Answer before Tuesday"),
            events: vec![
                Event::new("Payment accepted", "Confirmed by the bank", "28 Oct"),
                opened("Does not recognise the payment"),
            ],
            ..payment(4015, "Hugo Amsel", "Coat stand", 11_800)
        },
        Payment {
            time: "Monday, 13:09",
            ..payment(4014, "Atelier Moss", "Bench, custom length", 87_000)
        },
        Payment {
            method: "Bank debit",
            time: "Monday, 10:31",
            ..payment(4013, "Yara Benedetti", "Side table", 23_900)
        },
    ]
}

pub fn first_payouts() -> Vec<Payout> {
    vec![
        Payout::new(212, "Monday", 184_250, true),
        Payout::new(211, "Last Thursday", 96_480, true),
        Payout::new(210, "Last Monday", 210_730, true),
        Payout::new(209, "2 weeks ago", 142_015, true),
    ]
}
