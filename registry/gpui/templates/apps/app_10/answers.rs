use super::data::{FILES, PROJECTS};
use super::format::{count_label_of, first_sentence_of, word_count_of};
use super::model::{Block, BlockKind};

const STEPS_TITLE: &str = "Next steps";

#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub prompt: &'a str,
    pub quote: Option<&'a str>,
    pub files: &'a [u32],
    pub project: usize,
    pub blocks: &'a [Block],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub text: String,
    pub blocks: Option<Vec<Block>>,
}

fn has_any(prompt: &str, words: &[&str]) -> bool {
    words.iter().any(|word| prompt.contains(word))
}

pub fn answer_to(request: &Request) -> Answer {
    let prompt = request.prompt.to_lowercase();
    if let Some(quote) = request.quote {
        return tightened(request, quote);
    }
    if has_any(&prompt, &["short", "cut", "trim"]) {
        return shortened(request);
    }
    if has_any(&prompt, &["checklist", "steps", "list"]) {
        return with_steps(request);
    }
    if has_any(&prompt, &["title", "headline"]) {
        return retitled(request);
    }
    described(request)
}

fn tightened(request: &Request, quote: &str) -> Answer {
    let shorter = first_sentence_of(quote);
    if shorter == quote {
        let text = "That passage is a single sentence already, so I left it as it is. Tell me which word bothers you and I will change it.";
        return Answer {
            text: text.to_string(),
            blocks: None,
        };
    }
    let mut blocks = request.blocks.to_vec();
    for block in &mut blocks {
        if block.text == quote {
            block.text = shorter.clone();
        }
    }
    let text = "I tightened the passage you picked and kept its first sentence. The rest of the page is untouched.";
    Answer {
        text: text.to_string(),
        blocks: Some(blocks),
    }
}

fn shortened(request: &Request) -> Answer {
    let before = word_count_of(request.blocks);
    let mut blocks = request.blocks.to_vec();
    for block in &mut blocks {
        if block.kind == BlockKind::Text {
            block.text = first_sentence_of(&block.text);
        }
    }
    let after = word_count_of(&blocks);
    if after == before {
        return Answer {
            text: format!(
                "The page holds {before} words and every paragraph is one sentence. Cutting more would lose a fact, so I stopped."
            ),
            blocks: None,
        };
    }
    Answer {
        text: format!(
            "I went from {before} to {after} words. Each paragraph keeps its first sentence. If a detail is missed, step back one version in the canvas."
        ),
        blocks: Some(blocks),
    }
}

fn with_steps(request: &Request) -> Answer {
    let has_steps = request.blocks.iter().any(|block| block.text == STEPS_TITLE);
    if has_steps {
        return Answer {
            text: "The checklist is at the end of the page already. Edit a line there, or tell me what to add."
                .to_string(),
            blocks: None,
        };
    }
    let mut blocks = request.blocks.to_vec();
    blocks.push(Block {
        kind: BlockKind::Heading,
        text: STEPS_TITLE.to_string(),
    });
    for step in PROJECTS[request.project].steps {
        blocks.push(Block {
            kind: BlockKind::Point,
            text: step.to_string(),
        });
    }
    Answer {
        text: "I added three steps at the end of the page. They follow the order of the work, and none has an owner yet."
            .to_string(),
        blocks: Some(blocks),
    }
}

fn retitled(request: &Request) -> Answer {
    let title = PROJECTS[request.project].other_title;
    let mut blocks = request.blocks.to_vec();
    let first = blocks.first_mut();
    let Some(block) = first.filter(|block| block.text != title) else {
        return Answer {
            text:
                "This is the title I would keep. Give me a tone or a length and I will try others."
                    .to_string(),
            blocks: None,
        };
    };
    block.text = title.to_string();
    Answer {
        text: format!("I changed the title to \"{title}\". The old one is one version back."),
        blocks: Some(blocks),
    }
}

fn described(request: &Request) -> Answer {
    let words = word_count_of(request.blocks);
    let headings = request
        .blocks
        .iter()
        .filter(|block| block.kind == BlockKind::Heading);
    let sections = count_label_of(headings.count(), "section", "sections");
    let read = read_label_of(request.files);
    Answer {
        text: format!(
            "{read} The page has {sections} and {words} words. I can shorten it, add a checklist of next steps or look for another title. You can also pick a passage in the canvas and ask about that one."
        ),
        blocks: None,
    }
}

fn read_label_of(files: &[u32]) -> String {
    let known = FILES.iter().filter(|file| files.contains(&file.id));
    let names: Vec<&str> = known.map(|file| file.name).collect();
    if names.is_empty() {
        return "I looked at the page in the canvas, no file was attached.".to_string();
    }
    format!("I looked at {} next to the page.", names.join(" and "))
}
