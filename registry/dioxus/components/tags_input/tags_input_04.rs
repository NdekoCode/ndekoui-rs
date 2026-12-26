use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, CircleDashedIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::tags_input::TagsInput;

const CARD: &str = "bg-background hairline-ring ring-border grid w-full min-w-0 max-w-3xl gap-1 rounded-2xl p-1 md:grid-cols-[1fr_16rem]";

const FORM: &str = "bg-card hairline-ring ring-border flex min-w-0 flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FEWEST_TOPICS: usize = 2;

const MOST_TOPICS: usize = 5;

const TOPICS: [&str; 8] = [
    "Rivers",
    "Walking",
    "Maps",
    "Birdwatching",
    "Slow travel",
    "Trains",
    "Winter",
    "Camping",
];

const COLOURS: [&str; 5] = [
    "var(--series-1)",
    "var(--series-2)",
    "var(--series-3)",
    "var(--series-4)",
    "var(--series-5)",
];

fn topic_offers() -> Vec<String> {
    TOPICS.map(str::to_string).to_vec()
}

fn colour_of(index: usize) -> &'static str {
    COLOURS[index % COLOURS.len()]
}

fn checks_of(title: &str, topics: &[String], writers: &[String]) -> [(&'static str, bool); 3] {
    [
        ("A title", !title.trim().is_empty()),
        ("At least 2 topics", topics.len() >= FEWEST_TOPICS),
        ("Somebody signed it", !writers.is_empty()),
    ]
}

fn byline_of(writers: &[String]) -> String {
    match writers {
        [] => "Nobody signed it yet".to_string(),
        [writer] => format!("By {writer}"),
        [others @ .., last] => format!("By {} and {last}", others.join(", ")),
    }
}

fn shown_title_of(title: &str) -> String {
    let title = title.trim();
    if title.is_empty() {
        return "Untitled story".to_string();
    }
    title.to_string()
}

fn publish_label_of(is_online: bool) -> &'static str {
    if is_online {
        return "Take it offline";
    }
    "Publish the story"
}

#[component]
pub fn TagsInput04() -> Element {
    let mut title = use_signal(|| "Following the Vell on foot".to_string());
    let mut topics = use_signal(|| vec!["Rivers".to_string()]);
    let mut writers = use_signal(|| vec!["Ilse Marrow".to_string()]);
    let mut is_online = use_signal(|| false);
    let checks = checks_of(&title.read(), &topics.read(), &writers.read());
    let is_ready = checks.iter().all(|(_, is_done)| *is_done);
    let shown_title = shown_title_of(&title.read());
    let byline = byline_of(&writers.read());
    rsx! {
        section { aria_label: "Story details", class: CARD,
            div { class: FORM,
                Field {
                    FieldLabel { "Title" }
                    Input {
                        disabled: is_online(),
                        value: title(),
                        on_value_change: move |next: String| title.set(next),
                    }
                }
                TagsInput {
                    label: "Topics",
                    placeholder: "Add a topic",
                    max: MOST_TOPICS,
                    suggestions: topic_offers(),
                    disabled: is_online(),
                    value: topics(),
                    on_value_change: move |next: Vec<String>| topics.set(next),
                }
                TagsInput {
                    label: "Writers",
                    placeholder: "Add a writer, then a comma",
                    disabled: is_online(),
                    value: writers(),
                    on_value_change: move |next: Vec<String>| writers.set(next),
                }
                ul { class: "flex flex-wrap gap-x-4 gap-y-1",
                    for (name , is_done) in checks {
                        li { key: "{name}", class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                            if is_done {
                                CheckIcon { class: "text-success-foreground size-3.5" }
                                span { class: "sr-only", "Done:" }
                            } else {
                                CircleDashedIcon { class: "size-3.5" }
                                span { class: "sr-only", "To do:" }
                            }
                            "{name}"
                        }
                    }
                }
                if is_online() {
                    Button { variant: ButtonVariant::Outline, onclick: move |_| is_online.set(false),
                        "{publish_label_of(true)}"
                    }
                } else {
                    Button { disabled: !is_ready, onclick: move |_| is_online.set(true), "{publish_label_of(false)}" }
                }
            }
            article { aria_label: "Preview", class: "flex min-w-0 flex-col gap-2.5 p-4",
                MeshTile { seed: "river walk", class: "aspect-video h-auto w-full rounded-lg" }
                h3 { class: "text-sm font-medium text-balance break-words", "{shown_title}" }
                p { class: "text-muted-foreground text-xs", "{byline}" }
                div { class: "flex flex-wrap gap-1",
                    for (index , topic) in topics.cloned().into_iter().enumerate() {
                        span { key: "{topic}", class: "transition-[scale,opacity] duration-150 starting:scale-90 starting:opacity-0",
                            Chip { color: colour_of(index), "{topic}" }
                        }
                    }
                }
                p { "aria-live": "polite", class: "text-success-foreground text-xs",
                    if is_online() {
                        "Online now"
                    }
                }
            }
        }
    }
}
