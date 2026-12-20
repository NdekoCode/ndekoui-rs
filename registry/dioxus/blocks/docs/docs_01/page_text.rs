use super::data::{
    CHECK_CODE, CHECK_TEXT, INIT_ARGS, KEY_CODE, KEYS_TEXT, KEYS_WARNING, MANUAL_STEPS, Manager,
    NEXT_STEPS, PACKAGE, PAGE, REQUIREMENTS, adder_of, runner_of,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TextFormat {
    Plain,
    Markdown,
}

fn heading_of(text: &str, level: usize, format: TextFormat) -> String {
    if format == TextFormat::Plain {
        return text.to_string();
    }
    let marks = "#".repeat(level);
    format!("{marks} {text}")
}

fn code_of(code: &str, language: &str, format: TextFormat) -> String {
    if format == TextFormat::Plain {
        return code.to_string();
    }
    format!("```{language}\n{code}\n```")
}

fn bullet_of(text: &str, format: TextFormat) -> String {
    if format == TextFormat::Plain {
        return text.to_string();
    }
    format!("- {text}")
}

fn manual_lines_of(manager: Manager, format: TextFormat) -> Vec<String> {
    let mut lines = Vec::new();
    for (index, step) in MANUAL_STEPS.iter().enumerate() {
        let number = index + 1;
        lines.push(format!("{number}. {}", step.title));
        if step.id == "package" {
            let command = format!("{} {PACKAGE}", adder_of(manager));
            lines.push(code_of(&command, "sh", format));
        }
        if let Some(code) = step.code {
            lines.push(code_of(code, "tsx", format));
        }
    }
    lines
}

/// The whole page as text, plain or in Markdown, with the commands of `manager`.
pub fn page_text_of(manager: Manager, format: TextFormat) -> String {
    let init_command = format!("{} {INIT_ARGS}", runner_of(manager));
    let requirements = REQUIREMENTS.iter().map(|line| bullet_of(line, format));
    let requirements = requirements.collect::<Vec<_>>();
    let next_steps = NEXT_STEPS.iter().map(|step| bullet_of(step.title, format));
    let next_steps = next_steps.collect::<Vec<_>>();
    let manual_lines = manual_lines_of(manager, format);
    let blocks = [
        heading_of(PAGE.title, 1, format),
        PAGE.lead.to_string(),
        heading_of("Requirements", 2, format),
        requirements.join("\n"),
        heading_of("Install", 2, format),
        "With the command line:".to_string(),
        code_of(&init_command, "sh", format),
        "By hand:".to_string(),
        manual_lines.join("\n"),
        heading_of("Add your keys", 2, format),
        KEYS_TEXT.to_string(),
        code_of(KEY_CODE, "sh", format),
        KEYS_WARNING.to_string(),
        heading_of("Check that it works", 2, format),
        CHECK_TEXT.to_string(),
        code_of(CHECK_CODE, "tsx", format),
        heading_of("Next steps", 2, format),
        next_steps.join("\n"),
    ];
    blocks.join("\n\n")
}
