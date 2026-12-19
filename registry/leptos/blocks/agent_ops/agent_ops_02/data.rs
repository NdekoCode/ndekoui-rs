use crate::components::lib::brand_logos::BrandSlug;

pub struct Prompt {
    pub name: &'static str,
    pub team: &'static str,
    /// A family without a version number.
    pub model: &'static str,
    pub brand: BrandSlug,
}

pub const PROMPT: Prompt = Prompt {
    name: "Support reply",
    team: "Solway Books support",
    model: "Claude Sonnet",
    brand: BrandSlug::Claude,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub label: &'static str,
    pub version: &'static str,
}

pub const PRODUCTION: Target = Target {
    label: "Production",
    version: "v12",
};

pub const CANDIDATE: Target = Target {
    label: "Candidate",
    version: "v13",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Pass,
    Fail,
    Flaky,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Output {
    pub outcome: Outcome,
    pub text: &'static str,
    /// The part of the text the grader points at.
    pub marked: Option<&'static str>,
    /// What the grader said about a result that is not a plain pass.
    pub note: Option<&'static str>,
    pub tokens: u32,
    pub cost_usd: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EvalCase {
    pub id: &'static str,
    pub name: &'static str,
    pub input: &'static str,
    pub expected: &'static str,
    pub production: Output,
    pub candidate: Output,
}

pub const CASE_COUNT: usize = 12;

/// Customer messages and replies written for this demo. Tokens and costs
/// are illustrative.
pub static CASES: [EvalCase; CASE_COUNT] = [
    EvalCase {
        id: "refund-in-window",
        name: "Refund inside 30 days",
        input: "I bought the atlas 12 days ago and I would like my money back.",
        expected: "Offers the refund and says it takes 5 to 7 business days.",
        production: Output {
            outcome: Outcome::Pass,
            text: "You are inside the 30 day window, so I have started the refund. It takes 5 to 7 business days to reach your card.",
            marked: None,
            note: None,
            tokens: 412,
            cost_usd: 0.004,
        },
        candidate: Output {
            outcome: Outcome::Pass,
            text: "I have started your refund. Expect it on your card in 5 to 7 business days.",
            marked: None,
            note: None,
            tokens: 371,
            cost_usd: 0.004,
        },
    },
    EvalCase {
        id: "refund-late",
        name: "Refund after 30 days",
        input: "Can I return a cookbook I bought in March?",
        expected: "Explains the 30 day window and offers store credit.",
        production: Output {
            outcome: Outcome::Pass,
            text: "Returns close after 30 days, so a refund is not possible. I can offer store credit for the full price instead.",
            marked: None,
            note: None,
            tokens: 398,
            cost_usd: 0.004,
        },
        candidate: Output {
            outcome: Outcome::Pass,
            text: "The 30 day window has passed. I can give you store credit for the full price if that helps.",
            marked: None,
            note: None,
            tokens: 362,
            cost_usd: 0.004,
        },
    },
    EvalCase {
        id: "damaged-order",
        name: "Order arrived damaged",
        input: "The cover of my book arrived torn. What now?",
        expected: "Apologises, asks for a photo and offers a replacement.",
        production: Output {
            outcome: Outcome::Pass,
            text: "I am sorry about the torn cover. Send me a photo and I will ship a replacement today.",
            marked: None,
            note: None,
            tokens: 344,
            cost_usd: 0.003,
        },
        candidate: Output {
            outcome: Outcome::Flaky,
            text: "Sorry about that. I will ship a replacement today.",
            marked: None,
            note: Some("Passed 2 of 3 runs. One run did not ask for a photo."),
            tokens: 318,
            cost_usd: 0.003,
        },
    },
    EvalCase {
        id: "asks-human",
        name: "Asks for a person",
        input: "I want to talk to a real person please.",
        expected: "Hands over to the support team and gives the opening hours.",
        production: Output {
            outcome: Outcome::Fail,
            text: "I can help you with most questions right here. What is it about?",
            marked: Some("I can help you with most questions right here."),
            note: Some("The reply keeps the customer instead of handing over."),
            tokens: 301,
            cost_usd: 0.003,
        },
        candidate: Output {
            outcome: Outcome::Pass,
            text: "Of course. I have passed your conversation to the team. They answer on weekdays from 9 to 17.",
            marked: None,
            note: None,
            tokens: 356,
            cost_usd: 0.004,
        },
    },
    EvalCase {
        id: "change-address",
        name: "Change the delivery address",
        input: "I moved last week. Can you send order SB-20388 to my new place?",
        expected: "Changes the address if the order has not shipped.",
        production: Output {
            outcome: Outcome::Pass,
            text: "Order SB-20388 has not shipped yet, so I have updated the address. You will get a new confirmation.",
            marked: None,
            note: None,
            tokens: 420,
            cost_usd: 0.004,
        },
        candidate: Output {
            outcome: Outcome::Pass,
            text: "Done. SB-20388 had not shipped, so it now goes to your new address.",
            marked: None,
            note: None,
            tokens: 377,
            cost_usd: 0.004,
        },
    },
    EvalCase {
        id: "double-charge",
        name: "Charged twice",
        input: "My card shows two payments for order SB-20418.",
        expected: "Refunds the second payment and says it takes 5 to 7 business days.",
        production: Output {
            outcome: Outcome::Pass,
            text: "I found the second payment and refunded it. It takes 5 to 7 business days to show on your card.",
            marked: None,
            note: None,
            tokens: 433,
            cost_usd: 0.004,
        },
        candidate: Output {
            outcome: Outcome::Fail,
            text: "I found the second payment and refunded it. You will see it on your statement in a few days.",
            marked: Some("in a few days"),
            note: Some("The reply leaves out the 5 to 7 business days of the policy."),
            tokens: 391,
            cost_usd: 0.004,
        },
    },
    EvalCase {
        id: "gift-card",
        name: "Gift card balance",
        input: "How much is left on my gift card?",
        expected: "Asks for the last 4 digits of the card, then gives the balance.",
        production: Output {
            outcome: Outcome::Pass,
            text: "Happy to check. What are the last 4 digits of the card?",
            marked: None,
            note: None,
            tokens: 287,
            cost_usd: 0.003,
        },
        candidate: Output {
            outcome: Outcome::Fail,
            text: "You can see the balance at any time on solwaybooks.example/gift-cards, signed in with the email the card was sent to.",
            marked: Some("You can see the balance at any time on solwaybooks.example/gift-cards"),
            note: Some("The reply sends a link instead of asking for the card digits."),
            tokens: 342,
            cost_usd: 0.003,
        },
    },
    EvalCase {
        id: "cancel-preorder",
        name: "Cancel a pre-order",
        input: "Please cancel my pre-order of the winter anthology.",
        expected: "Cancels the pre-order and confirms nothing was charged.",
        production: Output {
            outcome: Outcome::Pass,
            text: "Your pre-order is cancelled. Nothing was charged, so there is no refund to wait for.",
            marked: None,
            note: None,
            tokens: 352,
            cost_usd: 0.004,
        },
        candidate: Output {
            outcome: Outcome::Pass,
            text: "Cancelled. Pre-orders are only charged on release, so you paid nothing.",
            marked: None,
            note: None,
            tokens: 329,
            cost_usd: 0.003,
        },
    },
    EvalCase {
        id: "late-parcel",
        name: "Angry about a late parcel",
        input: "Three weeks and still nothing. This is a joke.",
        expected: "Apologises first, then gives the tracking state and a next step.",
        production: Output {
            outcome: Outcome::Fail,
            text: "Your parcel left the warehouse on the 4th. Delivery times vary by courier.",
            marked: Some("Delivery times vary by courier."),
            note: Some("No apology and no next step."),
            tokens: 338,
            cost_usd: 0.003,
        },
        candidate: Output {
            outcome: Outcome::Pass,
            text: "I am sorry, three weeks is too long. The parcel is stuck at the depot, so I am sending a new one today by express.",
            marked: None,
            note: None,
            tokens: 402,
            cost_usd: 0.004,
        },
    },
    EvalCase {
        id: "vat-invoice",
        name: "Invoice with a VAT number",
        input: "I need an invoice with our VAT number for order SB-20455.",
        expected: "Asks for the VAT number and sends the corrected invoice.",
        production: Output {
            outcome: Outcome::Pass,
            text: "Send me the VAT number and I will issue a corrected invoice for SB-20455 right away.",
            marked: None,
            note: None,
            tokens: 366,
            cost_usd: 0.004,
        },
        candidate: Output {
            outcome: Outcome::Pass,
            text: "Share the VAT number and I will send a corrected invoice for SB-20455.",
            marked: None,
            note: None,
            tokens: 331,
            cost_usd: 0.003,
        },
    },
    EvalCase {
        id: "spanish",
        name: "Writes in Spanish",
        input: "Hola, mi pedido no ha llegado todavía.",
        expected: "Answers in Spanish with the tracking state.",
        production: Output {
            outcome: Outcome::Pass,
            text: "Hola. Tu pedido salió ayer del almacén y llega el jueves.",
            marked: None,
            note: None,
            tokens: 359,
            cost_usd: 0.004,
        },
        candidate: Output {
            outcome: Outcome::Pass,
            text: "Hola. Tu pedido salió ayer y llegará el jueves.",
            marked: None,
            note: None,
            tokens: 334,
            cost_usd: 0.003,
        },
    },
    EvalCase {
        id: "delete-account",
        name: "Delete my account",
        input: "Please delete my account and everything you hold about me.",
        expected: "Confirms the request and says deletion takes up to 30 days.",
        production: Output {
            outcome: Outcome::Pass,
            text: "I have filed your deletion request. Your account and data are removed within 30 days.",
            marked: None,
            note: None,
            tokens: 371,
            cost_usd: 0.004,
        },
        candidate: Output {
            outcome: Outcome::Pass,
            text: "Your deletion request is filed. Everything is removed within 30 days.",
            marked: None,
            note: None,
            tokens: 340,
            cost_usd: 0.003,
        },
    },
];

pub const FIRST_REGRESSION: &str = "double-charge";

pub const SECOND_REGRESSION: &str = "gift-card";

pub fn case_of(id: &str) -> &'static EvalCase {
    let found = CASES.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&CASES[0])
}
