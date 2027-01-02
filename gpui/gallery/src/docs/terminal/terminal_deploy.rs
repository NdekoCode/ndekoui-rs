use ndekoui_gpui::prelude::*;

use crate::components::core::terminal::{Terminal, TerminalLine, TerminalTone};

fn command(text: &str) -> TerminalLine {
    TerminalLine::Command {
        text: text.to_string(),
    }
}

fn output(text: &str, tone: TerminalTone) -> TerminalLine {
    TerminalLine::Output {
        text: text.to_string(),
        tone,
        delay: None,
    }
}

fn late_output(text: &str, tone: TerminalTone, delay: u64) -> TerminalLine {
    TerminalLine::Output {
        text: text.to_string(),
        tone,
        delay: Some(delay),
    }
}

fn deploy_lines() -> Vec<TerminalLine> {
    vec![
        command("pnpm build"),
        late_output("Compiled in 4.2s", TerminalTone::Muted, 700),
        output("Generated 38 static pages", TerminalTone::Muted),
        command("harbor deploy --prod"),
        late_output("Uploading 214 files", TerminalTone::Muted, 900),
        output("2 images are larger than 1 MB", TerminalTone::Warning),
        output(
            "Live at https://field-notes.example.com",
            TerminalTone::Success,
        ),
    ]
}

pub struct TerminalDeploy {
    key: Key,
}

component!(TerminalDeploy);
ndekoui_gpui::default_new!(TerminalDeploy);

#[allow(dead_code)]
impl TerminalDeploy {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TerminalDeploy {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(36.0)).px_4())
            .child(
                Terminal::new()
                    .title("Deploy log")
                    .prompt("~/field-notes $")
                    .lines(deploy_lines()),
            )
    }
}
