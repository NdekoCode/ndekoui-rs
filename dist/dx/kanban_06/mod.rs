use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlusIcon, XIcon};

use crate::components::kanban_06::parts::board::{KanbanBoard, KanbanZone, LANE, LANES, Landing};
use crate::components::kanban_06::parts::lane_head::LaneHead;
use crate::components::kanban_06::parts::moves::{Zone, cards_in, sent_to, without_card};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const ADD_ROW: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center gap-2 rounded-md px-2 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const LONGEST: usize = 80;

const STAGES: [(&str, &str, &str); 3] = [
    ("idea", "Ideas", "var(--series-3)"),
    ("writing", "Writing", "var(--series-1)"),
    ("issue", "In the May issue", "var(--series-2)"),
];

const FIRST_STORIES: [(&str, &str); 5] = [
    ("story-1", "Who repaints the lighthouse each spring"),
    ("story-2", "A day with the ferry captain"),
    ("story-3", "Recipe: nettle soup"),
    ("story-4", "The harbour in 1954, in letters"),
    ("story-5", "Readers' photos of the storm"),
];

#[derive(Clone, Debug, PartialEq)]
struct Story {
    id: String,
    title: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Removal {
    title: String,
    before: Vec<Zone>,
}

fn first_stories() -> Vec<Story> {
    let stories = FIRST_STORIES.map(|(id, title)| Story {
        id: id.to_string(),
        title: title.to_string(),
    });
    stories.to_vec()
}

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("idea", &["story-1", "story-5"]),
        Zone::new("writing", &["story-2"]),
        Zone::new("issue", &["story-3", "story-4"]),
    ]
}

fn title_of(stories: &[Story], id: &str) -> String {
    let found = stories.iter().find(|story| story.id == id);
    found.map(|story| story.title.clone()).unwrap_or_default()
}

fn stage_label_of(id: &str) -> String {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1.to_string()).unwrap_or_default()
}

fn story_of(count: usize, text: &str) -> Option<Story> {
    let title = text.trim();
    if title.is_empty() {
        return None;
    }
    let number = count + 1;
    let title: String = title.chars().take(LONGEST).collect();
    Some(Story {
        id: format!("story-{number}"),
        title,
    })
}

fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

#[component]
fn StoryForm(
    stage: &'static str,
    on_add: EventHandler<String>,
    on_close: EventHandler<()>,
) -> Element {
    let mut text = use_signal(String::new);
    let is_blank = text.read().trim().is_empty();
    let send = move |event: FormEvent| {
        event.prevent_default();
        on_add.call(text());
        text.set(String::new());
    };
    let press_key = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            event.prevent_default();
            on_close.call(());
        }
    };
    rsx! {
        form {
            onsubmit: send,
            class: "flex flex-col gap-2 transition-[opacity,translate] duration-150 starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none",
            Input {
                value: text(),
                placeholder: "Title of the story",
                aria_label: "New story in {stage}",
                on_value_change: move |next: String| text.set(next),
                onkeydown: press_key,
                onmounted: focus_mounted,
            }
            div { class: "flex justify-end gap-1",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_close.call(()),
                    "Close"
                }
                Button { r#type: "submit", size: ButtonSize::Sm, disabled: is_blank, "Add story" }
            }
        }
    }
}

#[component]
pub fn Kanban06() -> Element {
    let mut zones = use_signal(first_zones);
    let mut stories = use_signal(first_stories);
    let mut writing_in = use_signal(|| None::<&'static str>);
    let mut removal = use_signal(|| None::<Removal>);
    let label_of = use_callback(move |id: String| title_of(&stories.read(), &id));
    let zone_label_of = use_callback(|id: String| stage_label_of(&id));
    let face = use_callback(move |id: String| {
        let title = title_of(&stories.read(), &id);
        rsx! {
            p { class: "pe-6 font-medium text-pretty break-words transition-opacity duration-200 starting:opacity-0",
                "{title}"
            }
        }
    });
    let tools = use_callback(move |id: String| {
        let title = title_of(&stories.read(), &id);
        let label = format!("Remove {title}");
        let remove = move |_: MouseEvent| {
            let before = zones.cloned();
            zones.set(without_card(&before, &id));
            let title = title.clone();
            removal.set(Some(Removal { title, before }));
        };
        rsx! {
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "text-muted-foreground absolute end-1 top-1",
                aria_label: label,
                onclick: remove,
                XIcon {}
            }
        }
    });
    let mut add = move |stage: &'static str, text: String| {
        let story = story_of(stories.peek().len(), &text);
        let Some(story) = story else {
            return;
        };
        let next = sent_to(&zones.peek(), &story.id, stage);
        stories.write().push(story);
        zones.set(next);
        removal.set(None);
    };
    let undo = move |_: MouseEvent| {
        if let Some(removal) = removal.take() {
            zones.set(removal.before);
        }
    };
    let removed_title = removal.read().as_ref().map(|removal| removal.title.clone());
    rsx! {
        section { aria_label: "Newsletter board", class: FRAME,
            h3 { class: "px-1 text-sm font-medium", "Harbour newsletter" }
            KanbanBoard {
                zones,
                label_of,
                zone_label_of,
                face,
                tools,
                on_drop: move |_: Landing| removal.set(None),
                div { class: LANES,
                    for (id , title , color) in STAGES {
                        KanbanZone {
                            key: "{id}",
                            id,
                            empty: "No story yet",
                            class: LANE,
                            header: rsx! {
                                LaneHead { title, color, count: cards_in(&zones.read(), id).len() }
                            },
                            if writing_in() == Some(id) {
                                StoryForm {
                                    stage: title,
                                    on_add: move |text: String| add(id, text),
                                    on_close: move |_: ()| writing_in.set(None),
                                }
                            } else {
                                button {
                                    r#type: "button",
                                    aria_label: "Add a story to {title}",
                                    class: ADD_ROW,
                                    onclick: move |_| writing_in.set(Some(id)),
                                    PlusIcon { class: "size-4" }
                                    "Add a story"
                                }
                            }
                        }
                    }
                }
            }
            div { "aria-live": "polite", class: "flex h-8 items-center justify-between gap-3 px-1",
                if let Some(title) = removed_title {
                    p { class: "text-muted-foreground min-w-0 truncate text-xs", "Removed: {title}" }
                    Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, onclick: undo, "Put it back" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
