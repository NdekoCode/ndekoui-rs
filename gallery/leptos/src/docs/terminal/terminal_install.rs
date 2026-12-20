//! The install session of ndekoui's Terminal page, as
//! `app/docs/terminal/terminal-install.tsx` draws it.

use leptos::prelude::*;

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

#[component]
pub fn TerminalInstall() -> impl IntoView {
    view! {
        <div class="w-full max-w-xl px-4">
            <Terminal title="Install" lines=install_lines() />
        </div>
    }
}
