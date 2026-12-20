use std::collections::BTreeMap;

use crate::components::lib::brand_logos::BrandSlug;

use super::model::ToolId;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolField {
    pub id: &'static str,
    pub label: &'static str,
    pub value: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolAction {
    pub id: &'static str,
    pub label: &'static str,
    /// An event starts a flow. An action runs inside it.
    pub is_event: bool,
    /// What the step calls its result, and what the result holds: {{order.total}}.
    pub namespace: &'static str,
    pub outputs: &'static [&'static str],
    pub fields: &'static [ToolField],
}

/// A known product wears its real mark. Kestrel Post is invented, so it wears a drawn one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ToolMark {
    Brand(BrandSlug),
    Company(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tool {
    pub id: ToolId,
    pub name: &'static str,
    pub mark: ToolMark,
    pub actions: &'static [ToolAction],
}

pub const SUPPORT_MAILBOX: &str = "support@alderbank.example";

pub static TOOLS: [Tool; 10] = [
    Tool {
        id: ToolId::Gmail,
        name: "Gmail",
        mark: ToolMark::Brand(BrandSlug::Gmail),
        actions: &[
            ToolAction {
                id: "new-email",
                label: "New email",
                is_event: true,
                namespace: "email",
                outputs: &["from", "subject", "body"],
                fields: &[ToolField {
                    id: "mailbox",
                    label: "Mailbox",
                    value: SUPPORT_MAILBOX,
                }],
            },
            ToolAction {
                id: "send-reply",
                label: "Send a reply",
                is_event: false,
                namespace: "sent",
                outputs: &["time"],
                fields: &[
                    ToolField {
                        id: "from",
                        label: "From",
                        value: SUPPORT_MAILBOX,
                    },
                    ToolField {
                        id: "body",
                        label: "Body",
                        value: "{{reply}}",
                    },
                ],
            },
            ToolAction {
                id: "add-label",
                label: "Add a label",
                is_event: false,
                namespace: "label",
                outputs: &["name"],
                fields: &[ToolField {
                    id: "label",
                    label: "Label",
                    value: "Answered",
                }],
            },
        ],
    },
    Tool {
        id: ToolId::Stripe,
        name: "Stripe",
        mark: ToolMark::Brand(BrandSlug::Stripe),
        actions: &[
            ToolAction {
                id: "find-payment",
                label: "Find a payment",
                is_event: false,
                namespace: "order",
                outputs: &["id", "total", "item"],
                fields: &[ToolField {
                    id: "order",
                    label: "Order number",
                    value: "{{topic.order}}",
                }],
            },
            ToolAction {
                id: "refund",
                label: "Issue a refund",
                is_event: false,
                namespace: "refund",
                outputs: &["amount", "status"],
                fields: &[
                    ToolField {
                        id: "payment",
                        label: "Payment",
                        value: "{{order.id}}",
                    },
                    ToolField {
                        id: "amount",
                        label: "Amount",
                        value: "{{order.total}}",
                    },
                ],
            },
        ],
    },
    Tool {
        id: ToolId::Linear,
        name: "Linear",
        mark: ToolMark::Brand(BrandSlug::Linear),
        actions: &[ToolAction {
            id: "open-issue",
            label: "Open an issue",
            is_event: false,
            namespace: "issue",
            outputs: &["url"],
            fields: &[
                ToolField {
                    id: "team",
                    label: "Team",
                    value: "Support",
                },
                ToolField {
                    id: "title",
                    label: "Title",
                    value: "{{email.subject}}",
                },
            ],
        }],
    },
    Tool {
        id: ToolId::Notion,
        name: "Notion",
        mark: ToolMark::Brand(BrandSlug::Notion),
        actions: &[ToolAction {
            id: "add-page",
            label: "Add a page",
            is_event: false,
            namespace: "page",
            outputs: &["url"],
            fields: &[
                ToolField {
                    id: "database",
                    label: "Database",
                    value: "Customer notes",
                },
                ToolField {
                    id: "title",
                    label: "Title",
                    value: "{{email.subject}}",
                },
            ],
        }],
    },
    Tool {
        id: ToolId::Github,
        name: "GitHub",
        mark: ToolMark::Brand(BrandSlug::GitHub),
        actions: &[ToolAction {
            id: "open-issue",
            label: "Open an issue",
            is_event: false,
            namespace: "ticket",
            outputs: &["url"],
            fields: &[
                ToolField {
                    id: "repository",
                    label: "Repository",
                    value: "alderbank/shop",
                },
                ToolField {
                    id: "title",
                    label: "Title",
                    value: "{{email.subject}}",
                },
            ],
        }],
    },
    Tool {
        id: ToolId::Googledrive,
        name: "Google Drive",
        mark: ToolMark::Brand(BrandSlug::GoogleDrive),
        actions: &[ToolAction {
            id: "save-file",
            label: "Save a file",
            is_event: false,
            namespace: "file",
            outputs: &["url"],
            fields: &[
                ToolField {
                    id: "folder",
                    label: "Folder",
                    value: "Support, replies",
                },
                ToolField {
                    id: "name",
                    label: "File name",
                    value: "{{topic.order}}",
                },
            ],
        }],
    },
    Tool {
        id: ToolId::Shopify,
        name: "Shopify",
        mark: ToolMark::Brand(BrandSlug::Shopify),
        actions: &[ToolAction {
            id: "find-order",
            label: "Find an order",
            is_event: false,
            namespace: "purchase",
            outputs: &["items", "address"],
            fields: &[ToolField {
                id: "order",
                label: "Order number",
                value: "{{topic.order}}",
            }],
        }],
    },
    Tool {
        id: ToolId::Airtable,
        name: "Airtable",
        mark: ToolMark::Brand(BrandSlug::Airtable),
        actions: &[ToolAction {
            id: "add-record",
            label: "Add a record",
            is_event: false,
            namespace: "record",
            outputs: &["id"],
            fields: &[ToolField {
                id: "table",
                label: "Table",
                value: "Order questions",
            }],
        }],
    },
    Tool {
        id: ToolId::Zendesk,
        name: "Zendesk",
        mark: ToolMark::Brand(BrandSlug::Zendesk),
        actions: &[ToolAction {
            id: "add-note",
            label: "Add a note",
            is_event: false,
            namespace: "note",
            outputs: &["id"],
            fields: &[ToolField {
                id: "note",
                label: "Note",
                value: "{{topic.label}}",
            }],
        }],
    },
    Tool {
        id: ToolId::Calder,
        name: "Kestrel Post",
        mark: ToolMark::Company("Kestrel Post"),
        actions: &[ToolAction {
            id: "track-parcel",
            label: "Track a parcel",
            is_event: false,
            namespace: "parcel",
            outputs: &["status", "due"],
            fields: &[ToolField {
                id: "order",
                label: "Order number",
                value: "{{topic.order}}",
            }],
        }],
    },
];

pub fn tool_of(id: ToolId) -> &'static Tool {
    let tool = TOOLS.iter().find(|candidate| candidate.id == id);
    tool.unwrap_or(&TOOLS[0])
}

pub fn action_of(tool: &Tool, action_id: &str) -> &'static ToolAction {
    let actions = tool.actions;
    let action = actions.iter().find(|candidate| candidate.id == action_id);
    action.unwrap_or(&actions[0])
}

pub fn values_of(action: &ToolAction) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    for field in action.fields {
        let id = field.id.to_string();
        let value = field.value.to_string();
        values.insert(id, value);
    }
    values
}
