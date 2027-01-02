//! What would change in a file, line by line. The colours are for a terminal only.

use clap::builder::styling::{AnsiColor, Style};
use similar::TextDiff;

use crate::install::{self, Action, Step};

const CONTEXT: usize = 3;
const REMOVED: Style = AnsiColor::Red.on_default();
const ADDED: Style = AnsiColor::Green.on_default();
const PLACE: Style = AnsiColor::Cyan.on_default();

pub fn print(target: &str, before: &str, after: &str) {
    let text = lines(target, before, after);
    for line in text.lines() {
        let style = style_of(line);
        anstream::println!("{style}{line}{style:#}");
    }
}

/// The files of the project that differ from the registry, each with its lines.
pub fn print_steps(steps: &[Step]) -> Result<(), String> {
    for step in steps {
        let is_different = matches!(step.action, Action::Keep | Action::Replace);
        if !is_different {
            continue;
        }
        let before = install::read_text(&step.path, &step.target)?.unwrap_or_default();
        println!();
        print(&step.target, &before, &step.content);
    }
    Ok(())
}

fn lines(target: &str, before: &str, after: &str) -> String {
    let after = install::plain_ends(after);
    let changes = TextDiff::from_lines(before, after.as_str());
    let mut unified = changes.unified_diff();
    let yours = format!("{target} (yours)");
    let registry = format!("{target} (registry)");
    unified.context_radius(CONTEXT);
    unified.header(&yours, &registry);
    unified.to_string()
}

fn style_of(line: &str) -> Style {
    match line.chars().next() {
        Some('-') => REMOVED,
        Some('+') => ADDED,
        Some('@') => PLACE,
        _ => Style::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_the_lines_that_change() {
        let text = lines("a.rs", "one\ntwo\n", "one\nthree\n");
        let expected =
            "--- a.rs (yours)\n+++ a.rs (registry)\n@@ -1,2 +1,2 @@\n one\n-two\n+three\n";
        assert_eq!(text, expected);
    }

    #[test]
    fn reads_the_line_ends_of_windows_as_the_others() {
        assert_eq!(lines("a.rs", "one\n", "one\r\n"), "");
    }
}
