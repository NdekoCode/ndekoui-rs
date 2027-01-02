#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BillingPeriod {
    Monthly,
    Yearly,
}

pub struct Plan {
    pub product: &'static str,
    pub description: &'static str,
    pub monthly_price: i32,
    pub yearly_price: i32,
    pub yearly_note: &'static str,
    pub features: &'static [&'static str],
    pub action: &'static str,
    pub trial: &'static str,
}

pub const PLAN: Plan = Plan {
    product: "Inkpond",
    description: "Everything Inkpond does, on every device you write on",
    monthly_price: 12,
    yearly_price: 120,
    yearly_note: "Two months free",
    features: &[
        "Unlimited documents and notebooks",
        "Sync on Mac, Windows, iPhone and Android",
        "Every version kept for a year",
        "Export to PDF, EPUB and Markdown",
        "Shared notebooks with up to three people",
    ],
    action: "Start writing",
    trial: "14 days free, cancel from your account at any time",
};

#[derive(Clone)]
pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
    pub footnote: &'static str,
}

pub const SECTION: Section = Section {
    title: "One plan with every part of Inkpond",
    description: "Write on any device, keep every version and export when the draft is done. Pay each month, or once a year for two months free.",
    footnote: "Illustrative prices in US dollars for an example app, taxes added at checkout",
};
