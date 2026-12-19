pub struct QueueTask {
    pub title: &'static str,
}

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
        title: "Refund for order 4821",
    },
    QueueTask {
        title: "Password reset for the Lubumbashi office",
    },
    QueueTask {
        title: "Invoice copy for March",
    },
    QueueTask {
        title: "Delivery to Goma is a day late",
    },
    QueueTask {
        title: "Question about the API limits",
    },
];
