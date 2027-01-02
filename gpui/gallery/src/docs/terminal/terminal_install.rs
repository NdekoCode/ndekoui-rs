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

fn install_lines() -> Vec<TerminalLine> {
    vec![
        command("npx shadcn@latest add https://ui.ndekocode.dev/r/motion-marquee.json"),
        late_output("Checking registry", TerminalTone::Muted, 500),
        late_output("Installing dependencies", TerminalTone::Muted, 900),
        output("Created 1 file", TerminalTone::Success),
        output("  components/core/marquee.tsx", TerminalTone::Muted),
    ]
}

pub struct TerminalInstall {
    key: Key,
}

component!(TerminalInstall);
ndekoui_gpui::default_new!(TerminalInstall);

#[allow(dead_code)]
impl TerminalInstall {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TerminalInstall {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().w_full().max_w(rems(36.0)).px_4())
            .child(Terminal::new().title("Install").lines(install_lines()))
    }
}
