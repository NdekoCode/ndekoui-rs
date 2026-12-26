use crate::components::lib::agent_run::SeriesSlot;

pub const PIPELINE_NAME: &str = "Help center answers";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PortType {
    Documents,
    Chunks,
    Vectors,
    Text,
}

pub const PORT_TYPES: [PortType; 4] = [
    PortType::Documents,
    PortType::Chunks,
    PortType::Vectors,
    PortType::Text,
];

pub fn type_word_of(port: PortType) -> &'static str {
    match port {
        PortType::Documents => "Documents",
        PortType::Chunks => "Chunks",
        PortType::Vectors => "Vectors",
        PortType::Text => "Text",
    }
}

pub fn type_series_of(port: PortType) -> SeriesSlot {
    match port {
        PortType::Documents => SeriesSlot::One,
        PortType::Chunks => SeriesSlot::Two,
        PortType::Vectors => SeriesSlot::Three,
        PortType::Text => SeriesSlot::Four,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NodeId {
    Load,
    Split,
    Embed,
    Search,
    Answer,
}

#[derive(Clone, Copy)]
pub struct NodeSpec {
    pub id: NodeId,
    pub key: &'static str,
    pub out_press: &'static str,
    pub title: &'static str,
    pub input: Option<PortType>,
    pub output: PortType,
    pub column: u32,
    pub is_aside: bool,
    pub working_line: &'static str,
    pub run_ms: u64,
}

pub static NODES: [NodeSpec; 5] = [
    NodeSpec {
        id: NodeId::Load,
        key: "load",
        out_press: "out-load",
        title: "Load documents",
        input: None,
        output: PortType::Documents,
        column: 0,
        is_aside: false,
        working_line: "Reading the help center",
        run_ms: 800,
    },
    NodeSpec {
        id: NodeId::Split,
        key: "split",
        out_press: "out-split",
        title: "Split into chunks",
        input: Some(PortType::Documents),
        output: PortType::Chunks,
        column: 1,
        is_aside: true,
        working_line: "Cutting at headings",
        run_ms: 1100,
    },
    NodeSpec {
        id: NodeId::Embed,
        key: "embed",
        out_press: "out-embed",
        title: "Embed",
        input: Some(PortType::Chunks),
        output: PortType::Vectors,
        column: 2,
        is_aside: false,
        working_line: "Embedding the chunks",
        run_ms: 1300,
    },
    NodeSpec {
        id: NodeId::Search,
        key: "search",
        out_press: "out-search",
        title: "Search",
        input: Some(PortType::Vectors),
        output: PortType::Chunks,
        column: 3,
        is_aside: true,
        working_line: "Ranking the closest chunks",
        run_ms: 1000,
    },
    NodeSpec {
        id: NodeId::Answer,
        key: "answer",
        out_press: "out-answer",
        title: "Answer",
        input: Some(PortType::Chunks),
        output: PortType::Text,
        column: 4,
        is_aside: false,
        working_line: "Writing the answer",
        run_ms: 1400,
    },
];

pub fn node_of(id: NodeId) -> &'static NodeSpec {
    let index = id as usize;
    &NODES[index]
}

pub fn node_id_of(value: &str) -> Option<NodeId> {
    let node = NODES.iter().find(|candidate| candidate.key == value)?;
    Some(node.id)
}

pub struct Link {
    pub from: NodeId,
    pub to: NodeId,
}

pub const LINKS: [Link; 3] = [
    Link {
        from: NodeId::Load,
        to: NodeId::Split,
    },
    Link {
        from: NodeId::Split,
        to: NodeId::Embed,
    },
    Link {
        from: NodeId::Search,
        to: NodeId::Answer,
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EmbedModelId {
    Small,
    Large,
}

impl EmbedModelId {
    pub fn value(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Large => "large",
        }
    }
}

pub struct EmbedModel {
    pub value: EmbedModelId,
    pub label: &'static str,
    pub dimensions: u32,
}

pub static EMBED_MODELS: [EmbedModel; 2] = [
    EmbedModel {
        value: EmbedModelId::Small,
        label: "Lumen Embed Small",
        dimensions: 384,
    },
    EmbedModel {
        value: EmbedModelId::Large,
        label: "Lumen Embed Large",
        dimensions: 1024,
    },
];

#[derive(Clone, PartialEq)]
pub struct Params {
    pub chunk_size: u32,
    pub model: EmbedModelId,
    pub top_k: u32,
    pub prompt: String,
}

pub struct Steps {
    pub min: u32,
    pub max: u32,
    pub step: u32,
}

pub const CHUNK_SIZE: Steps = Steps {
    min: 200,
    max: 1200,
    step: 100,
};

pub const TOP_K: Steps = Steps {
    min: 1,
    max: 10,
    step: 1,
};

pub fn initial_params() -> Params {
    Params {
        chunk_size: 400,
        model: EmbedModelId::Small,
        top_k: 5,
        prompt: "How do I export my invoices?".to_string(),
    }
}

pub const ARTICLE_COUNT: u32 = 42;

pub const TOTAL_TOKENS: u32 = 109_200;

pub struct Passage {
    pub title: &'static str,
    pub score: &'static str,
}

pub const PASSAGES: [Passage; 3] = [
    Passage {
        title: "Export invoices as CSV",
        score: "0.91",
    },
    Passage {
        title: "Download a receipt",
        score: "0.84",
    },
    Passage {
        title: "Change the billing email",
        score: "0.77",
    },
];

pub const ANSWER_TEXT: &str =
    "Open Billing, choose Invoices, then Export. The file is sent to your email.";

pub const EMBED_FAILURE: &str = "The embedding service timed out after 30s";
