use dioxus::prelude::*;

use super::code_files::{CodeFile, CodeSource};
use super::framework_switch::{FrameworkTabs, use_chosen_framework};
use super::frameworks::{Framework, NOT_IN_GPUI};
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
    if let Some(files) = source.files_read(framework) {
        return Some(files);
    }
    let script = document::eval(READ_TEXT);
    let address = source.address(framework);
    script.send(address).ok()?;
    let answer = script.join::<Option<String>>().await;
    let answer = answer.ok().flatten()?;
    source.files_in(framework, answer)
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

#[component]
fn NotWritten() -> Element {
    rsx! {
        p { class: "p-4 text-[13px] text-pretty text-white/80", {NOT_IN_GPUI} }
    }
}

#[component]
fn LoadedCode(
    source: CodeSource,
    framework: Framework,
    draw: Callback<Vec<CodeFile>, Element>,
    on_retry: EventHandler<()>,
) -> Element {
    let read = use_hook(|| source.files_read(framework));
    let files = use_resource(move || files_at(source, framework));
    let shown = files.cloned().or(read.map(Some));
    match shown {
        None => rsx! {
            CodeLoading {}
        },
        Some(Some(files)) => draw.call(files),
        Some(None) => rsx! {
            CodeError { on_retry }
        },
    }
}

#[component]
pub fn FrameworkCode(
    source: CodeSource,
    draw: Callback<Vec<CodeFile>, Element>,
    surface: &'static str,
) -> Element {
    let site_choice = use_chosen_framework();
    let mut picked = use_signal(|| None::<Framework>);
    let chosen = picked().unwrap_or(site_choice());
    let mut attempt = use_signal(|| 0_u32);
    let written = source.written_for(chosen);
    let showings = written.map(|source| (source, attempt()));
    rsx! {
        div { class: "flex min-w-0 flex-col gap-2",
            FrameworkTabs {
                chosen,
                on_choose: move |framework| picked.set(Some(framework)),
                label: "Framework of the code",
            }
            div { class: surface,
                if written.is_none() {
                    NotWritten {}
                }
                for (source, attempt_number) in showings {
                    LoadedCode {
                        key: "{chosen.slug()}-{attempt_number}",
                        source,
                        framework: chosen,
                        draw,
                        on_retry: move |()| attempt += 1,
                    }
                }
            }
        }
    }
}
