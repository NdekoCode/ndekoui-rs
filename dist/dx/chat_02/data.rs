#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelValue {
    Swift,
    Deep,
}

impl ModelValue {
    /// The value as the select holds it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Swift => "swift",
            Self::Deep => "deep",
        }
    }
}

pub struct Model {
    pub value: ModelValue,
    pub label: &'static str,
    pub hint: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentKind {
    Document,
    Image,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Attachment {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub kind: AttachmentKind,
}

pub const MODELS: [Model; 2] = [
    Model {
        value: ModelValue::Swift,
        label: "Quill Swift",
        hint: "Quick drafts and rewrites",
    },
    Model {
        value: ModelValue::Deep,
        label: "Quill Deep",
        hint: "Careful edits on long pages",
    },
];

/// The model a select value names, if it names one.
pub fn model_value_of(value: &str) -> Option<ModelValue> {
    let found = MODELS.iter().find(|model| model.value.as_str() == value);
    found.map(|model| model.value)
}

pub const SUGGESTIONS: [&str; 3] = [
    "Summarise this page in five lines",
    "Rewrite the intro for new hires",
    "Turn my meeting notes into a checklist",
];

pub fn seed_attachments() -> Vec<Attachment> {
    vec![Attachment {
        id: "seed-notes".to_string(),
        name: "Interview notes, March.pdf".to_string(),
        size: 186_000,
        kind: AttachmentKind::Document,
    }]
}

pub const MAX_FILES: usize = 4;

pub const MAX_BYTES: u64 = 10 * 1024 * 1024;

pub const SENDING_MS: u64 = 1100;

pub const SENT_MS: u64 = 1400;
