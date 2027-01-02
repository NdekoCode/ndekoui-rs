use ndekoui_gpui::icons::{
    BellIcon, ClockIcon, FileTextIcon, Icon, MailIcon, SendIcon, WalletIcon,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MediaId {
    Invoice,
    Reminders,
    Payments,
}

pub struct FeatureRow {
    pub id: MediaId,
    pub icon: Icon,
    pub title: &'static str,
    pub description: &'static str,
    pub link_label: &'static str,
}

#[derive(Clone)]
pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
}

pub const SECTION: Section = Section {
    title: "Everything between the last tracked hour and the paid invoice",
    description: "Three steps that usually live in three tools, kept in one place and in the right order.",
};

pub const ROWS: &[FeatureRow] = &[
    FeatureRow {
        id: MediaId::Invoice,
        icon: FileTextIcon,
        title: "Draft invoices from the hours you tracked",
        description: "Pick a client and a period. Tallyfold groups the time by task, applies each rate and leaves a draft for you to check line by line.",
        link_label: "How drafts work",
    },
    FeatureRow {
        id: MediaId::Reminders,
        icon: BellIcon,
        title: "Reminders that stay polite",
        description: "Choose the tone and the rhythm once. Tallyfold follows up on late invoices and stops the moment a payment arrives.",
        link_label: "Set up reminders",
    },
    FeatureRow {
        id: MediaId::Payments,
        icon: WalletIcon,
        title: "Payments land beside the invoice",
        description: "Clients pay by card or bank transfer from the link in the email. The invoice turns paid and the books follow the same day.",
        link_label: "See payment options",
    },
];

#[derive(Clone)]
pub struct InvoiceLine {
    pub description: &'static str,
    pub hours: i32,
    pub rate: i32,
}

pub struct Invoice {
    pub number: &'static str,
    pub client: &'static str,
    pub period: &'static str,
    pub status: &'static str,
    pub lines: &'static [InvoiceLine],
}

pub const INVOICE: Invoice = Invoice {
    number: "TF-0142",
    client: "Harbor & Finch Studio",
    period: "1 to 31 October",
    status: "Draft",
    lines: &[
        InvoiceLine {
            description: "Brand workshop",
            hours: 6,
            rate: 90,
        },
        InvoiceLine {
            description: "Website copy",
            hours: 14,
            rate: 75,
        },
        InvoiceLine {
            description: "Review rounds",
            hours: 3,
            rate: 75,
        },
    ],
};

pub struct Reminder {
    pub icon: Icon,
    pub title: &'static str,
    pub date: &'static str,
    pub status: &'static str,
    pub color: &'static str,
}

pub const REMINDERS: &[Reminder] = &[
    Reminder {
        icon: SendIcon,
        title: "Invoice sent",
        date: "Mon 3 Nov",
        status: "Delivered",
        color: "var(--success)",
    },
    Reminder {
        icon: MailIcon,
        title: "Friendly reminder",
        date: "Mon 10 Nov",
        status: "Opened",
        color: "var(--info)",
    },
    Reminder {
        icon: ClockIcon,
        title: "Second reminder",
        date: "Mon 17 Nov",
        status: "Scheduled",
        color: "var(--warning)",
    },
];

#[derive(Clone)]
pub struct Payment {
    pub client: &'static str,
    pub invoice: &'static str,
    pub amount: i32,
    pub status: &'static str,
    pub color: &'static str,
}

pub const PAYMENTS: &[Payment] = &[
    Payment {
        client: "Harbor & Finch Studio",
        invoice: "TF-0142",
        amount: 1815,
        status: "Paid",
        color: "var(--success)",
    },
    Payment {
        client: "Okafor Bakery",
        invoice: "TF-0139",
        amount: 640,
        status: "Paid",
        color: "var(--success)",
    },
    Payment {
        client: "Lune Architects",
        invoice: "TF-0137",
        amount: 2300,
        status: "Due Friday",
        color: "var(--warning)",
    },
];
