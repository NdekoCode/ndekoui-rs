//! `get_design_guidelines`: the rules for writing UI that looks and moves
//! like ndekoui, in short or one section of the design system at a time.

use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;

use super::catalogue::words_joined;
use super::check_length;

/// The short version an agent reads before it writes UI. Each rule points to
/// the section that explains it.
const KEY_RULES: &str = include_str!("design/rules.md");
const DESIGN_SYSTEM: &str = include_str!("design/system.md");
const SECTION_MARK: &str = "\n## ";
const ALL_SECTIONS: &str = "all";
const MAX_SECTION_LENGTH: usize = 80;

#[derive(Deserialize, JsonSchema)]
pub struct GuidelinesArguments {
    /// A section number or title ("7", "motion"), or "all" for the whole design system
    #[schemars(length(max = MAX_SECTION_LENGTH))]
    section: Option<String>,
}

struct Section {
    number: &'static str,
    title: &'static str,
    slug: String,
    body: &'static str,
}

impl Section {
    /// A section from the text after its `## `, whose first line is its
    /// numbered title.
    fn of(text: &'static str) -> Self {
        let (heading, body) = text.split_once('\n').unwrap_or((text, ""));
        let (number, title) = heading.split_once(". ").unwrap_or(("", heading));
        Self {
            number,
            title,
            slug: slug_of(title),
            body: body.trim_end(),
        }
    }

    fn line(&self) -> String {
        format!("{}. {}", self.number, self.title)
    }

    fn markdown(&self) -> String {
        format!("## {}\n{}", self.line(), self.body)
    }
}

pub fn answer(arguments: &GuidelinesArguments) -> Result<CallToolResult, String> {
    let asked = arguments.section.as_deref().unwrap_or_default();
    check_length("section", asked, 0, MAX_SECTION_LENGTH)?;
    let sections = sections();
    if asked.is_empty() {
        return Ok(text_answer(overview(&sections)));
    }
    let wanted = slug_of(asked);
    if wanted == ALL_SECTIONS {
        return Ok(text_answer(DESIGN_SYSTEM.to_string()));
    }
    let Some(section) = find_section(&sections, &wanted) else {
        let titles = section_lines(&sections).join(", ");
        return Err(format!(
            "No section matches \"{asked}\". Sections: {titles}"
        ));
    };
    Ok(text_answer(section.markdown()))
}

fn sections() -> Vec<Section> {
    let chunks = DESIGN_SYSTEM.split(SECTION_MARK);
    // What comes before the first section is the introduction.
    chunks.skip(1).map(Section::of).collect()
}

fn section_lines(sections: &[Section]) -> Vec<String> {
    sections.iter().map(Section::line).collect()
}

fn overview(sections: &[Section]) -> String {
    let list = section_lines(sections).join("\n");
    format!(
        "{KEY_RULES}\n## Sections of the design system\nPass one as section to read it in full.\n{list}\n"
    )
}

/// The section of that number, that title, or a title that starts so.
fn find_section<'a>(sections: &'a [Section], wanted: &str) -> Option<&'a Section> {
    if wanted.is_empty() {
        return None;
    }
    let mut all = sections.iter();
    let exact = all.find(|section| section.number == wanted || section.slug == wanted);
    let mut again = sections.iter();
    exact.or_else(|| again.find(|section| section.slug.starts_with(wanted)))
}

fn slug_of(text: &str) -> String {
    let lowered = text.to_lowercase();
    words_joined(&lowered, '-')
}

fn text_answer(text: String) -> CallToolResult {
    let block = ContentBlock::text(text);
    CallToolResult::success(vec![block])
}
