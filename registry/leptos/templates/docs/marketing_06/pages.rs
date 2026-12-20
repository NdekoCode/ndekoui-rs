#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Info,
    Warning,
    Tip,
}

#[derive(PartialEq)]
pub struct PageLink {
    pub page_id: PageId,
    pub label: &'static str,
}

#[derive(PartialEq)]
pub enum Block {
    Text {
        text: &'static str,
    },
    List {
        items: &'static [&'static str],
    },
    Code {
        code: &'static str,
    },
    Callout {
        tone: Tone,
        text: &'static str,
    },
    Install,
    Table {
        head: &'static [&'static str],
        rows: &'static [[&'static str; 2]],
    },
    Links {
        links: &'static [PageLink],
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PageId {
    Installation,
    Approvals,
    Events,
}

impl PageId {
    pub fn id(self) -> &'static str {
        match self {
            Self::Installation => "installation",
            Self::Approvals => "approvals",
            Self::Events => "events",
        }
    }
}

#[derive(PartialEq)]
pub struct Section {
    pub id: &'static str,
    pub title: &'static str,
    pub blocks: &'static [Block],
}

#[derive(PartialEq)]
pub struct DocPage {
    pub id: PageId,
    pub category: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
    pub sections: &'static [Section],
}

/// An invented SDK: its names, keys and addresses are illustrative.
pub const PAGES: &[DocPage] = &[
    DocPage {
        id: PageId::Installation,
        category: "Get started",
        title: "Installation",
        lead: "Add Wickerline to a Node app in a few minutes. Let the command line write the setup, or follow the steps by hand.",
        sections: &[
            Section {
                id: "requirements",
                title: "Requirements",
                blocks: &[Block::List {
                    items: &[
                        "Node 20 or later",
                        "A Wickerline project and its project key, under Settings, then Keys",
                        "An agent that calls tools, written with any framework",
                    ],
                }],
            },
            Section {
                id: "install",
                title: "Install",
                blocks: &[Block::Install],
            },
            Section {
                id: "key",
                title: "Add your key",
                blocks: &[
                    Block::Text {
                        text: "Copy the project key from Settings, then Keys, and put it in your environment. The SDK reads it once, when your agent starts.",
                    },
                    Block::Code {
                        code: "WICKERLINE_KEY=wl_pk_live_4d1a",
                    },
                    Block::Callout {
                        tone: Tone::Warning,
                        text: "Only the project key belongs in your app. The admin key starts with wl_ak_ and stays on your server.",
                    },
                ],
            },
            Section {
                id: "check",
                title: "Check that it works",
                blocks: &[
                    Block::Text {
                        text: "Wrap one run of your agent and start it. The run appears in your dashboard within a few seconds, with every step in order.",
                    },
                    Block::Code {
                        code: "import { record } from '@wickerline/sdk';\n\nconst run = await record('weekly-digest', agent);\nconsole.log(run.url);",
                    },
                    Block::Callout {
                        tone: Tone::Tip,
                        text: "Start it twice. Each run keeps its own timeline, so you can compare two runs side by side.",
                    },
                ],
            },
            Section {
                id: "next",
                title: "Next steps",
                blocks: &[Block::Links {
                    links: &[
                        PageLink {
                            page_id: PageId::Approvals,
                            label: "Hold a step for a person",
                        },
                        PageLink {
                            page_id: PageId::Events,
                            label: "Read the run events",
                        },
                    ],
                }],
            },
        ],
    },
    DocPage {
        id: PageId::Approvals,
        category: "Build",
        title: "Hold a step for a person",
        lead: "Some steps should wait for an answer: sending money, deleting data, writing to a customer. Mark them, and the run stops there until someone decides.",
        sections: &[
            Section {
                id: "mark",
                title: "Mark a step",
                blocks: &[
                    Block::Text {
                        text: "Pass `approval: required` to a step. The step does not start until a person answers, and the rest of the run waits behind it.",
                    },
                    Block::Code {
                        code: "await run.step('refund', { approval: 'required' }, async () => {\n  await payments.refund(order.id, order.total);\n});",
                    },
                    Block::Callout {
                        tone: Tone::Info,
                        text: "A step that waits costs nothing. The run is saved and picks up where it stopped.",
                    },
                ],
            },
            Section {
                id: "answer",
                title: "Answer from your app",
                blocks: &[
                    Block::Text {
                        text: "Wickerline sends an `approval.requested` event to your webhook. Show it to a person, then send their answer back with one call.",
                    },
                    Block::Code {
                        code: "await wickerline.approvals.answer(event.approvalId, {\n  decision: 'approved',\n  by: person.email,\n});",
                    },
                ],
            },
            Section {
                id: "timeout",
                title: "Set a timeout",
                blocks: &[
                    Block::Text {
                        text: "A request nobody answers should not hold a run forever. Set how long it waits, and what happens when the time is up.",
                    },
                    Block::List {
                        items: &[
                            "deny: the step is skipped and the run goes on",
                            "fail: the run stops with the reason `approval_timeout`",
                            "extend: ask once more, then deny",
                        ],
                    },
                    Block::Callout {
                        tone: Tone::Warning,
                        text: "Answers are final. A step that was denied does not run again unless you start the run again.",
                    },
                ],
            },
            Section {
                id: "who",
                title: "Who can answer",
                blocks: &[Block::Text {
                    text: "Any member with the Approver role. A request goes to the whole role, and the first answer wins.",
                }],
            },
        ],
    },
    DocPage {
        id: PageId::Events,
        category: "Reference",
        title: "Run events",
        lead: "Every run sends a stream of events. This page lists the ones you can receive at a webhook or read from the API.",
        sections: &[
            Section {
                id: "shape",
                title: "Shape of an event",
                blocks: &[
                    Block::Text {
                        text: "Each event has a type, the run it belongs to, a time and the fields of its type.",
                    },
                    Block::Code {
                        code: "{\n  \"type\": \"call.finished\",\n  \"runId\": \"run_8f2c\",\n  \"at\": \"2026-03-09T09:41:07Z\",\n  \"call\": { \"tool\": \"quickbooks\", \"status\": \"done\" }\n}",
                    },
                ],
            },
            Section {
                id: "types",
                title: "Event types",
                blocks: &[Block::Table {
                    head: &["Type", "When it is sent"],
                    rows: &[
                        ["run.started", "A run begins"],
                        ["step.updated", "A step starts, finishes or fails"],
                        ["call.started", "An agent starts a tool call"],
                        ["call.finished", "A tool call returns or fails"],
                        ["approval.requested", "A step waits for a person"],
                        ["approval.answered", "A person approves or denies"],
                        ["run.finished", "A run ends, with its final status"],
                    ],
                }],
            },
            Section {
                id: "delivery",
                title: "Delivery and retries",
                blocks: &[
                    Block::Text {
                        text: "Events are delivered at least once. Your endpoint answers with a 2xx status within ten seconds, or Wickerline tries again after 1, 5 and 30 minutes.",
                    },
                    Block::Callout {
                        tone: Tone::Info,
                        text: "Keep the id of each event you handled, so a second delivery of the same event changes nothing.",
                    },
                ],
            },
            Section {
                id: "verify",
                title: "Verify the signature",
                blocks: &[
                    Block::Text {
                        text: "Every delivery carries a signature header. Check it before you trust the body.",
                    },
                    Block::Code {
                        code: "const isValid = verify(body, request.headers['wickerline-signature']);",
                    },
                ],
            },
        ],
    },
];

pub fn page_of(page_id: PageId) -> &'static DocPage {
    let page = PAGES.iter().find(|candidate| candidate.id == page_id);
    let Some(page) = page else {
        return &PAGES[0];
    };
    page
}
