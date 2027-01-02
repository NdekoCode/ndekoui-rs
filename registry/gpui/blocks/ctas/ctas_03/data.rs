#[derive(PartialEq, Clone)]
pub struct QueueTask {
    pub id: &'static str,
    pub title: &'static str,
}

#[derive(Clone)]
pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
    pub placeholder: &'static str,
    pub email_label: &'static str,
}

pub const SECTION: Section = Section {
    title: "Start Monday with an empty queue",
    description: "Use your work email and Ferrywell sorts the conversations already waiting in your inbox. What it can answer lands in Done before you open the first one.",
    placeholder: "you@company.com",
    email_label: "Work email",
};

#[derive(Clone)]
pub struct Queue {
    pub title: &'static str,
    pub badge: &'static str,
}

pub const QUEUE: Queue = Queue {
    title: "Support queue",
    badge: "Sample queue",
};

pub const TASKS: &[QueueTask] = &[
    QueueTask {
        id: "refund",
        title: "Refund for order 4821",
    },
    QueueTask {
        id: "password",
        title: "Password reset for the Lubumbashi office",
    },
    QueueTask {
        id: "invoice",
        title: "Invoice copy for March",
    },
    QueueTask {
        id: "delivery",
        title: "Delivery to Goma is a day late",
    },
    QueueTask {
        id: "limits",
        title: "Question about the API limits",
    },
];
