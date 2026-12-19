#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CategoryId {
    Start,
    Payroll,
    People,
    Taxes,
    Payments,
    Account,
}

#[derive(PartialEq)]
pub struct Category {
    pub id: CategoryId,
    pub title: &'static str,
    pub lead: &'static str,
    pub href: &'static str,
}

#[derive(PartialEq)]
pub struct Article {
    pub id: &'static str,
    pub title: &'static str,
    pub category: CategoryId,
    /// Other words people type for the same thing.
    pub terms: &'static str,
    pub href: &'static str,
}

pub struct Site {
    pub name: &'static str,
    pub home_href: &'static str,
    pub search_href: &'static str,
}

pub struct Contact {
    pub person: &'static str,
    pub role: &'static str,
    pub lead: &'static str,
    pub hours: &'static str,
    pub chat_href: &'static str,
    pub email_href: &'static str,
}

pub const SITE: Site = Site {
    name: "Pennywort",
    home_href: "#",
    search_href: "#search",
};

pub const CATEGORIES: &[Category] = &[
    Category {
        id: CategoryId::Start,
        title: "Getting started",
        lead: "Company details, pay schedule and your bank",
        href: "#getting-started",
    },
    Category {
        id: CategoryId::Payroll,
        title: "Running payroll",
        lead: "Runs, payslips, bonuses and corrections",
        href: "#running-payroll",
    },
    Category {
        id: CategoryId::People,
        title: "People",
        lead: "Starters, leavers, salaries and leave",
        href: "#people",
    },
    Category {
        id: CategoryId::Taxes,
        title: "Taxes and filings",
        lead: "Tax codes, monthly returns and year end",
        href: "#taxes",
    },
    Category {
        id: CategoryId::Payments,
        title: "Payments",
        lead: "Bank accounts, pending payments and refunds",
        href: "#payments",
    },
    Category {
        id: CategoryId::Account,
        title: "Account and security",
        lead: "Admins, sign-in and your plan",
        href: "#account",
    },
];

