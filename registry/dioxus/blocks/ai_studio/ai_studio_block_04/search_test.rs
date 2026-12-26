use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::SearchIcon;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::{PASSAGES, Source, found_for, name_of};
use super::panel::{ENTER, HINT, PanelCard, WELL};

const TRIES: [&str; 3] = [
    "How long can I keep a bike?",
    "Are you open on Sunday?",
    "What does a day cost?",
];

fn status_of(count: usize) -> String {
    if count == 0 {
        return "Nothing found. The assistant would say that it does not know.".to_string();
    }
    let passages = count_of(count, "passage", None);
    format!("{passages}, closest first")
}

#[component]
pub fn SearchTest(sources: Vec<Source>) -> Element {
    let mut draft = use_signal(|| TRIES[0].to_string());
    let mut question = use_signal(|| TRIES[0].to_string());
    let found = found_for(&question.read(), &sources);

    rsx! {
        PanelCard {
            title: "Try a question",
            hint: "Only the sources that are switched on are searched.",
            note: "Simulated search on shared words.",
            form {
                class: "flex gap-1.5",
                onsubmit: move |event: FormEvent| {
                    event.prevent_default();
                    question.set(draft());
                },
                Input {
                    value: draft(),
                    aria_label: "Question",
                    placeholder: "Ask as a customer would",
                    on_value_change: move |next: String| draft.set(next),
                }
                Button { r#type: "submit", size: ButtonSize::Icon, aria_label: "Search the sources",
                    SearchIcon {}
                }
            }
            div { class: "flex flex-wrap gap-1.5",
                for sample in TRIES {
                    Button {
                        key: "{sample}",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_| {
                            draft.set(sample.to_string());
                            question.set(sample.to_string());
                        },
                        "{sample}"
                    }
                }
            }
            p { role: "status", class: HINT, {status_of(found.len())} }
            ol { class: "flex flex-col gap-1.5",
                for index in found.iter().copied() {
                    li { key: "{index}", class: cn(&[WELL, ENTER, "flex flex-col gap-1 p-3"]),
                        p { class: "text-[13px] text-pretty", "{PASSAGES[index].text}" }
                        p { class: cn(&[HINT, "break-words"]), "{name_of(PASSAGES[index].source, &sources)}, {PASSAGES[index].place}" }
                    }
                }
            }
        }
    }
}
