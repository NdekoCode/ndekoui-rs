use super::data::{
    ANSWER_TEXT, ARTICLE_COUNT, EMBED_MODELS, NODES, NodeId, PASSAGES, Params, TOTAL_TOKENS,
    node_of, type_word_of,
};
use super::session::Wire;

/// An input takes one wire, so a node has at most one source. An output may feed several nodes.
pub fn source_of(links: &[Wire], id: NodeId) -> Option<NodeId> {
    let link = links.iter().find(|candidate| candidate.to == id)?;
    Some(link.from)
}

/// A node and every node its output reaches, in no particular order.
pub fn downstream_of(links: &[Wire], id: NodeId) -> Vec<NodeId> {
    let mut reached: Vec<NodeId> = Vec::new();
    let mut pending = vec![id];
    let mut current = pending.pop();
    while let Some(visited) = current {
        let is_new = !reached.contains(&visited);
        if is_new {
            reached.push(visited);
            let fed = links.iter().filter(|link| link.from == visited);
            for link in fed {
                pending.push(link.to);
            }
        }
        current = pending.pop();
    }
    reached
}

/// Why the output of one node cannot feed another, said in one sentence, or none when it can. The
/// types of the two ports have to match, and a node never ends up fed by its own output.
pub fn refusal_of(links: &[Wire], from: NodeId, to: NodeId) -> Option<String> {
    let source = node_of(from);
    let target = node_of(to);
    if from == to {
        return Some(format!("{} cannot feed itself", source.title));
    }
    let Some(wanted_type) = target.input else {
        return Some(format!("{} takes no input", target.title));
    };
    if source.output != wanted_type {
        let wanted = type_word_of(wanted_type);
        let given = type_word_of(source.output);
        let reason = format!(
            "{} takes {wanted}. {} gives {given}",
            target.title, source.title
        );
        return Some(reason);
    }
    let reached = downstream_of(links, to);
    if reached.contains(&from) {
        return Some(format!("That would feed {} its own output", source.title));
    }
    None
}

pub fn missing_input_of(links: &[Wire], id: NodeId) -> Option<String> {
    let node = node_of(id);
    let input = node.input?;
    let is_fed = source_of(links, id).is_some();
    if is_fed {
        return None;
    }
    let word = type_word_of(input);
    Some(format!("{word} is not connected"))
}

fn is_ready(links: &[Wire], placed: &[NodeId], id: NodeId) -> bool {
    let Some(source) = source_of(links, id) else {
        return true;
    };
    placed.contains(&source)
}

/// Every node after the one that feeds it: the order a run follows.
pub fn order_of(links: &[Wire]) -> Vec<NodeId> {
    let mut placed: Vec<NodeId> = Vec::new();
    let mut waiting: Vec<NodeId> = NODES.iter().map(|node| node.id).collect();
    while !waiting.is_empty() {
        let mut ready: Vec<NodeId> = Vec::new();
        for id in &waiting {
            if is_ready(links, &placed, *id) {
                ready.push(*id);
            }
        }
        if ready.is_empty() {
            placed.extend(waiting);
            return placed;
        }
        placed.extend(ready.iter().copied());
        waiting.retain(|id| !ready.contains(id));
    }
    placed
}

fn setting_of(id: NodeId, params: &Params) -> String {
    match id {
        NodeId::Split => params.chunk_size.to_string(),
        NodeId::Embed => params.model.value().to_string(),
        NodeId::Search => params.top_k.to_string(),
        NodeId::Answer => params.prompt.clone(),
        NodeId::Load => String::new(),
    }
}

fn key_of(id: NodeId) -> &'static str {
    node_of(id).key
}

/// What a node would compute now: its own setting and everything upstream of it. A node whose
/// signature has not changed since it last ran is served from its cache.
pub fn signature_of(links: &[Wire], params: &Params, id: NodeId) -> String {
    let source = source_of(links, id);
    let mut upstream = "-".to_string();
    if let Some(source) = source {
        upstream = signature_of(links, params, source);
    }
    let key = key_of(id);
    let setting = setting_of(id, params);
    format!("{key}:{setting}({upstream})")
}

/// `Math.round` of a share of the tokens: the chunks a chunk size makes.
fn chunk_count_of(params: &Params) -> u32 {
    let share = f64::from(TOTAL_TOKENS) / f64::from(params.chunk_size);
    share.round() as u32
}

/// How many items a node hands on: articles, chunks, vectors, passages, then one answer.
fn count_of(links: &[Wire], params: &Params, id: NodeId) -> u32 {
    if id == NodeId::Load {
        return ARTICLE_COUNT;
    }
    if id == NodeId::Split {
        return chunk_count_of(params);
    }
    if id == NodeId::Answer {
        return 1;
    }
    let source = source_of(links, id);
    let mut incoming = 0;
    if let Some(source) = source {
        incoming = count_of(links, params, source);
    }
    if id == NodeId::Search {
        return params.top_k.min(incoming);
    }
    incoming
}

fn counted(count: u32, word: &str) -> String {
    if count == 1 {
        return format!("1 {word}");
    }
    format!("{count} {word}s")
}

/// The preview a node shows once it has run.
#[derive(Clone, PartialEq)]
pub struct NodeResult {
    pub headline: String,
    pub lines: Vec<String>,
}

const SHOWN_PASSAGES: usize = 2;

fn dimensions_of(params: &Params) -> u32 {
    let model = EMBED_MODELS
        .iter()
        .find(|candidate| candidate.value == params.model);
    let Some(model) = model else {
        return 0;
    };
    model.dimensions
}

fn passage_line_of(title: &str, score: &str) -> String {
    format!("{title} · {score}")
}

/// The preview a node shows once it has run. The figures follow the settings and are illustrative.
pub fn result_of(links: &[Wire], params: &Params, id: NodeId) -> NodeResult {
    let count = count_of(links, params, id);
    if id == NodeId::Load {
        return NodeResult {
            headline: counted(count, "article"),
            lines: vec!["From the help center".to_string()],
        };
    }
    if id == NodeId::Split {
        let line = format!("About {} tokens each", params.chunk_size);
        return NodeResult {
            headline: counted(count, "chunk"),
            lines: vec![line],
        };
    }
    if id == NodeId::Embed {
        let line = format!("{} dimensions", dimensions_of(params));
        return NodeResult {
            headline: counted(count, "vector"),
            lines: vec![line],
        };
    }
    if id == NodeId::Search {
        let shown_count = (count as usize).min(SHOWN_PASSAGES);
        let shown = PASSAGES.iter().take(shown_count);
        let lines = shown
            .map(|passage| passage_line_of(passage.title, passage.score))
            .collect();
        return NodeResult {
            headline: counted(count, "passage"),
            lines,
        };
    }
    let words = ANSWER_TEXT.split(' ').count();
    NodeResult {
        headline: counted(words as u32, "word"),
        lines: vec![ANSWER_TEXT.to_string()],
    }
}