pub const ARTICLES: &[Article] = &[
    Article {
        id: "set-up-company",
        title: "Set up your company",
        category: CategoryId::Start,
        terms: "begin new account details",
        href: "#set-up-company",
    },
    Article {
        id: "invite-accountant",
        title: "Invite your accountant",
        category: CategoryId::Start,
        terms: "bookkeeper access share",
        href: "#invite-accountant",
    },
    Article {
        id: "import-employees",
        title: "Import employees from a spreadsheet",
        category: CategoryId::Start,
        terms: "csv upload staff people",
        href: "#import-employees",
    },
    Article {
        id: "pay-schedule",
        title: "Choose your pay schedule",
        category: CategoryId::Start,
        terms: "monthly weekly payday frequency",
        href: "#pay-schedule",
    },
    Article {
        id: "connect-bank",
        title: "Connect your bank",
        category: CategoryId::Start,
        terms: "bank account link payments",
        href: "#connect-bank",
    },
    Article {
        id: "first-payroll",
        title: "Run your first payroll",
        category: CategoryId::Payroll,
        terms: "pay salaries start",
        href: "#first-payroll",
    },
    Article {
        id: "correct-payslip",
        title: "Correct a payslip after it was sent",
        category: CategoryId::Payroll,
        terms: "mistake wrong amount fix edit",
        href: "#correct-payslip",
    },
    Article {
        id: "pay-bonus",
        title: "Pay a bonus outside the usual run",
        category: CategoryId::Payroll,
        terms: "extra one-off commission",
        href: "#pay-bonus",
    },
    Article {
        id: "undo-run",
        title: "Undo a payroll run before payday",
        category: CategoryId::Payroll,
        terms: "cancel revert mistake",
        href: "#undo-run",
    },
    Article {
        id: "preview-payslips",
        title: "Preview payslips before you approve a run",
        category: CategoryId::Payroll,
        terms: "check review draft",
        href: "#preview-payslips",
    },
    Article {
        id: "change-payday",
        title: "Move the payday of one run",
        category: CategoryId::Payroll,
        terms: "date holiday earlier",
        href: "#change-payday",
    },
    Article {
        id: "payslip-access",
        title: "Let employees see their payslips",
        category: CategoryId::Payroll,
        terms: "portal download send email",
        href: "#payslip-access",
    },
    Article {
        id: "new-starter",
        title: "Add a new starter",
        category: CategoryId::People,
        terms: "hire employee joiner onboarding",
        href: "#new-starter",
    },
    Article {
        id: "leaver",
        title: "Record a leaver and their final pay",
        category: CategoryId::People,
        terms: "resign quit last payslip",
        href: "#leaver",
    },
    Article {
        id: "change-salary",
        title: "Change a salary",
        category: CategoryId::People,
        terms: "raise pay rise rate",
        href: "#change-salary",
    },
    Article {
        id: "unpaid-leave",
        title: "Set up unpaid leave",
        category: CategoryId::People,
        terms: "absence time off",
        href: "#unpaid-leave",
    },
    Article {
        id: "home-address",
        title: "Update a home address",
        category: CategoryId::People,
        terms: "moved contact details",
        href: "#home-address",
    },
    Article {
        id: "tax-code",
        title: "Change a tax code",
        category: CategoryId::Taxes,
        terms: "code notice update",
        href: "#tax-code",
    },
    Article {
        id: "monthly-return",
        title: "File the monthly tax return",
        category: CategoryId::Taxes,
        terms: "submission filing deadline",
        href: "#monthly-return",
    },
    Article {
        id: "year-end",
        title: "Download a year-end summary",
        category: CategoryId::Taxes,
        terms: "annual report payslip totals",
        href: "#year-end",
    },
    Article {
        id: "rejected-filing",
        title: "Fix a rejected filing",
        category: CategoryId::Taxes,
        terms: "error refused resubmit",
        href: "#rejected-filing",
    },
    Article {
        id: "pension",
        title: "How pension contributions are worked out",
        category: CategoryId::Taxes,
        terms: "retirement deduction",
        href: "#pension",
    },
    Article {
        id: "student-loans",
        title: "Student loan deductions",
        category: CategoryId::Taxes,
        terms: "repayment plan",
        href: "#student-loans",
    },
    Article {
        id: "change-bank",
        title: "Change the bank account salaries are paid from",
        category: CategoryId::Payments,
        terms: "switch account details",
        href: "#change-bank",
    },
    Article {
        id: "pending-payment",
        title: "Why a payment is still pending",
        category: CategoryId::Payments,
        terms: "late delayed not arrived salary",
        href: "#pending-payment",
    },
    Article {
        id: "overpayment",
        title: "Recover an overpayment",
        category: CategoryId::Payments,
        terms: "refund paid too much payslip",
        href: "#overpayment",
    },
    Article {
        id: "direct-debit",
        title: "Pay your plan by direct debit",
        category: CategoryId::Payments,
        terms: "billing invoice card",
        href: "#direct-debit",
    },
    Article {
        id: "two-step",
        title: "Turn on two-step sign-in",
        category: CategoryId::Account,
        terms: "security code login",
        href: "#two-step",
    },
    Article {
        id: "another-admin",
        title: "Add another admin",
        category: CategoryId::Account,
        terms: "permissions owner access",
        href: "#another-admin",
    },
    Article {
        id: "change-plan",
        title: "Change your plan",
        category: CategoryId::Account,
        terms: "upgrade downgrade price",
        href: "#change-plan",
    },
];

pub const POPULAR_IDS: &[&str] = &[
    "first-payroll",
    "correct-payslip",
    "new-starter",
    "change-bank",
    "year-end",
];

pub const CONTACT: Contact = Contact {
    person: "Dana Whitfield",
    role: "Support lead",
    lead: "Dana and the support team answer within one working day.",
    hours: "Monday to Friday, 8:00 to 18:00 CET",
    chat_href: "#chat",
    email_href: "mailto:help@pennywort.example",
};
