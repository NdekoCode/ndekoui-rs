//! The deploy session of ndekoui's Terminal page, as
//! `app/docs/terminal/terminal-deploy.tsx` draws it.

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

#[component]
pub fn TerminalDeploy() -> impl IntoView {
    view! {
        <div class="w-full max-w-xl px-4">
            <Terminal title="Deploy log" prompt="~/field-notes $" lines=deploy_lines() />
        </div>
    }
}
