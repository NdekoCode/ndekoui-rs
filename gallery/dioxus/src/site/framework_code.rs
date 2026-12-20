//! The code of an item or of a docs file, in Leptos or in Dioxus. It comes
//! from the site when it is first shown, as ndekoui's `code-dialog.tsx`
//! loads it: a skeleton stands in for it, and a failure offers to try again.

use dioxus::prelude::*;

use super::code_files::{CodeFile, CodeSource};
use super::framework_switch::{DRAWN_WITH, FrameworkTabs};
use super::frameworks::Framework;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::skeleton::Skeleton;

const SKELETON_LINES: [&str; 6] = [
    "h-3 bg-white/10 w-2/3",
    "h-3 bg-white/10 w-1/2",
    "h-3 bg-white/10 w-5/6",
    "h-3 bg-white/10 w-1/3",
    "h-3 bg-white/10 w-3/4",
    "h-3 bg-white/10 w-2/5",
];

/// Returns the text at the address it receives, or `null` when the site does
/// not give it.
const READ_TEXT: &str = r#"
const address = await dioxus.recv();
try {
  const response = await fetch(address);
  if (!response.ok) {
    return null;
  }
  return await response.text();
} catch (error) {
  return null;
}
"#;

async fn files_at(source: CodeSource, framework: Framework) -> Option<Vec<CodeFile>> {
    let script = document::eval(READ_TEXT);
    let address = source.address(framework);
    script.send(address).ok()?;
    let answer = script.join::<Option<String>>().await;
    let answer = answer.ok().flatten()?;
    source.files_in(answer)
}

#[component]
fn CodeLoading() -> Element {
    rsx! {
        div {
            class: "flex flex-col gap-2.5 p-4",
            "aria-busy": "true",
            "aria-label": "Loading the code",
            for class in SKELETON_LINES {
                Skeleton { key: "{class}", class }
            }
        }
    }
}

#[component]
fn CodeError(on_retry: EventHandler<()>) -> Element {
    rsx! {
        div {
            role: "alert",
            class: "flex flex-col items-start gap-3 p-4 text-[13px] text-white/80",
            p { "The code could not load. Check your connection, then try again." }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| on_retry.call(()),
                "Try again"
            }
        }
    }
}

/// The code in one framework: its skeleton, its files, or its error.
#[component]
fn LoadedCode(
    source: CodeSource,
    framework: Framework,
    draw: Callback<Vec<CodeFile>, Element>,
    on_retry: EventHandler<()>,
) -> Element {
    let files = use_resource(move || files_at(source, framework));
    match files.cloned() {
        None => rsx! {
            CodeLoading {}
        },
        Some(Some(files)) => draw.call(files),
        Some(None) => rsx! {
            CodeError { on_retry }
        },
    }
}

/// The tabs that choose a framework, over the code in it.
#[component]
pub fn FrameworkCode(
    source: CodeSource,
    /// Draws the files on their surface.
    draw: Callback<Vec<CodeFile>, Element>,
    /// The surface the code sits on.
    surface: &'static str,
) -> Element {
    let mut chosen = use_signal(|| DRAWN_WITH);
    let mut attempt = use_signal(|| 0_u32);
    // A choice or a new try keys the code, so it starts over and no late
    // answer lands in its place.
    let showings = [(chosen(), attempt())];
    rsx! {
        div { class: "flex min-w-0 flex-col gap-2",
            FrameworkTabs {
                chosen: chosen(),
                on_choose: move |framework| chosen.set(framework),
                label: "Framework of the code",
            }
            div { class: surface,
                for (framework, attempt_number) in showings {
                    LoadedCode {
                        key: "{framework.slug()}-{attempt_number}",
                        source,
                        framework,
                        draw,
                        on_retry: move |()| attempt += 1,
                    }
                }
            }
        }
    }
}
